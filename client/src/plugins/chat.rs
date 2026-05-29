use super::{Plugin, StreamingState};
use anyhow::Result;
use async_trait::async_trait;
use shared::models::chat::{ChatAction, ChatMessage};
use shared::protocol::command::PLUGIN_CHAT;
use shared::protocol::response::{ClientResponse, ResponseStatus};
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::sync::mpsc;

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{DEFAULT_GUI_FONT, GetStockObject, HBRUSH, UpdateWindow};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::SetFocus;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

static OUTGOING_TX: OnceLock<mpsc::Sender<ClientResponse>> = OnceLock::new();
static INCOMING_QUEUE: Mutex<Vec<String>> = Mutex::new(Vec::new());
static STREAMING_FLAG: Mutex<Option<Arc<StreamingState>>> = Mutex::new(None);
static ALLOW_CLOSE: AtomicBool = AtomicBool::new(false);
static WATCHDOG_RUNNING: AtomicBool = AtomicBool::new(false);
static HWND_GLOBAL: Mutex<Option<HWND>> = Mutex::new(None);
static ORIGINAL_EDIT_PROC: Mutex<Option<usize>> = Mutex::new(None);

static H_HISTORY: Mutex<Option<HWND>> = Mutex::new(None);
static H_INPUT: Mutex<Option<HWND>> = Mutex::new(None);

const WM_USER_ADD_MESSAGE: u32 = WM_USER + 1;
const EM_SETSEL: u32 = 0x00B1;
const EM_REPLACESEL: u32 = 0x00C2;
const EM_SCROLLCARET: u32 = 0x00B7;

fn append_text(h_history: HWND, text: &str) {
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    wide.push(0);
    unsafe {
        let _ = SendMessageW(h_history, EM_SETSEL, WPARAM(0xFFFF_FFFF), LPARAM(-1));
        let _ = SendMessageW(
            h_history,
            EM_REPLACESEL,
            WPARAM(1),
            LPARAM(wide.as_ptr() as isize),
        );
        let _ = SendMessageW(h_history, EM_SCROLLCARET, WPARAM(0), LPARAM(0));
    }
}

