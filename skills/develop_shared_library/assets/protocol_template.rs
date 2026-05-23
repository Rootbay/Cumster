use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Represents a command sent from the server to the client.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "plugin", content = "action", rename_all = "snake_case")]
pub enum C2Command {
    /// Commands routed to the File Manager plugin
    FileManager(FileManagerAction),
    /// Commands routed to the SysInfo plugin
    SysInfo(SysInfoAction),
    // Add new plugins here...
}

/// Actions specific to the File Manager plugin
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileManagerAction {
    ListDirectory { path: String },
    DeleteFile { path: String },
    Upload { path: String, file_data_b64: String },
}

/// Actions specific to the SysInfo plugin
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SysInfoAction {
    GetBasicInfo,
    ListProcesses,
}

/// Represents a response sent from the client back to the server.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ClientResponse {
    /// Which plugin generated this response
    pub origin_plugin: String,
    pub status: ResponseStatus,
    /// An optional human-readable message or error description
    pub message: Option<String>,
    /// The actual JSON payload returned by the plugin
    pub data: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ResponseStatus {
    Success,
    Error,
}
