#![cfg(windows)]

pub mod capture;
pub mod mf_encoder;
pub mod input;

pub enum CaptureBackend {
    Dxgi(crate::plugins::dxgi_capture::DxgiCapture),
    Gdi(crate::plugins::remotedesktop::windows::capture::GdiCapture),
}
