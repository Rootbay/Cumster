use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DiskInfo {
    pub name: String,
    pub file_system: String,
    pub total_space: u64,
    pub available_space: u64,
    pub is_removable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NetworkInfo {
    pub name: String,
    pub mac_address: String,
}

/// Represents basic information about an infected client machine.
/// `last_seen` is populated server-side; the client leaves it as `None`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ClientInfo {
    pub hwid: String,
    pub hostname: String,
    pub domain: String,
    pub os_version: String,
    pub username: String,
    pub cpu_name: String,
    pub cpu_cores: usize,
    pub cpu_usage: f32,
    pub total_memory: u64,
    pub ram_usage: u64,
    pub gpu_name: Option<String>,
    pub disks: Vec<DiskInfo>,
    pub networks: Vec<NetworkInfo>,
    pub uptime: u64,
    pub is_admin: bool,
    pub active_window: Option<String>,
    pub ip_address: Option<String>,
    pub geo_location: Option<String>,
    pub isp: Option<String>,
    pub timezone: Option<String>,
    pub arch: String,
    pub last_boot: u64,
    pub hotfixes: Vec<String>,
    pub locale: String,
    pub antivirus: Option<Vec<String>>,
    #[serde(default)]
    pub ping: Option<u64>,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub country_code: Option<String>,
    #[serde(default)]
    pub last_seen: Option<String>,
    #[serde(default)]
    pub sleep_interval: Option<u64>,
    #[serde(default)]
    pub recent_windows: Option<Vec<String>>,
    #[serde(default)]
    pub installed_programs: Option<Vec<String>>,
    #[serde(default)]
    pub default_browser: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HeartbeatData {
    pub hwid: String,
    pub cpu_usage: f32,
    pub ram_usage: u64,
    pub active_window: Option<String>,
    pub recent_windows: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ClientHandshake {
    Full(ClientInfo),
    Heartbeat(HeartbeatData),
}

/// The response sent by the server after the client checks in.
#[cfg(not(target_arch = "wasm32"))]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerCheckinResponse {
    pub tasks: Vec<crate::protocol::command::PluginMessage>,
    pub next_sleep_secs: Option<f64>,
}

