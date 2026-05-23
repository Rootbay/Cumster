use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioDevice {
    pub name: String,
    pub is_input: bool,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AudioAction {
    EnumerateDevices,
    StartStream {
        device_name: String,
        is_input: bool,
    },
    StopStream,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AudioResponse {
    DeviceList { devices: Vec<AudioDevice> },
    AudioData { data: Vec<u8> },
    StreamStarted { sample_rate: u32, channels: u16, is_f32: bool },
    Stopped,
    Error { message: String },
}
