use serde::{Deserialize, Serialize};

/// A stored task result returned by the API.
/// The `data` field contains plugin-specific JSON (decoded from bincode on the server).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskResult {
    pub id: i64,
    pub hwid: String,
    pub plugin_id: u16,
    pub status: String,
    pub message: Option<String>,
    /// Plugin-specific response data, decoded to JSON by the server.
    pub data: Option<serde_json::Value>,
    pub created_at: String,
}
