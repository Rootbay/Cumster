#![cfg(windows)]

pub mod capture;
pub mod mf_encoder;
pub mod input;

pub enum CaptureBackend {
    Dxgi(crate::plugins::dxgi_capture::DxgiCapture),
    Gdi(crate::plugins::remotedesktop::windows::capture::GdiCapture),
}

pub fn get_physical_window_rect(
    hwnd: ::windows::Win32::Foundation::HWND,
    lprect: *mut ::windows::Win32::Foundation::RECT,
) -> ::windows::Win32::Foundation::BOOL {
    type GetPhysicalWindowRectFn = unsafe extern "system" fn(
        ::windows::Win32::Foundation::HWND,
        *mut ::windows::Win32::Foundation::RECT,
    ) -> ::windows::Win32::Foundation::BOOL;

    static FUNC: std::sync::OnceLock<Option<GetPhysicalWindowRectFn>> = std::sync::OnceLock::new();

    let func_opt = FUNC.get_or_init(|| {
        unsafe {
            use windows::Win32::System::LibraryLoader::{GetProcAddress, GetModuleHandleW};
            use windows::core::{PCWSTR, PCSTR};
            
            let name: Vec<u16> = "user32.dll\0".encode_utf16().collect();
            let h_user32 = GetModuleHandleW(PCWSTR(name.as_ptr())).unwrap_or_default();
            if h_user32.is_invalid() {
                return None;
            }
            let addr = GetProcAddress(h_user32, PCSTR("GetPhysicalWindowRect\0".as_ptr()));
            addr.map(|f| std::mem::transmute::<_, GetPhysicalWindowRectFn>(f))
        }
    });

    if let Some(func) = func_opt {
        unsafe { func(hwnd, lprect) }
    } else {
        unsafe {
            let _ = ::windows::Win32::UI::WindowsAndMessaging::GetWindowRect(hwnd, lprect);
            ::windows::Win32::Foundation::BOOL(1)
        }
    }
}
