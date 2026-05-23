use serde::{Deserialize, Serialize};
/// Represents a response sent from the client back to the server.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ClientResponse {
    pub origin_plugin_id: u16,
    pub status: ResponseStatus,
    pub message: Option<String>,
    pub data: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ResponseStatus {
    Success,
    Error,
}
