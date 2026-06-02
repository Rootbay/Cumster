#![cfg(windows)]

use shared::models::remotedesktop::{KeyAction, MouseAction, MouseButton};
use std::sync::OnceLock;
use std::sync::mpsc::{channel, Sender};

pub enum InputEvent {
    Mouse {
        x: f32,
        y: f32,
        button: MouseButton,
        action: MouseAction,
        hwnd: usize,
        monitor_left: i32,
        monitor_top: i32,
        monitor_width: i32,
        monitor_height: i32,
    },
    Key {
        vk_code: u16,
        action: KeyAction,
        hwnd: usize,
    },
}

static INPUT_SENDER: OnceLock<Sender<InputEvent>> = OnceLock::new();

fn get_input_sender() -> &'static Sender<InputEvent> {
    INPUT_SENDER.get_or_init(|| {
        let (tx, rx) = channel::<InputEvent>();
        std::thread::spawn(move || {
            tracing::info!("Starting dedicated OS thread for remote desktop input injection");
            while let Ok(event) = rx.recv() {
                let handle = std::thread::spawn(move || {
                    match event {
                        InputEvent::Mouse {
                            x,
                            y,
                            button,
                            action,
                            hwnd,
                            monitor_left,
                            monitor_top,
                            monitor_width,
                            monitor_height,
                        } => {
                            inject_mouse_input_internal(
                                x,
                                y,
                                button,
                                action,
                                hwnd,
                                monitor_left,
                                monitor_top,
                                monitor_width,
                                monitor_height,
                            );
                        }
                        InputEvent::Key {
                            vk_code,
                            action,
                            hwnd,
                        } => {
                            inject_key_input_internal(vk_code, action, hwnd);
                        }
                    }
                });
                let _ = handle.join();
            }
            tracing::warn!("Input worker thread terminated");
        });
        tx
    })
}

struct DesktopSwitcher {
    original_hdesk: Option<windows::Win32::System::StationsAndDesktops::HDESK>,
}

impl DesktopSwitcher {
    fn new(target_hwnd_val: usize) -> Self {
        use windows::Win32::System::StationsAndDesktops::{GetThreadDesktop, SetThreadDesktop};
        use windows::Win32::System::Threading::GetCurrentThreadId;
        use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
        use windows::Win32::Foundation::HWND;

        if target_hwnd_val == 0 {
            crate::debug_log::log_debug("DesktopSwitcher: target_hwnd is 0, no switch needed.");
            return Self { original_hdesk: None };
        }

        unsafe {
            let target_thread_id = GetWindowThreadProcessId(HWND(target_hwnd_val as isize), None);
            if target_thread_id != 0 {
                if let Ok(target_hdesk) = GetThreadDesktop(target_thread_id) {
                    let current_thread_id = GetCurrentThreadId();
                    if let Ok(current_hdesk) = GetThreadDesktop(current_thread_id) {
                        crate::debug_log::log_debug(&format!(
                            "DesktopSwitcher: target_hwnd_val=0x{:X}, target_thread_id={}, target_hdesk=0x{:X}, current_hdesk=0x{:X}",
                            target_hwnd_val, target_thread_id, target_hdesk.0, current_hdesk.0
                        ));
                        if target_hdesk != current_hdesk {
                            match SetThreadDesktop(target_hdesk) {
                                Ok(_) => {
                                    crate::debug_log::log_debug("DesktopSwitcher: Successfully switched input thread desktop to virtual desktop");
                                    return Self { original_hdesk: Some(current_hdesk) };
                                }
                                Err(e) => {
                                    crate::debug_log::log_debug(&format!("DesktopSwitcher: SetThreadDesktop failed: {:?}", e));
                                }
                            }
                        } else {
                            crate::debug_log::log_debug("DesktopSwitcher: Target desktop is already current.");
                        }
                    } else {
                        crate::debug_log::log_debug("DesktopSwitcher: GetThreadDesktop current failed.");
                    }
                } else {
                    crate::debug_log::log_debug(&format!("DesktopSwitcher: GetThreadDesktop target (thread_id={}) failed.", target_thread_id));
                }
            } else {
                crate::debug_log::log_debug(&format!("DesktopSwitcher: GetWindowThreadProcessId failed for HWND=0x{:X}.", target_hwnd_val));
            }
        }
        Self { original_hdesk: None }
    }
}

