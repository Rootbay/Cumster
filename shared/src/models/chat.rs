use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ChatAction {
    Open,
    Message(ChatMessage),
    Close,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub sender: String, // "Operator" or "Client"
    pub text: String,
    pub timestamp_ms: u64,
}
