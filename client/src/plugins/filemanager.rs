use anyhow::Result;
use async_trait::async_trait;
use shared::models::filemanager::{FileAction, FileEntry, FileResponse, FileErrorKind};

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
            FileAction::ReadFileChunk { path, offset, size } => read_file_chunk(&path, offset, size),
            FileAction::WriteFileChunk { path, offset, data, is_last } => {
                write_file_chunk(&path, offset, &data, is_last)
            }
        })
        .await?;

        let encoded = bincode::serialize(&response)?;
        Ok(Some(encoded))
    }
}

fn to_file_error_kind(err: &std::io::Error) -> FileErrorKind {
    match err.kind() {
        std::io::ErrorKind::PermissionDenied => FileErrorKind::PermissionDenied,
        std::io::ErrorKind::NotFound => FileErrorKind::NotFound,
        std::io::ErrorKind::AlreadyExists => FileErrorKind::AlreadyExists,
        _ => FileErrorKind::Unknown,
    }
}

fn map_io_error(e: std::io::Error, prefix: &str) -> FileResponse {
    let kind = to_file_error_kind(&e);
    FileResponse::DetailedError {
        error: kind,
        message: format!("{}: {}", prefix, e),
    }
}

fn list_directory(path: &str) -> FileResponse {
    #[cfg(windows)]
    if path.is_empty() {
        let mut entries = Vec::new();
        // Check which logical drives exist using non-blocking Windows API
        let drives_mask = unsafe { windows::Win32::Storage::FileSystem::GetLogicalDrives() };
        for letter in b'A'..=b'Z' {
            let drive_idx = letter - b'A';
            if (drives_mask & (1 << drive_idx)) != 0 {
                let drive_path = format!("{}:\\", letter as char);
                entries.push(FileEntry {
                    name: format!("{}:", letter as char),
                    path: drive_path,
                    is_dir: true,
                    size: 0,
                    modified: None,
                    readonly: false,
                });
            }
        }
        return FileResponse::DirListing {
            path: String::new(),
            entries,
        };
    }

    let dir_path = if path.is_empty() {
        #[cfg(not(windows))]
        {
            "/".to_string()
        }
        #[cfg(windows)]
        {
            "C:\\".to_string()
        }
    } else {
        path.to_string()
    };

    match std::fs::read_dir(&dir_path) {
        Ok(read_dir) => {
            let mut entries = Vec::new();
            for entry in read_dir.flatten() {
                // Truncate directory listing at 5,000 files to prevent OOM
                if entries.len() >= 5000 {
                    break;
                }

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

            // Directories first, then alphabetical (case-insensitive, zero-allocation, non-allocating sort)
            entries.sort_unstable_by(|a, b| {
                b.is_dir.cmp(&a.is_dir).then_with(|| {
                    let a_chars = a.name.chars().flat_map(char::to_lowercase);
                    let b_chars = b.name.chars().flat_map(char::to_lowercase);
                    a_chars.cmp(b_chars)
                })
            });

            FileResponse::DirListing {
                path: dir_path,
                entries,
            }
        }
        Err(e) => map_io_error(e, &format!("Failed to list '{dir_path}'")),
    }
}

fn read_file(path: &str) -> FileResponse {
    use std::io::Read;
    let mut file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) => return map_io_error(e, &format!("Failed to open '{path}'")),
    };
    let metadata = match file.metadata() {
        Ok(m) => m,
        Err(e) => return map_io_error(e, &format!("Failed to read metadata of '{path}'")),
    };
    if metadata.len() > 10 * 1024 * 1024 {
        return FileResponse::DetailedError {
            error: FileErrorKind::PermissionDenied,
            message: "File exceeds 10 MB limit. Please use chunked download to prevent memory exhaustion.".to_string(),
        };
    }

    // Limit read size to prevent OOM/DoS on special virtual files (metadata.len() == 0)
    let limit = 10 * 1024 * 1024;
    let mut data = Vec::with_capacity(metadata.len().min(limit) as usize);
    match file.by_ref().take(limit).read_to_end(&mut data) {
        Ok(bytes_read) => {
            if bytes_read as u64 >= limit {
                // Probe if there is more data remaining in the stream
                let mut probe = [0u8; 1];
                if let Ok(extra) = file.read(&mut probe) {
                    if extra > 0 {
                        return FileResponse::DetailedError {
                            error: FileErrorKind::PermissionDenied,
                            message: "File exceeds 10 MB limit. Please use chunked download to prevent memory exhaustion.".to_string(),
                        };
                    }
                }
            }
            let size = data.len() as u64;
            FileResponse::FileContent {
                path: path.to_string(),
                data,
                size,
            }
        }
        Err(e) => map_io_error(e, &format!("Failed to read '{path}'")),
    }
}

