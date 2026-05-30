#![cfg(target_os = "macos")]

pub enum CaptureBackend {
    Macos(crate::plugins::remotedesktop::macos::capture::MacosCapture),
}
