use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EnvRequest {
    GetEnv,
    SetEnv { key: String, value: String },
    RemoveEnv { key: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EnvResponse {
    EnvList(Vec<(String, String)>),
    Success { message: String },
    Error(String),
}