unsafe extern "system" fn input_subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if msg == WM_CHAR && wparam.0 == 13 {
        // Enter key pressed! Send a command to the parent
        unsafe {
            let parent = GetParent(hwnd);
            let _ = SendMessageW(parent, WM_COMMAND, WPARAM(3), LPARAM(0));
        }
        return LRESULT(0);
    }
    if msg == WM_KEYDOWN && wparam.0 == 13 {
        return LRESULT(0);
    }

    let original = ORIGINAL_EDIT_PROC.lock().unwrap_or_else(|e| e.into_inner()).unwrap_or(0);
    if original == 0 { return LRESULT(0); }
    unsafe {
        CallWindowProcW(
            Some(std::mem::transmute(original)),
            hwnd,
            msg,
            wparam,
            lparam,
        )
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_CREATE => {
            unsafe {
                let h_hist = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    w!("EDIT"),
                    w!(""),
                    WS_CHILD
                        | WS_VISIBLE
                        | WS_VSCROLL
                        | WINDOW_STYLE(ES_MULTILINE as u32)
                        | WINDOW_STYLE(ES_READONLY as u32)
                        | WINDOW_STYLE(ES_AUTOVSCROLL as u32),
                    10,
                    10,
                    560,
                    340,
                    hwnd,
                    HMENU(1),
                    None,
                    None,
                );
                *H_HISTORY.lock().unwrap_or_else(|e| e.into_inner()) = Some(h_hist);

                let h_inp = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    w!("EDIT"),
                    w!(""),
                    WS_CHILD | WS_VISIBLE | WS_BORDER | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
                    10,
                    365,
                    460,
                    30,
                    hwnd,
                    HMENU(2),
                    None,
                    None,
                );
                *H_INPUT.lock().unwrap_or_else(|e| e.into_inner()) = Some(h_inp);

                // Subclass the input box to intercept Enter key
                let original_proc = GetWindowLongPtrW(h_inp, GWLP_WNDPROC);
                *ORIGINAL_EDIT_PROC.lock().unwrap_or_else(|e| e.into_inner()) = Some(original_proc as usize);
                let _ = SetWindowLongPtrW(
                    h_inp,
                    GWLP_WNDPROC,
                    input_subclass_proc as *const () as isize,
                );

                let h_send = CreateWindowExW(
                    WINDOW_EX_STYLE(0),
                    w!("BUTTON"),
                    w!("Send"),
                    WS_CHILD | WS_VISIBLE | WINDOW_STYLE(BS_DEFPUSHBUTTON as u32),
                    480,
                    365,
                    90,
                    30,
                    hwnd,
                    HMENU(3),
                    None,
                    None,
                );

                // Set font to standard GUI font
                let font = GetStockObject(DEFAULT_GUI_FONT);
                let _ = SendMessageW(h_hist, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
                let _ = SendMessageW(h_inp, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
                let _ = SendMessageW(h_send, WM_SETFONT, WPARAM(font.0 as usize), LPARAM(1));
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            let control_id = wparam.0 as u16;
            if control_id == 3 {
                // Send button clicked or Enter pressed
                if let (Some(h_inp), Some(h_hist)) =
                    (*H_INPUT.lock().unwrap_or_else(|e| e.into_inner()), *H_HISTORY.lock().unwrap_or_else(|e| e.into_inner()))
                {
                    unsafe {
                        let len = GetWindowTextLengthW(h_inp);
                        if len > 0 {
                            let mut buf = vec![0u16; (len + 1) as usize];
                            GetWindowTextW(h_inp, &mut buf);
                            // Trim trailing nulls and whitespace
                            let text = String::from_utf16_lossy(&buf[..len as usize]);
                            let trimmed = text.trim();
                            if !trimmed.is_empty() {
                                // Send to tokio response receiver
                                if let Some(tx) = OUTGOING_TX.get() {
                                    let timestamp = std::time::SystemTime::now()
                                        .duration_since(std::time::UNIX_EPOCH)
                                        .map(|d| d.as_millis() as u64)
                                        .unwrap_or(0);

                                    let action = ChatAction::Message(ChatMessage {
                                        sender: "Client".to_string(),
                                        text: trimmed.to_string(),
                                        timestamp_ms: timestamp,
                                    });

                                    if let Ok(payload) = bincode::serialize(&action) {
                                        let response = ClientResponse {
                                            origin_plugin_id: PLUGIN_CHAT,
                                            status: ResponseStatus::Success,
                                            message: None,
                                            data: Some(payload),
                                        };
                                        let _ = tx.try_send(response);
                                    }
                                }

                                // Append locally
                                let formatted = format!("You: {}\r\n", trimmed);
                                append_text(h_hist, &formatted);

                                // Clear input
                                let _ = SetWindowTextW(h_inp, w!(""));
                                // Focus back to input
                                let _ = SetFocus(h_inp);
                            }
                        }
                    }
                }
            }
            LRESULT(0)
        }
        WM_USER_ADD_MESSAGE => {
            let mut queue = INCOMING_QUEUE.lock().unwrap_or_else(|e| e.into_inner());
            let msgs: Vec<String> = queue.drain(..).collect();
            drop(queue);

            if let Some(h_hist) = *H_HISTORY.lock().unwrap_or_else(|e| e.into_inner()) {
                for msg in msgs {
                    append_text(h_hist, &msg);
                }
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            if ALLOW_CLOSE.load(Ordering::SeqCst) {
                unsafe {
                    let _ = DestroyWindow(hwnd);
                }
            } else {
                // Ignore close event
            }
            LRESULT(0)
        }
        WM_SYSCOMMAND => {
            let cmd = wparam.0 & 0xFFF0;
            if cmd == SC_MINIMIZE as usize {
                LRESULT(0) // Block minimize attempts
            } else {
                unsafe { DefWindowProcW(hwnd, message, wparam, lparam) }
            }
        }
        WM_DESTROY => {
            *HWND_GLOBAL.lock().unwrap_or_else(|e| e.into_inner()) = None;
            // Reset streaming state flag only if the close was authorized by the server
            if ALLOW_CLOSE.load(Ordering::SeqCst)
                && let Some(flag) = STREAMING_FLAG.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
                    flag.chat.store(false, Ordering::SeqCst);
                }
            unsafe {
                PostQuitMessage(0);
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, message, wparam, lparam) },
    }
}

