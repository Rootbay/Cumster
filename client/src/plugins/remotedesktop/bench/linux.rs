#![cfg(target_os = "linux")]

pub enum CaptureBackend {
    X11(crate::plugins::remotedesktop::capture::x11::X11Capture),
}
