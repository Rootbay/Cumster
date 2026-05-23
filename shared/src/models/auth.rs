use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Key-value settings map used by the settings API.
pub type SettingsMap = HashMap<String, String>;

/// Sent from the UI to the API to authenticate an operator.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

/// Returned by the API on successful authentication.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub token: String,
    pub operator: OperatorInfo,
}

/// Public operator metadata (never contains the password hash).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OperatorInfo {
    pub id: i64,
    pub username: String,
    pub role: String,
    pub created_at: String,
}

/// Aggregated dashboard statistics returned by `/api/dashboard/stats`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct DashboardStats {
    pub total_clients: u64,
    pub online_clients: u64,
    pub offline_clients: u64,
    pub pending_tasks: u64,
    pub total_results: u64,
    pub recent_activity: Vec<ActivityEntry>,
}

/// A single entry in the activity feed.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActivityEntry {
    pub id: i64,
    pub hwid: Option<String>,
    pub action: String,
    pub plugin_id: Option<u16>,
    pub created_at: String,
}
