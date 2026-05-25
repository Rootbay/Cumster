use serde::{Deserialize, Serialize};

// Core Actions
pub const ACTION_SYSINFO: u16 = 1;

// Shell Actions
pub const ACTION_EXECUTE_CMD: u16 = 2;
pub const ACTION_EXECUTE_STREAM: u16 = 3;
pub const ACTION_STREAM_INPUT: u16 = 4;

// File Manager Actions
pub const ACTION_FILE_OP: u16 = 10;

// Remote Desktop Actions
pub const ACTION_REMOTE_DESKTOP: u16 = 20;

// Task Manager Actions
pub const ACTION_TASK_MANAGER: u16 = 30;

// Audio Actions
pub const ACTION_AUDIO: u16 = 40;

// Webcam Actions
pub const ACTION_WEBCAM: u16 = 50;

// Registry Actions
pub const ACTION_REGISTRY: u16 = 60;

// Clipboard Actions
pub const ACTION_CLIPBOARD: u16 = 70;

// miscellaneous actions
pub const ACTION_OPEN_URL: u16 = 80;
pub const ACTION_CHAT: u16 = 90;
pub const ACTION_ENV: u16 = 100;
pub const ACTION_RECOVERY: u16 = 110;
pub const ACTION_NET_BENCH_START: u16 = 120;
pub const ACTION_NET_BENCH_DOWNLOAD_CHUNK: u16 = 121;
pub const ACTION_NET_BENCH_DOWNLOAD_STREAM_START: u16 = 122;

// Keylogger Actions
pub const ACTION_KEYLOGGER: u16 = 130;


// Plugin IDs
pub const PLUGIN_SHELL: u16 = 2;
pub const PLUGIN_FILE_MANAGER: u16 = 3;
pub const PLUGIN_REMOTE_DESKTOP: u16 = 4;
pub const PLUGIN_TASK_MANAGER: u16 = 5;
pub const PLUGIN_AUDIO: u16 = 6;
pub const PLUGIN_WEBCAM: u16 = 7;
pub const PLUGIN_REGISTRY: u16 = 8;
pub const PLUGIN_CLIPBOARD: u16 = 9;
pub const PLUGIN_MISC: u16 = 10;
pub const PLUGIN_CHAT: u16 = 11;
pub const PLUGIN_ENV: u16 = 12;
pub const PLUGIN_RECOVERY: u16 = 13;
pub const PLUGIN_NETWORK_BENCH: u16 = 14;
pub const PLUGIN_TROLLING: u16 = 15;
pub const PLUGIN_KEYLOGGER: u16 = 16;

pub const ACTION_SET_OVERLAY: u16 = 1;
pub const ACTION_SET_ROTATION: u16 = 2;
pub const ACTION_SET_TASKBAR: u16 = 3;
pub const ACTION_SET_DESKTOP: u16 = 4;
pub const ACTION_SET_INPUT_LOCK: u16 = 5;
pub const ACTION_SET_LOOP: u16 = 6;
pub const ACTION_SET_VOLUME: u16 = 7;
pub const ACTION_SET_MIC: u16 = 8;
pub const ACTION_SET_WALLPAPER: u16 = 9;
pub const ACTION_TTS_SPEAK: u16 = 10;

/// Represents a generic message sent to a dynamically loaded plugin.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginMessage {
    pub plugin_id: u16,
    pub action_id: u16,
    pub payload: Vec<u8>,
}