fn spawn_window_thread() {
    std::thread::spawn(move || unsafe {
        let instance = GetModuleHandleW(None).unwrap_or_default();

        let mut class_name: Vec<u16> = "CumsterChatClass".encode_utf16().collect();
        class_name.push(0);

        let wnd_class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wnd_proc),
            hInstance: instance.into(),
            hbrBackground: HBRUSH(6), // COLOR_WINDOW + 1
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..Default::default()
        };

        let _ = RegisterClassW(&wnd_class);

        let title_wide: Vec<u16> = "Cumster Live Support Chat".encode_utf16().collect();
        let mut title_wide_p = title_wide.clone();
        title_wide_p.push(0);

        let hwnd = CreateWindowExW(
            WS_EX_CLIENTEDGE | WS_EX_TOPMOST,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(title_wide_p.as_ptr()),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            600,
            440,
            None,
            None,
            instance,
            None,
        );

        if hwnd.0 != 0 {
            *HWND_GLOBAL.lock().unwrap_or_else(|e| e.into_inner()) = Some(hwnd);
            ALLOW_CLOSE.store(false, Ordering::SeqCst);
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = UpdateWindow(hwnd);

            // Append initial greeting
            if let Some(h_hist) = *H_HISTORY.lock().unwrap_or_else(|e| e.into_inner()) {
                append_text(
                    h_hist,
                    "System: Live support chat session started with operator.\r\n",
                );
            }

            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                TranslateMessage(&msg);
                let _ = DispatchMessageW(&msg);
            }
        }
    });
}

fn spawn_watchdog_thread(streaming_active: Arc<StreamingState>) {
    std::thread::spawn(move || {
        tracing::info!("Watchdog thread started for support chat");
        while streaming_active.chat.load(Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(300));

            if !streaming_active.chat.load(Ordering::SeqCst) {
                break;
            }

            let need_respawn = {
                let lock = HWND_GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(hwnd) = *lock {
                    unsafe { !IsWindow(hwnd).as_bool() }
                } else {
                    true
                }
            };

            if need_respawn && streaming_active.chat.load(Ordering::SeqCst) {
                tracing::info!(
                    "Watchdog detected support chat window was closed forcefully. Respawning instantly..."
                );
                *H_HISTORY.lock().unwrap_or_else(|e| e.into_inner()) = None;
                *H_INPUT.lock().unwrap_or_else(|e| e.into_inner()) = None;
                spawn_window_thread();
            }
        }
        WATCHDOG_RUNNING.store(false, Ordering::SeqCst);
        tracing::info!("Watchdog thread exiting cleanly.");
    });
}

pub struct ChatPlugin {
    streaming_active: Arc<StreamingState>,
}

impl ChatPlugin {
    pub fn new(
        response_sender: mpsc::Sender<ClientResponse>,
        streaming_active: Arc<StreamingState>,
    ) -> Self {
        let _ = OUTGOING_TX.set(response_sender);
        *STREAMING_FLAG.lock().unwrap_or_else(|e| e.into_inner()) = Some(streaming_active.clone());
        Self { streaming_active }
    }
}

#[async_trait]
impl Plugin for ChatPlugin {
    fn id(&self) -> u16 {
        PLUGIN_CHAT
    }

    fn name(&self) -> &'static str {
        "chat"
    }

    async fn handle_message(&self, _action_id: u16, payload: &[u8]) -> Result<Option<Vec<u8>>> {
        if let Ok(action) = bincode::deserialize::<ChatAction>(payload) {
            match action {
                ChatAction::Open => {
                    self.streaming_active.chat.store(true, Ordering::SeqCst);

                    let lock = HWND_GLOBAL.lock().unwrap_or_else(|e| e.into_inner());
                    if lock.is_none() {
                        spawn_window_thread();
                    } else if let Some(hwnd) = *lock {
                        unsafe {
                            let _ = ShowWindow(hwnd, SW_SHOW);
                            let _ = SetForegroundWindow(hwnd);
                        }
                    }

                    // Start the window watchdog to monitor unexpected terminations
                    if !WATCHDOG_RUNNING.swap(true, Ordering::SeqCst) {
                        spawn_watchdog_thread(self.streaming_active.clone());
                    }
                }
                ChatAction::Message(msg) => {
                    let formatted = format!("{}: {}\r\n", msg.sender, msg.text);
                    INCOMING_QUEUE.lock().unwrap_or_else(|e| e.into_inner()).push(formatted);

                    if let Some(hwnd) = *HWND_GLOBAL.lock().unwrap_or_else(|e| e.into_inner()) {
                        unsafe {
                            let _ = PostMessageW(hwnd, WM_USER_ADD_MESSAGE, WPARAM(0), LPARAM(0));
                        }
                    }
                }
                ChatAction::Close => {
                    ALLOW_CLOSE.store(true, Ordering::SeqCst);
                    self.streaming_active.chat.store(false, Ordering::SeqCst);
                    if let Some(hwnd) = *HWND_GLOBAL.lock().unwrap_or_else(|e| e.into_inner()) {
                        unsafe {
                            let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                        }
                    }
                }
            }
        }
        Ok(None)
    }
}
