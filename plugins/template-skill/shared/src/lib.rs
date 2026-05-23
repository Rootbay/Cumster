use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TemplateAction {
    Echo { text: String },
    Ping,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TemplateResponse {
    Echoed { text: String },
    Pong,
}
