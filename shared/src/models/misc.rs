use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenUrlRequest {
    pub url: String,
    pub browser: String, // "default", "chrome", "edge", "firefox", "brave"
    #[serde(default)]
    pub jumpscare: bool,
}