fn write_file(path: &str, data: &[u8]) -> FileResponse {
    match std::fs::write(path, data) {
        Ok(()) => FileResponse::Success {
            message: format!("Written: {path}"),
        },
        Err(e) => map_io_error(e, &format!("Failed to write '{path}'")),
    }
}

fn put_file(name: &str, data: &[u8]) -> FileResponse {
    let file_name = match std::path::Path::new(name).file_name() {
        Some(n) => n,
        None => {
            return FileResponse::DetailedError {
                error: FileErrorKind::PermissionDenied,
                message: "Invalid or empty filename provided".to_string(),
            }
        }
    };
    let path = std::env::current_dir()
        .unwrap_or_else(|_| std::path::PathBuf::from("."))
        .join(file_name);
    match std::fs::write(&path, data) {
        Ok(()) => FileResponse::Success {
            message: format!("Uploaded: {}", path.display()),
        },
        Err(e) => map_io_error(e, &format!("Failed to upload '{}'", path.display())),
    }
}

fn delete_path(path: &str) -> FileResponse {
    let is_dir = match std::fs::symlink_metadata(path) {
        Ok(meta) => meta.file_type().is_dir(),
        Err(e) => return map_io_error(e, &format!("Failed to read metadata of '{path}'")),
    };

    let result = if is_dir {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    };

    match result {
        Ok(()) => FileResponse::Success {
            message: format!("Deleted: {path}"),
        },
        Err(e) => map_io_error(e, &format!("Failed to delete '{path}'")),
    }
}

fn create_directory(path: &str) -> FileResponse {
    match std::fs::create_dir_all(path) {
        Ok(()) => FileResponse::Success {
            message: format!("Created directory: {path}"),
        },
        Err(e) => map_io_error(e, &format!("Failed to create directory '{path}'")),
    }
}

fn rename_path(from: &str, to: &str) -> FileResponse {
    match std::fs::rename(from, to) {
        Ok(()) => FileResponse::Success {
            message: format!("Renamed '{from}' -> '{to}'"),
        },
        Err(e) => map_io_error(e, &format!("Failed to rename '{from}' to '{to}'")),
    }
}

fn read_file_chunk(path: &str, offset: u64, size: u32) -> FileResponse {
    use std::io::{Read, Seek};
    let mut file = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(e) => return map_io_error(e, "Failed to open file"),
    };
    let total_size = match file.metadata() {
        Ok(m) => m.len(),
        Err(e) => return map_io_error(e, "Failed to get metadata"),
    };
    if let Err(e) = file.seek(std::io::SeekFrom::Start(offset)) {
        return map_io_error(e, "Failed to seek file");
    }
    
    // Clamp the chunk size to a maximum of 8 MB to prevent memory exhaustion / DoS
    const MAX_CHUNK_SIZE: u32 = 8 * 1024 * 1024;
    let remaining = if total_size > offset {
        total_size - offset
    } else {
        0
    };
    let read_size = (size as u64)
        .min(MAX_CHUNK_SIZE as u64)
        .min(remaining) as usize;
    
    let mut buffer = vec![0u8; read_size];
    match file.read(&mut buffer) {
        Ok(bytes_read) => {
            buffer.truncate(bytes_read);
            FileResponse::FileChunk {
                path: path.to_string(),
                offset,
                data: buffer,
                total_size,
            }
        }
        Err(e) => map_io_error(e, "Failed to read file chunk"),
    }
}

fn write_file_chunk(path: &str, offset: u64, data: &[u8], is_last: bool) -> FileResponse {
    use std::io::{Write, Seek};
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true);
    if offset == 0 {
        options.truncate(true);
    }
    
    let mut file = match options.open(path) {
        Ok(f) => f,
        Err(e) => return map_io_error(e, "Failed to open file for writing"),
    };
    if let Err(e) = file.seek(std::io::SeekFrom::Start(offset)) {
        return map_io_error(e, "Failed to seek file for writing");
    }
    match file.write_all(data) {
        Ok(()) => {
            if is_last {
                FileResponse::Success {
                    message: format!("Written (completed chunked upload): {path}"),
                }
            } else {
                FileResponse::Success {
                    message: format!("Written chunk at offset {offset}: {path}"),
                }
            }
        }
        Err(e) => map_io_error(e, "Failed to write file chunk"),
    }
}
