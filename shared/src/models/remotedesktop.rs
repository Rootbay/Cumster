use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum CaptureBackendPreference {
    Auto,
    Dxgi,
    Gdi,
}

// ─── Actions (Server → Client) ───

/// Actions sent from the server/UI to the client to control remote desktop.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RemoteDesktopAction {
    /// Begin capturing the screen.
    StartCapture {
        /// Target FPS (1-60, default 30)
        fps: u8,
        /// H.264 quality / QP-like param (0=best, 51=worst, default ~23)
        quality: u8,
        /// Target width (0 = native resolution)
        width: u16,
        /// Target height (0 = native resolution)
        height: u16,
        /// Index of the monitor to capture
        monitor_index: u8,
        /// Preferred screen capture backend
        preferred_backend: CaptureBackendPreference,
    },
    /// Stop capturing.
    StopCapture,
    /// Forward mouse input.
    MouseInput {
        /// Normalized X position (0.0 - 1.0, relative to screen)
        x: f32,
        /// Normalized Y position (0.0 - 1.0, relative to screen)
        y: f32,
        button: MouseButton,
        action: MouseAction,
    },
    /// Forward keyboard input.
    KeyInput {
        /// Windows virtual key code
        vk_code: u16,
        action: KeyAction,
    },
    /// Adjust encoding parameters mid-session.
    SetParams {
        fps: Option<u8>,
        quality: Option<u8>,
    },
    /// Request a full keyframe (I-frame) for recovery.
    RequestKeyframe,
    /// Request enumeration of available monitors.
    EnumerateMonitors,
    /// Begin isolated application stream.
    StartAvnc {
        fps: u8,
        quality: u8,
        width: u16,
        height: u16,
        app_path: String,
        window_title: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MonitorInfo {
    pub id: u8,
    pub name: String,
    pub left: i32,
    pub top: i32,
    pub width: u16,
    pub height: u16,
    pub is_primary: bool,
}

// ─── Input Enums ───

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MouseAction {
    Down,
    Up,
    Move,
    RelativeMove { dx: i32, dy: i32 },
    Scroll { delta: i16 },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum KeyAction {
    Down,
    Up,
}

// ─── Responses (Client → Server) ───

/// Responses sent from the client back to the server during a remote desktop session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RemoteDesktopResponse {
    /// An encoded H.264 frame (one or more NAL units).
    Frame {
        /// Screen width in pixels
        width: u16,
        /// Screen height in pixels
        height: u16,
        /// true = IDR/keyframe, false = P-frame (delta)
        is_keyframe: bool,
        /// Raw H.264 NAL unit(s), Annex B format
        nal_data: Vec<u8>,
        /// Capture timestamp (ms since session start)
        timestamp_ms: u64,
        /// Frame sequence number for ordering
        sequence: u64,
    },
    /// Session status update.
    Status {
        capturing: bool,
        fps: f32,
        bitrate_kbps: u32,
        resolution: (u16, u16),
    },
    /// Error from the capture/encode pipeline.
    Error {
        message: String,
    },
    /// List of available monitors
    Monitors {
        monitors: Vec<MonitorInfo>,
    },
}
