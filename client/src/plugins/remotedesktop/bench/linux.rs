#![cfg(target_os = "linux")]

pub enum CaptureBackend {
    X11(crate::plugins::remotedesktop::linux::capture::X11Capture),
}