impl Drop for DesktopSwitcher {
    fn drop(&mut self) {
        if let Some(orig) = self.original_hdesk {
            use windows::Win32::System::StationsAndDesktops::SetThreadDesktop;
            unsafe {
                let _ = SetThreadDesktop(orig);
            }
        }
    }
}

pub fn inject_mouse_input(
    x: f32,
    y: f32,
    button: MouseButton,
    action: MouseAction,
    target_hwnd_val: usize,
    monitor_left: i32,
    monitor_top: i32,
    monitor_width: i32,
    monitor_height: i32,
) {
    let sender = get_input_sender();
    let _ = sender.send(InputEvent::Mouse {
        x,
        y,
        button,
        action,
        hwnd: target_hwnd_val,
        monitor_left,
        monitor_top,
        monitor_width,
        monitor_height,
    });
}

fn inject_mouse_input_internal(x: f32, y: f32, button: MouseButton, action: MouseAction, target_hwnd_val: usize, monitor_left: i32, monitor_top: i32, monitor_width: i32, monitor_height: i32) {
    let _desktop_switcher = DesktopSwitcher::new(target_hwnd_val);
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_MOUSE, MOUSE_EVENT_FLAGS, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN,
        MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE,
        MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_VIRTUALDESK, MOUSEEVENTF_WHEEL,
        MOUSEINPUT, SendInput,
    };

    let mut out_dx = 0;
    let mut out_dy = 0;
    let mut flags = MOUSE_EVENT_FLAGS(0);

    if x >= 0.0 && y >= 0.0 {
        if target_hwnd_val != 0 {
            use windows::Win32::UI::WindowsAndMessaging::{
                ChildWindowFromPoint, WindowFromPoint, PostMessageW,
                WM_LBUTTONDOWN, WM_LBUTTONUP, WM_RBUTTONDOWN, WM_RBUTTONUP,
                WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL,
                WM_ACTIVATE, WM_NCACTIVATE, WA_ACTIVE, WM_SETFOCUS,
                GetWindowLongW, GWL_STYLE, GWL_EXSTYLE, GetParent,
                SetCursorPos, SetForegroundWindow, GetWindowThreadProcessId,
            };
            use windows::Win32::UI::Input::KeyboardAndMouse::{SetActiveWindow, SetFocus};
            use windows::Win32::System::Threading::GetCurrentThreadId;
            use windows::Win32::Graphics::Gdi::ScreenToClient;
            use windows::Win32::Foundation::{HWND, WPARAM, LPARAM, POINT, BOOL};

            let top_hwnd = HWND(target_hwnd_val as isize);
            let mut rect = windows::Win32::Foundation::RECT::default();
            if crate::plugins::remotedesktop::windows::get_physical_window_rect(top_hwnd, &mut rect).as_bool() {
                let win_w = (rect.right - rect.left) as f32;
                let win_h = (rect.bottom - rect.top) as f32;

                let parent_x = (x.clamp(0.0, 1.0) * win_w) as i32;
                let parent_y = (y.clamp(0.0, 1.0) * win_h) as i32;

                // Calculate absolute screen coordinate first
                let screen_pt = POINT {
                    x: rect.left + parent_x,
                    y: rect.top + parent_y,
                };

                // Find the window directly under the absolute screen coordinate on the virtual desktop
                let hwnd_under_mouse = unsafe { WindowFromPoint(screen_pt) };
                let mut active_hwnd = if hwnd_under_mouse.0 != 0 {
                    hwnd_under_mouse
                } else {
                    top_hwnd
                };

                crate::debug_log::log_debug(&format!(
                    "inject_mouse: x={:.4}, y={:.4}, win_size={}x{}, parent_pt=({}, {}), screen_pt=({}, {}), hwnd_under_mouse=0x{:X}",
                    x, y, win_w, win_h, parent_x, parent_y, screen_pt.x, screen_pt.y, hwnd_under_mouse.0
                ));

                // Drill down to child windows using ChildWindowFromPoint (to find deepest control)
                let pt = screen_pt;
                loop {
                    let mut client_pt = pt;
                    unsafe {
                        let _ = ScreenToClient(active_hwnd, &mut client_pt);
                    }
                    let child = unsafe { ChildWindowFromPoint(active_hwnd, client_pt) };
                    if child.0 == 0 || child == active_hwnd {
                        break;
                    }
                    active_hwnd = child;
                }

                // Climb up from redirection bitmap windows (direct composition child windows) to their parents
                // only for click/down/up messages (non-move actions).
                if !matches!(action, MouseAction::Move) {
                    loop {
                        unsafe {
                            let style = GetWindowLongW(active_hwnd, GWL_STYLE) as u32;
                            let ex_style = GetWindowLongW(active_hwnd, GWL_EXSTYLE) as u32;
                            // WS_CHILD = 0x40000000, WS_EX_NOREDIRECTIONBITMAP = 0x00200000
                            if (style & 0x40000000) != 0 && (ex_style & 0x00200000) != 0 {
                                let parent = GetParent(active_hwnd);
                                if parent.0 != 0 {
                                    active_hwnd = parent;
                                    continue;
                                }
                            }
                        }
                        break;
                    }
                }

                // Map screen point to the targeted window's client coordinates for input dispatch
                let mut pt_client = screen_pt;
                unsafe {
                    let _ = ScreenToClient(active_hwnd, &mut pt_client);
                }

                let packed_coords = ((pt_client.y as u32) << 16) | (pt_client.x as u32 & 0xFFFF);

                let is_virtual = is_virtual_desktop(target_hwnd_val);
                
                #[link(name = "user32")]
                unsafe extern "system" {
                    fn AttachThreadInput(idAttach: u32, idAttachTo: u32, fAttach: BOOL) -> BOOL;
                }

                let current_thread = unsafe { GetCurrentThreadId() };
                let target_thread = unsafe { GetWindowThreadProcessId(active_hwnd, None) };
                let mut attached = false;

                if target_thread != 0 && current_thread != target_thread {
                    unsafe {
                        attached = AttachThreadInput(current_thread, target_thread, BOOL(1)).as_bool();
                    }
                }

                if is_virtual {
                    // On virtual desktop: set cursor position and active window state physically
                    unsafe {
                        let _ = SetCursorPos(screen_pt.x, screen_pt.y);
                        let _ = SetForegroundWindow(active_hwnd);
                        let _ = SetActiveWindow(active_hwnd);
                        let _ = SetFocus(active_hwnd);
                    }
                } else {
                    // Post background activation messages to keep window active on default desktop
                    unsafe {
                        let _ = PostMessageW(active_hwnd, WM_NCACTIVATE, WPARAM(1), LPARAM(0));
                        let _ = PostMessageW(active_hwnd, WM_ACTIVATE, WPARAM(WA_ACTIVE as usize), LPARAM(0));
                        let _ = PostMessageW(active_hwnd, WM_SETFOCUS, WPARAM(0), LPARAM(0));
                    }
                }

                if attached {
                    use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardState, SetKeyboardState};
                    let mut kb_state = [0u8; 256];
                    unsafe {
                        let _ = GetKeyboardState(&mut kb_state);
                        let vk = match button {
                            MouseButton::Left => 0x01, // VK_LBUTTON
                            MouseButton::Right => 0x02, // VK_RBUTTON
                            MouseButton::Middle => 0x04, // VK_MBUTTON
                            MouseButton::None => 0,
                        };
                        if vk != 0 {
                            if matches!(action, MouseAction::Down) {
                                kb_state[vk] |= 0x80;
                            } else if matches!(action, MouseAction::Up) {
                                kb_state[vk] &= !0x80;
                            }
                            let _ = SetKeyboardState(&kb_state);
                        }
                    }
                }

                let (msg, wparam) = match action {
                    MouseAction::Down => {
                        match button {
                            MouseButton::Left => (WM_LBUTTONDOWN, WPARAM(0x0001)),
                            MouseButton::Right => (WM_RBUTTONDOWN, WPARAM(0x0002)),
                            MouseButton::Middle => (WM_MBUTTONDOWN, WPARAM(0x0010)),
                            MouseButton::None => (WM_MOUSEMOVE, WPARAM(0)),
                        }
                    }
                    MouseAction::Up => {
                        match button {
                            MouseButton::Left => (WM_LBUTTONUP, WPARAM(0)),
                            MouseButton::Right => (WM_RBUTTONUP, WPARAM(0)),
                            MouseButton::Middle => (WM_MBUTTONUP, WPARAM(0)),
                            MouseButton::None => (WM_MOUSEMOVE, WPARAM(0)),
                        }
                    }
                    MouseAction::Move => (WM_MOUSEMOVE, WPARAM(0)),
                    MouseAction::Scroll { delta } => {
                        let abs_x = rect.left + parent_x;
                        let abs_y = rect.top + parent_y;
                        let wp = ((delta as u32) << 16) as usize;
                        let lp = ((abs_y as u32) << 16) | (abs_x as u32 & 0xFFFF);
                        unsafe {
                            let _ = PostMessageW(active_hwnd, WM_MOUSEWHEEL, WPARAM(wp), LPARAM(lp as isize));
                        }
                        if attached {
                            unsafe {
                                let _ = AttachThreadInput(current_thread, target_thread, BOOL(0));
                            }
                        }
                        return;
                    }
                    MouseAction::RelativeMove { .. } => {
                        if attached {
                            unsafe {
                                let _ = AttachThreadInput(current_thread, target_thread, BOOL(0));
                            }
                        }
                        return;
                    }
                };

                unsafe {
                    let _ = PostMessageW(active_hwnd, msg, wparam, LPARAM(packed_coords as isize));
                }
                crate::debug_log::log_debug(&format!(
                    "inject_mouse: POSTED to HWND=0x{:X}, client_pt=({}, {}), msg=0x{:X}, wparam=0x{:X}",
                    active_hwnd.0, pt_client.x, pt_client.y, msg, wparam.0
                ));

                if attached {
                    unsafe {
                        let _ = AttachThreadInput(current_thread, target_thread, BOOL(0));
                    }
                }
            } else {
                crate::debug_log::log_debug("inject_mouse: get_physical_window_rect failed.");
            }
            return;
        } else {
            // Full desktop mapping
            use windows::Win32::UI::WindowsAndMessaging::{
                GetSystemMetrics, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN
            };
            let v_left = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
            let v_top = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
            let v_width = unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN) };
            let v_height = unsafe { GetSystemMetrics(SM_CYVIRTUALSCREEN) };

            let mut abs_x = monitor_left + (x * monitor_width as f32) as i32;
            let mut abs_y = monitor_top + (y * monitor_height as f32) as i32;
            if monitor_width == 0 || monitor_height == 0 {
                // Fallback if dimensions aren't loaded yet
                abs_x = (x * v_width as f32) as i32;
                abs_y = (y * v_height as f32) as i32;
            }

            let norm_x = (abs_x - v_left) as f32 / v_width as f32;
            let norm_y = (abs_y - v_top) as f32 / v_height as f32;

            out_dx = (norm_x.clamp(0.0, 1.0) * 65535.0) as i32;
            out_dy = (norm_y.clamp(0.0, 1.0) * 65535.0) as i32;
            flags |= MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_MOVE | MOUSEEVENTF_VIRTUALDESK;
        }
    }

    let mut mouse_data: u32 = 0;

    match action {
        MouseAction::Down => {
            flags |= match button {
                MouseButton::Left => MOUSEEVENTF_LEFTDOWN,
                MouseButton::Right => MOUSEEVENTF_RIGHTDOWN,
                MouseButton::Middle => MOUSEEVENTF_MIDDLEDOWN,
                MouseButton::None => MOUSE_EVENT_FLAGS(0),
            };
        }
        MouseAction::Up => {
            flags |= match button {
                MouseButton::Left => MOUSEEVENTF_LEFTUP,
                MouseButton::Right => MOUSEEVENTF_RIGHTUP,
                MouseButton::Middle => MOUSEEVENTF_MIDDLEUP,
                MouseButton::None => MOUSE_EVENT_FLAGS(0),
            };
        }
        MouseAction::Move => {
            // Just move, flags already include MOUSEEVENTF_MOVE
        }
        MouseAction::RelativeMove { dx, dy } => {
            flags = MOUSEEVENTF_MOVE; // Remove ABSOLUTE and VIRTUALDESK
            out_dx = dx;
            out_dy = dy;
        }
        MouseAction::Scroll { delta } => {
            flags |= MOUSEEVENTF_WHEEL;
            mouse_data = i32::from(delta) as u32; // Sign-extend i16 → i32 → u32
        }
    }

    let input = INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: windows::Win32::UI::Input::KeyboardAndMouse::INPUT_0 {
            mi: MOUSEINPUT {
                dx: out_dx,
                dy: out_dy,
                mouseData: mouse_data,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    unsafe {
        SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    }
}

pub fn inject_key_input(vk_code: u16, action: KeyAction, target_hwnd_val: usize) {
    let sender = get_input_sender();
    let _ = sender.send(InputEvent::Key {
        vk_code,
        action,
        hwnd: target_hwnd_val,
    });
}

fn inject_key_input_internal(vk_code: u16, action: KeyAction, target_hwnd_val: usize) {

    let _desktop_switcher = DesktopSwitcher::new(target_hwnd_val);
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
        KEYEVENTF_SCANCODE, MAPVK_VK_TO_VSC, MapVirtualKeyW, SendInput, VIRTUAL_KEY,
    };

    if target_hwnd_val != 0 {
        use windows::Win32::UI::WindowsAndMessaging::{
            GetWindowThreadProcessId, GetGUIThreadInfo, GUITHREADINFO, PostMessageW,
            WM_KEYDOWN, WM_KEYUP, WM_ACTIVATE, WM_NCACTIVATE, WA_ACTIVE, WM_SETFOCUS,
            GetForegroundWindow, WindowFromPoint, GetCursorPos,
            SetForegroundWindow,
        };
        use windows::Win32::System::Threading::GetCurrentThreadId;
        use windows::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardState, SetKeyboardState, SetActiveWindow, SetFocus};
        use windows::Win32::Foundation::{HWND, WPARAM, LPARAM, TRUE, FALSE, BOOL};

        #[link(name = "user32")]
        unsafe extern "system" {
            fn AttachThreadInput(idAttach: u32, idAttachTo: u32, fAttach: BOOL) -> BOOL;
        }

        let top_hwnd = HWND(target_hwnd_val as isize);
        
        // Dynamically find active/focused window on the virtual desktop:
        // 1. Try foreground window.
        // 2. Try window under the cursor (using current cursor position on the virtual desktop).
        // 3. Fallback to top_hwnd.
        let mut active_hwnd = unsafe { GetForegroundWindow() };
        if active_hwnd.0 == 0 {
            let mut pt = windows::Win32::Foundation::POINT::default();
            if unsafe { GetCursorPos(&mut pt).is_ok() } {
                active_hwnd = unsafe { WindowFromPoint(pt) };
            }
        }
        if active_hwnd.0 == 0 {
            active_hwnd = top_hwnd;
        }

        let thread_id = unsafe { GetWindowThreadProcessId(active_hwnd, None) };
        if thread_id != 0 {
            let mut gui_info = GUITHREADINFO::default();
            gui_info.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
            unsafe {
                if GetGUIThreadInfo(thread_id, &mut gui_info).is_ok() && gui_info.hwndFocus.0 != 0 {
                    active_hwnd = gui_info.hwndFocus;
                }
            }
        }

        // Post background activation messages to keep the child window active
        let is_virtual = is_virtual_desktop(target_hwnd_val);
        if is_virtual {
            // On virtual desktop: ensure window is foreground and focused
            unsafe {
                let _ = SetForegroundWindow(active_hwnd);
                let _ = SetActiveWindow(active_hwnd);
                let _ = SetFocus(active_hwnd);
            }
        } else {
            unsafe {
                let _ = PostMessageW(active_hwnd, WM_NCACTIVATE, WPARAM(1), LPARAM(0));
                let _ = PostMessageW(active_hwnd, WM_ACTIVATE, WPARAM(WA_ACTIVE as usize), LPARAM(0));
                let _ = PostMessageW(active_hwnd, WM_SETFOCUS, WPARAM(0), LPARAM(0));
            }
        }

        let scan_code = unsafe { MapVirtualKeyW(u32::from(vk_code), MAPVK_VK_TO_VSC) } as u32;
        let is_extended = matches!(
            vk_code,
            0x21..=0x28 | 0x2D | 0x2E | 0x5B | 0x5C | 0xA1 | 0xA3 | 0xA5
        );
        let ext_bit = if is_extended { 1 << 24 } else { 0 };

        let (msg, lparam) = match action {
            KeyAction::Down => {
                (WM_KEYDOWN, ((scan_code << 16) | 1 | ext_bit) as isize)
            }
            KeyAction::Up => {
                (WM_KEYUP, ((scan_code << 16) | 1 | ext_bit | (1 << 30) | (1 << 31)) as isize)
            }
        };

        unsafe {
            let current_thread = GetCurrentThreadId();
            let target_thread = GetWindowThreadProcessId(active_hwnd, None);
            let mut attached = false;

            if target_thread != 0 && current_thread != target_thread {
                attached = AttachThreadInput(current_thread, target_thread, TRUE).as_bool();
            }

            if attached {
                let mut kb_state = [0u8; 256];
                let _ = GetKeyboardState(&mut kb_state);
                if (vk_code as usize) < 256 {
                    if matches!(action, KeyAction::Down) {
                        kb_state[vk_code as usize] |= 0x80;
                    } else {
                        kb_state[vk_code as usize] &= !0x80;
                    }
                    let _ = SetKeyboardState(&kb_state);
                }
            }

            let _ = PostMessageW(active_hwnd, msg, WPARAM(vk_code as usize), LPARAM(lparam));

            crate::debug_log::log_debug(&format!(
                "inject_key: POSTED to HWND=0x{:X}, vk_code=0x{:X}, scan_code=0x{:X}, action={:?}, attached={}",
                active_hwnd.0, vk_code, scan_code, action, attached
            ));

            if attached {
                let _ = AttachThreadInput(current_thread, target_thread, FALSE);
            }
        }
        return;
    }

    let scan_code = unsafe { MapVirtualKeyW(u32::from(vk_code), MAPVK_VK_TO_VSC) } as u16;

    let mut flags = match action {
        KeyAction::Down => KEYEVENTF_SCANCODE,
        KeyAction::Up => KEYEVENTF_KEYUP | KEYEVENTF_SCANCODE,
    };

    // Extended keys: right-side modifiers, arrow keys, Insert/Delete/Home/End/PgUp/PgDn, numpad Enter/Divide
    let is_extended = matches!(
        vk_code,
        0x21..=0x28 | 0x2D | 0x2E | 0x5B | 0x5C | 0xA1 | 0xA3 | 0xA5
    );
    if is_extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }

    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(0),
                wScan: scan_code,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };

    unsafe {
        SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    }
}

