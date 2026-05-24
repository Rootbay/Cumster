use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OverlayRequest {
    pub active: bool,
    pub overlay_type: String, // "black", "updates", "bsod"
    pub duration: i32,        // seconds (0 = indefinite)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RotationRequest {
    pub rotation: i32, // 0, 90, 180, 270
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskbarRequest {
    pub hidden: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopRequest {
    pub hidden: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputLockRequest {
    pub locked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoopRequest {
    pub active: bool,
    pub loop_type: String, // "beep", "msgbox", "mouselock", "cdopen"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolumeRequest {
    pub level: i32, // 0-100
    pub mute: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MicRequest {
    pub level: i32, // 0-100
    pub mute: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WallpaperRequest {
    pub url: String,
    pub action: String, // "set", "remove"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TtsRequest {
    pub text: String,
}
