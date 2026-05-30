#![cfg(target_os = "macos")]

pub mod capture;
pub mod input;

pub enum CaptureBackend {
    Macos(crate::plugins::remotedesktop::macos::capture::MacosCapture),
}
