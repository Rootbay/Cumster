#[cfg(windows)]
pub enum CaptureBackend {
    Dxgi(crate::plugins::dxgi_capture::DxgiCapture),
    Gdi(crate::plugins::remotedesktop::capture::gdi::GdiCapture),
}
