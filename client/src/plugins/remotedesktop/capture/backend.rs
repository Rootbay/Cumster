#[cfg(windows)]
pub enum CaptureBackend {
    Dxgi(crate::plugins::dxgi_capture::DxgiCapture),
    Gdi {
        hwnd: windows::Win32::Foundation::HWND,
        hdc_screen: windows::Win32::Graphics::Gdi::HDC,
        hdc_mem: windows::Win32::Graphics::Gdi::HDC,
        hbm: windows::Win32::Graphics::Gdi::HBITMAP,
        old_bm: windows::Win32::Graphics::Gdi::HGDIOBJ,
        pixel_ptr: *mut std::ffi::c_void,
        monitor_left: i32,
        monitor_top: i32,
    },
}

#[cfg(windows)]
impl Drop for CaptureBackend {
    fn drop(&mut self) {
        if let CaptureBackend::Gdi { hwnd, hdc_screen, hdc_mem, hbm, old_bm, .. } = self {
            use windows::Win32::Graphics::Gdi::{DeleteDC, DeleteObject, ReleaseDC, SelectObject};
            unsafe {
                SelectObject(*hdc_mem, *old_bm);
                let _ = DeleteObject(*hbm);
                let _ = DeleteDC(*hdc_mem);
                ReleaseDC(*hwnd, *hdc_screen);
                tracing::info!("CaptureBackend: GDI resources cleaned up automatically");
            }
        }
    }
}
