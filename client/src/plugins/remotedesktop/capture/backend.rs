#[cfg(windows)]
pub enum CaptureBackend {
    Dxgi(crate::plugins::dxgi_capture::DxgiCapture),
    Gdi(crate::plugins::remotedesktop::capture::gdi::GdiCapture),
}

#[cfg(target_os = "linux")]
pub enum CaptureBackend {
    X11(crate::plugins::remotedesktop::capture::x11::X11Capture),
}

