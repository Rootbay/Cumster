use anyhow::Result;
use async_trait::async_trait;
use shared::models::filemanager::{FileAction, FileEntry, FileResponse};

use super::Plugin;

pub struct FileManagerPlugin;

impl Default for FileManagerPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl FileManagerPlugin {
    #[must_use]
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Plugin for FileManagerPlugin {
    fn id(&self) -> u16 {
        3
    }

    fn name(&self) -> &'static str {
        "filemanager"
    }

    async fn handle_message(&self, _action_id: u16, payload: &[u8]) -> Result<Option<Vec<u8>>> {
        let action: FileAction = bincode::deserialize(payload)?;

        let response = tokio::task::spawn_blocking(move || match action {
            FileAction::ListDir { path } => list_directory(&path),
            FileAction::ReadFile { path } => read_file(&path),
            FileAction::WriteFile { path, data } => write_file(&path, &data),
            FileAction::PutFile { name, data } => put_file(&name, &data),
            FileAction::Delete { path } => delete_path(&path),
            FileAction::CreateDir { path } => create_directory(&path),
            FileAction::Rename { from, to } => rename_path(&from, &to),
        })
        .await?;

        let encoded = bincode::serialize(&response)?;
        Ok(Some(encoded))
    }
}

fn list_directory(path: &str) -> FileResponse {
    let dir_path = if path.is_empty() {
        #[cfg(windows)]
        {
            "C:\\".to_string()
        }
        #[cfg(not(windows))]
        {
            "/".to_string()
        }
    } else {
        path.to_string()
    };

    match std::fs::read_dir(&dir_path) {
        Ok(read_dir) => {
            let mut entries = Vec::new();
            for entry in read_dir.flatten() {
                let metadata = entry.metadata().ok();
                let is_dir = metadata.as_ref().is_some_and(std::fs::Metadata::is_dir);
                let size = metadata.as_ref().map_or(0, std::fs::Metadata::len);
                let modified = metadata
                    .as_ref()
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                    .map(|d| d.as_secs());
                let readonly = metadata
                    .as_ref()
                    .is_some_and(|m| m.permissions().readonly());

                entries.push(FileEntry {
                    name: entry.file_name().to_string_lossy().to_string(),
                    path: entry.path().to_string_lossy().to_string(),
                    is_dir,
                    size,
                    modified,
                    readonly,
                });
            }

            // Directories first, then alphabetical
            entries.sort_by(|a, b| {
                b.is_dir
                    .cmp(&a.is_dir)
                    .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            });

            FileResponse::DirListing {
                path: dir_path,
                entries,
            }
        }
        Err(e) => FileResponse::Error {
            message: format!("Failed to list '{dir_path}': {e}"),
        },
    }
}

fn read_file(path: &str) -> FileResponse {
    match std::fs::read(path) {
        Ok(data) => {
            let size = data.len() as u64;
            FileResponse::FileContent {
                path: path.to_string(),
                data,
                size,
            }
        }
        Err(e) => FileResponse::Error {
            message: format!("Failed to read '{path}': {e}"),
        },
    }
}

fn write_file(path: &str, data: &[u8]) -> FileResponse {
    match std::fs::write(path, data) {
        Ok(()) => FileResponse::Success {
            message: format!("Written: {path}"),
        },
        Err(e) => FileResponse::Error {
            message: format!("Failed to write '{path}': {e}"),
        },
    }
}

fn put_file(name: &str, data: &[u8]) -> FileResponse {
    let path = std::env::current_dir()
        .unwrap_or_else(|_| std::path::PathBuf::from("."))
        .join(name);
    match std::fs::write(&path, data) {
        Ok(()) => FileResponse::Success {
            message: format!("Uploaded: {}", path.display()),
        },
        Err(e) => FileResponse::Error {
            message: format!("Failed to upload '{}': {}", path.display(), e),
        },
    }
}

fn delete_path(path: &str) -> FileResponse {
    let p = std::path::Path::new(path);
    let result = if p.is_dir() {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    };

    match result {
        Ok(()) => FileResponse::Success {
            message: format!("Deleted: {path}"),
        },
        Err(e) => FileResponse::Error {
            message: format!("Failed to delete '{path}': {e}"),
        },
    }
}

fn create_directory(path: &str) -> FileResponse {
    match std::fs::create_dir_all(path) {
        Ok(()) => FileResponse::Success {
            message: format!("Created directory: {path}"),
        },
        Err(e) => FileResponse::Error {
            message: format!("Failed to create directory '{path}': {e}"),
        },
    }
}

fn rename_path(from: &str, to: &str) -> FileResponse {
    match std::fs::rename(from, to) {
        Ok(()) => FileResponse::Success {
            message: format!("Renamed '{from}' -> '{to}'"),
        },
        Err(e) => FileResponse::Error {
            message: format!("Failed to rename '{from}' to '{to}': {e}"),
        },
    }
}
