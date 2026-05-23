use shared::models::filemanager::FileEntry;

pub fn fmt_size(b: u64) -> String {
    if b < 1024 { format!("{} B", b) }
    else if b < 1048576 { format!("{:.1} KB", b as f64 / 1024.0) }
    else if b < 1073741824 { format!("{:.1} MB", b as f64 / 1048576.0) }
    else { format!("{:.2} GB", b as f64 / 1073741824.0) }
}

pub fn fmt_date(ts: Option<u64>) -> String {
    ts.and_then(|s| chrono::DateTime::from_timestamp(s as i64, 0))
        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_default()
}

pub fn file_ext(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or("")
}

pub fn file_type_label(entry: &FileEntry) -> String {
    if entry.is_dir { return "File folder".into(); }
    match file_ext(&entry.name).to_lowercase().as_str() {
        "exe" => "Application",
        "dll" => "DLL File",
        "txt" | "log" => "Text Document",
        "pdf" => "PDF Document",
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" => "Image",
        "mp4" | "avi" | "mkv" | "mov" => "Video",
        "mp3" | "wav" | "flac" => "Audio",
        "zip" | "rar" | "7z" | "tar" | "gz" => "Archive",
        "doc" | "docx" => "Word Document",
        "xls" | "xlsx" => "Excel Spreadsheet",
        "rs" => "Rust Source",
        "py" => "Python Script",
        "js" | "ts" => "Script",
        "json" => "JSON File",
        "toml" | "yaml" | "yml" => "Config File",
        "html" | "htm" => "HTML Document",
        "css" => "Style Sheet",
        "bat" | "cmd" | "ps1" => "Script",
        "sys" | "ini" | "cfg" => "System File",
        "lnk" => "Shortcut",
        "" => "File",
        ext => return format!("{} File", ext.to_uppercase()),
    }.into()
}

pub fn file_icon(entry: &FileEntry) -> &'static str {
    if entry.is_dir { return "📁"; }
    match file_ext(&entry.name).to_lowercase().as_str() {
        "exe" => "⚙️",
        "txt" | "log" | "md" => "📝",
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "webp" | "ico" => "🖼️",
        "mp4" | "avi" | "mkv" | "mov" => "🎬",
        "mp3" | "wav" | "flac" => "🎵",
        "zip" | "rar" | "7z" | "tar" | "gz" => "📦",
        "pdf" => "📕",
        "dll" | "sys" => "⚙️",
        "rs" | "py" | "js" | "ts" | "c" | "cpp" | "h" | "cs" | "java" => "📜",
        "json" | "toml" | "yaml" | "yml" | "xml" | "ini" | "cfg" => "🔧",
        "html" | "htm" | "css" => "🌐",
        "bat" | "cmd" | "ps1" | "sh" => "📋",
        "lnk" => "🔗",
        _ => "📄",
    }
}
