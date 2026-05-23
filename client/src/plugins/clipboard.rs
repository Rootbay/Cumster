use crate::plugins::Plugin;
use anyhow::Result;
use async_trait::async_trait;
use shared::models::clipboard::{ClipboardRequest, ClipboardResponse};
use shared::protocol::command::ACTION_CLIPBOARD;

pub struct ClipboardPlugin;

impl Default for ClipboardPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl ClipboardPlugin {
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    #[cfg(windows)]
    fn get_text(&self) -> Result<ClipboardResponse> {
        match self.get_clipboard_text_win32() {
            Ok(text) => Ok(ClipboardResponse::Text { text }),
            Err(e) => Ok(ClipboardResponse::Error(e)),
        }
    }

    #[cfg(windows)]
    fn set_text(&self, text: String) -> Result<ClipboardResponse> {
        match self.set_clipboard_text_win32(&text) {
            Ok(()) => Ok(ClipboardResponse::Success {
                message: "Clipboard text updated successfully.".to_string(),
            }),
            Err(e) => Ok(ClipboardResponse::Error(e)),
        }
    }

    #[cfg(windows)]
    fn get_clipboard_text_win32(&self) -> Result<String, String> {
        use windows::Win32::Foundation::{HGLOBAL, HWND};
        use windows::Win32::System::DataExchange::{
            CloseClipboard, GetClipboardData, OpenClipboard,
        };
        use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};

        unsafe {
            OpenClipboard(HWND(0)).map_err(|e| format!("Failed to open clipboard: {e}"))?;

            let format_unicode = 13u32; // CF_UNICODETEXT
            let handle_res = GetClipboardData(format_unicode);

            let handle = match handle_res {
                Ok(h) if !h.is_invalid() => h,
                _ => {
                    let _ = CloseClipboard();
                    return Err("Clipboard does not contain Unicode text or is empty.".to_string());
                }
            };

            let ptr = GlobalLock(HGLOBAL(handle.0 as *mut _));
            if ptr.is_null() {
                let _ = CloseClipboard();
                return Err("Failed to lock global memory.".to_string());
            }

            let max_bytes = GlobalSize(HGLOBAL(handle.0 as *mut _));
            let max_len = max_bytes / 2; // UTF-16 chars
            let mut len = 0;
            let ptr_u16 = ptr as *const u16;
            while len < max_len && *ptr_u16.add(len) != 0 {
                len += 1;
            }

            let slice = std::slice::from_raw_parts(ptr_u16, len);
            let text = String::from_utf16_lossy(slice);

            let _ = GlobalUnlock(HGLOBAL(handle.0 as *mut _));
            let _ = CloseClipboard();

            Ok(text)
        }
    }

    #[cfg(windows)]
    fn set_clipboard_text_win32(&self, text: &str) -> Result<(), String> {
        use windows::Win32::Foundation::{HANDLE, HWND};
        use windows::Win32::System::DataExchange::{
            CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
        };
        use windows::Win32::System::Memory::{
            GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock,
        };

        unsafe {
            let mut wide: Vec<u16> = text.encode_utf16().collect();
            wide.push(0); // Null terminator
            let size = wide.len() * std::mem::size_of::<u16>();

            OpenClipboard(HWND(0)).map_err(|e| format!("Failed to open clipboard: {e}"))?;
            if let Err(e) = EmptyClipboard() {
                let _ = CloseClipboard();
                return Err(format!("Failed to empty clipboard: {e}"));
            }

            let hmem = GlobalAlloc(GMEM_MOVEABLE, size).map_err(|e| {
                let _ = CloseClipboard();
                format!("Failed to allocate global memory: {e}")
            })?;

            let ptr = GlobalLock(hmem);
            if ptr.is_null() {
                let _ = CloseClipboard();
                return Err("Failed to lock global memory for writing.".to_string());
            }

            std::ptr::copy_nonoverlapping(wide.as_ptr(), ptr.cast::<u16>(), wide.len());

            let _ = GlobalUnlock(hmem);

            let format_unicode = 13u32; // CF_UNICODETEXT
            if let Err(e) = SetClipboardData(format_unicode, HANDLE(hmem.0 as isize)) {
                let _ = CloseClipboard();
                return Err(format!("Failed to set clipboard data: {e}"));
            }

            let _ = CloseClipboard();
            Ok(())
        }
    }

    #[cfg(not(windows))]
    fn get_text(&self) -> Result<ClipboardResponse> {
        Ok(ClipboardResponse::Error(
            "Clipboard operations are only supported on Windows clients.".to_string(),
        ))
    }

    #[cfg(not(windows))]
    fn set_text(&self, _text: String) -> Result<ClipboardResponse> {
        Ok(ClipboardResponse::Error(
            "Clipboard operations are only supported on Windows clients.".to_string(),
        ))
    }
}

#[async_trait]
impl Plugin for ClipboardPlugin {
    fn id(&self) -> u16 {
        9
    }

    fn name(&self) -> &'static str {
        "clipboard"
    }

    async fn handle_message(&self, action_id: u16, payload: &[u8]) -> Result<Option<Vec<u8>>> {
        if action_id == ACTION_CLIPBOARD {
            match bincode::deserialize::<ClipboardRequest>(payload) {
                Ok(req) => {
                    let response = match req {
                        ClipboardRequest::GetText => self.get_text()?,
                        ClipboardRequest::SetText { text } => self.set_text(text)?,
                    };
                    let encoded = bincode::serialize(&response)?;
                    Ok(Some(encoded))
                }
                Err(e) => {
                    tracing::error!("Failed to parse ClipboardRequest: {}", e);
                    let resp = ClipboardResponse::Error(e.to_string());
                    Ok(Some(bincode::serialize(&resp)?))
                }
            }
        } else {
            Ok(None)
        }
    }
}