fn is_virtual_desktop(target_hwnd_val: usize) -> bool {
    use windows::Win32::System::StationsAndDesktops::{GetThreadDesktop, GetUserObjectInformationW, UOI_NAME};
    use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
    use windows::Win32::System::Threading::GetCurrentThreadId;
    use windows::Win32::Foundation::{HWND, HANDLE};

    if target_hwnd_val == 0 {
        crate::debug_log::log_debug("is_virtual_desktop: target_hwnd_val is 0");
        return false;
    }

    unsafe {
        let target_thread_id = GetWindowThreadProcessId(HWND(target_hwnd_val as isize), None);
        if target_thread_id != 0 {
            if let Ok(target_hdesk) = GetThreadDesktop(target_thread_id) {
                // 1. Try to check if name is not "default"
                let mut needed = 0;
                let _ = GetUserObjectInformationW(HANDLE(target_hdesk.0), UOI_NAME, None, 0, Some(&mut needed));
                crate::debug_log::log_debug(&format!("is_virtual_desktop: target_hdesk=0x{:X}, needed={}", target_hdesk.0, needed));
                if needed > 0 {
                    let mut buf = vec![0u16; (needed as usize) / 2];
                    if GetUserObjectInformationW(
                        HANDLE(target_hdesk.0),
                        UOI_NAME,
                        Some(buf.as_mut_ptr() as *mut _),
                        needed,
                        Some(&mut needed),
                    ).is_ok() {
                        let name = String::from_utf16_lossy(&buf);
                        let name_clean = name.trim_matches('\0').to_lowercase();
                        crate::debug_log::log_debug(&format!("is_virtual_desktop: desktop name='{}'", name_clean));
                        if name_clean != "default" {
                            crate::debug_log::log_debug("is_virtual_desktop: DETECTED VIRTUAL DESKTOP by name");
                            return true;
                        }
                    } else {
                        crate::debug_log::log_debug("is_virtual_desktop: GetUserObjectInformationW with buffer failed");
                    }
                } else {
                    crate::debug_log::log_debug("is_virtual_desktop: GetUserObjectInformationW size query failed");
                }
                // 2. Fallback: compare with current thread desktop
                let current_thread_id = GetCurrentThreadId();
                if let Ok(current_hdesk) = GetThreadDesktop(current_thread_id) {
                    crate::debug_log::log_debug(&format!("is_virtual_desktop: target_hdesk=0x{:X}, current_hdesk=0x{:X}", target_hdesk.0, current_hdesk.0));
                    if target_hdesk != current_hdesk {
                        crate::debug_log::log_debug("is_virtual_desktop: DETECTED VIRTUAL DESKTOP by hdesk mismatch");
                        return true;
                    }
                }
            } else {
                crate::debug_log::log_debug(&format!("is_virtual_desktop: GetThreadDesktop target failed for thread {}", target_thread_id));
            }
        } else {
            crate::debug_log::log_debug(&format!("is_virtual_desktop: GetWindowThreadProcessId failed for HWND 0x{:X}", target_hwnd_val));
        }
    }
    crate::debug_log::log_debug("is_virtual_desktop: DETECTED DEFAULT DESKTOP (false)");
    false
}

