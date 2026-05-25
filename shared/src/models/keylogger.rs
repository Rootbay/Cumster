use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum KeyloggerAction {
    Start,
    Stop,
    StartOffline,
    StopOffline,
    FetchOfflineLogs,
    ClearOfflineLogs,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum KeyloggerResponse {
    Started,
    Stopped,
    OfflineStarted,
    OfflineStopped,
    Keystrokes { buffer: String },
    OfflineLogsFetched { data: Vec<u8> },
    OfflineLogsCleared,
    Error(String),
}
