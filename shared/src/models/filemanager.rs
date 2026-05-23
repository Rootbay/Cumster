use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FileAction {
    ListDir { path: String },
    ReadFile { path: String },
    WriteFile { path: String, data: Vec<u8> },
    PutFile { name: String, data: Vec<u8> },
    Delete { path: String },
    CreateDir { path: String },
    Rename { from: String, to: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<u64>,
    pub readonly: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FileResponse {
    DirListing {
        path: String,
        entries: Vec<FileEntry>,
    },
    FileContent {
        path: String,
        data: Vec<u8>,
        size: u64,
    },
    Success {
        message: String,
    },
    Error {
        message: String,
    },
}
