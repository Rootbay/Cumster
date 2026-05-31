/// Shared clipboard utilities for Win32.
/// Used by both the clipboard plugin and the keylogger plugin to avoid code duplication.

#[cfg(target_os = "windows")]
pub fn get_clipboard_text_win32() -> Result<String, String> {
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
