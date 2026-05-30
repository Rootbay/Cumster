#![cfg(target_os = "linux")]

pub mod capture;
pub mod vaapi;
pub mod input;

pub enum CaptureBackend {
    X11(crate::plugins::remotedesktop::linux::capture::X11Capture),
}
