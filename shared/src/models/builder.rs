use serde::{Deserialize, Serialize};

/// A record of a completed client build.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildRecord {
    pub id: i64,
    pub target: String,
    pub mode: String,
    pub config_json: String,
    pub artifact_path: Option<String>,
    pub artifact_size: Option<i64>,
    pub status: String,
    pub build_log: Option<String>,
    pub created_at: String,
}
