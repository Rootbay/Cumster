use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebcamDevice {
    pub index: u32,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WebcamAction {
    /// Request enumeration of available webcams
    GetDevices,
    /// Start capturing from a specific webcam
    Start {
        device_index: u32,
        /// Target FPS (e.g. 15, 30)
        fps: u32,
    },
    /// Stop capturing
    Stop,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WebcamResponse {
    /// A single H.264 encoded NAL frame
    Frame {
        width: u16,
        height: u16,
        is_keyframe: bool,
        nal_data: Vec<u8>,
        timestamp_ms: u64,
        sequence: u64,
    },
    /// List of available webcam devices
    Devices {
        devices: Vec<WebcamDevice>,
    },
    /// Error from the webcam plugin
    Error {
        message: String,
    },
}
