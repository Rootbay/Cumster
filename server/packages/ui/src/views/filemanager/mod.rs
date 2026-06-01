mod context_menu;
mod file_list;
mod helpers;
mod sidebar;
mod toolbar;

use crate::auth_state::AuthState;
use crate::tab_state::TabState;
use dioxus::prelude::*;
use dioxus::html::HasFileData;
use shared::models::filemanager::{FileAction, FileEntry, FileResponse};
use shared::models::task::TaskResult;
use std::collections::HashMap;

use base64::Engine;
use context_menu::{ContextMenu, RenameDialog};
use file_list::FileList;
use sidebar::Sidebar;
use toolbar::Toolbar;



fn do_dispatch(
    auth: AuthState,
    hwid: String,
    action: FileAction,
    mut is_loading: Signal<bool>,
    mut status_msg: Signal<String>,
) {
    if hwid.is_empty() {
        return;
    }
    is_loading.set(true);
    status_msg.set("Waiting for client...".into());
    spawn(async move {
        let api_url = AuthState::api_url();
        if let Some(client) = auth.api_client() {
            let _ = client
                .post(format!("{}/api/clients/{}/files", api_url, hwid))
                .json(&action)
                .send()
                .await;
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn do_navigate(
    path: String,
    auth: AuthState,
    hwid: String,
    mut selected_idx: Signal<Option<usize>>,
    mut entries: Signal<Vec<FileEntry>>,
    mut path_input: Signal<String>,
    is_loading: Signal<bool>,
    mut status_msg: Signal<String>,
    directory_cache: Signal<HashMap<String, Vec<FileEntry>>>,
) {
    selected_idx.set(None);
    if let Some(cached_entries) = directory_cache.peek().get(&path) {
        entries.set(cached_entries.clone());
        status_msg.set(format!("✓ Loading latest... (Showing cached {} items)", cached_entries.len()));
    } else {
        entries.set(vec![]);
    }
    path_input.set(path.clone());
    do_dispatch(
        auth,
        hwid,
        FileAction::ListDir { path },
        is_loading,
        status_msg,
    );
}

#[allow(non_snake_case)]
#[component]
pub fn FileManager(hwid: String) -> Element {
    let auth = use_context::<AuthState>();
    let tab_state = use_context::<TabState>();
    let display_name = tab_state.tabs.read()
        .iter()
        .find(|t| t.client_hwid.as_deref() == Some(hwid.as_str()))
        .map(|t| {
            let user = t.client_username.as_deref().unwrap_or("Unknown");
            let host = t.client_hostname.as_deref().unwrap_or("Unknown");
            format!("{}@{}", user, host)
        })
        .unwrap_or_else(|| hwid.chars().take(8).collect::<String>());

    let mut path_input = use_signal(|| "C:\\".to_string());
    let mut entries = use_signal(Vec::<FileEntry>::new);
    let mut is_loading = use_signal(|| false);
    let mut last_result_id = use_signal(|| 0i64);
    let selected_idx = use_signal(|| None::<usize>);
    let mut status_msg = use_signal(|| "Ready".to_string());
    let mut item_count = use_signal(|| 0usize);
    
    // Target OS/Host Meta
    let mut client_info = use_signal(|| None::<shared::models::client::ClientInfo>);

    // History stacks
    let mut history = use_signal(Vec::<String>::new);
    let mut forward_history = use_signal(Vec::<String>::new);

    // Cache of directories: path -> entries
    let mut directory_cache = use_signal(HashMap::<String, Vec<FileEntry>>::new);

    // Pre-populate directory cache from results database history on mount
    let fetch_cached_dirs = {
        let hwid = hwid.clone();
        let auth = auth.clone();
        move || {
            let hwid = hwid.clone();
            let auth = auth.clone();
            spawn(async move {
                let api_url = AuthState::api_url();
                if let Some(client) = auth.api_client() {
                    let url = format!("{}/api/clients/{}/results?plugin_id=3&desc=true", api_url, hwid);
                    if let Ok(resp) = client.get(&url).send().await {
                        if let Ok(results) = resp.json::<Vec<TaskResult>>().await {
                            for result in results {
                                if let Some(data) = &result.data {
                                    if let Ok(fr) = serde_json::from_value::<FileResponse>(data.clone()) {
                                        if let FileResponse::DirListing { path, entries: e } = fr {
                                            if !directory_cache.peek().contains_key(&path) {
                                                directory_cache.write().insert(path, e);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            });
        }
    };

    let fetch_cached_clone_2 = fetch_cached_dirs.clone();
    use_effect(move || {
        fetch_cached_clone_2();
    });

    // Context menu state
    let mut ctx_show = use_signal(|| false);
    let ctx_x = use_signal(|| 0.0f64);
    let ctx_y = use_signal(|| 0.0f64);
    let ctx_entry = use_signal(|| None::<FileEntry>);
    let renaming = use_signal(|| false);
    let rename_value = use_signal(String::new);

    let mut downloading_file = use_signal(|| None::<FileEntry>);
    let mut editing_file = use_signal(|| None::<FileEntry>);
    let mut edit_content = use_signal(String::new);

    let mut download_buffer = use_signal(Vec::<u8>::new);
    let mut upload_file_path = use_signal(String::new);
    let mut upload_data = use_signal(Vec::<u8>::new);
    let mut upload_offset = use_signal(|| 0u64);
    let mut is_dragging = use_signal(|| false);


    let hwid_clone = hwid.clone();

    // Poll for results
    let poll_hwid = hwid.clone();
    use_future(move || {
        let poll_hwid = poll_hwid.clone();
        async move {
            loop {
                crate::sleep(std::time::Duration::from_secs(2)).await;
                if poll_hwid.is_empty() {
                    continue;
                }
                let url = format!(
                    "{}/api/clients/{}/results?plugin_id=3&since_id={}",
                    AuthState::api_url(),
                    poll_hwid,
                    *last_result_id.peek()
                );
                if let Some(client) = auth.api_client() {
                    if let Ok(resp) = client.get(&url).send().await {
                        if let Ok(results) = resp.json::<Vec<TaskResult>>().await {
                            for result in results {
                                if result.id > *last_result_id.peek() {
                                    last_result_id.set(result.id);
                                }
                                if let Some(data) = &result.data {
                                    if let Ok(fr) =
                                        serde_json::from_value::<FileResponse>(data.clone())
                                    {
                                        match fr {
                                            FileResponse::DirListing { path, entries: e } => {
                                                item_count.set(e.len());
                                                entries.set(e.clone());
                                                path_input.set(path.clone());
                                                status_msg.set(format!("{} items", item_count.peek()));
                                                directory_cache.write().insert(path, e);
                                            }
                                            FileResponse::Success { message } => {
                                                status_msg.set(format!("✓ {}", message));
                                                
                                                if !upload_file_path.peek().is_empty() {
                                                    let path = upload_file_path.peek().clone();
                                                    let offset = *upload_offset.peek() + 4 * 1024 * 1024;
                                                    let data = upload_data.peek();
                                                    if offset < data.len() as u64 {
                                                        upload_offset.set(offset);
                                                        let chunk_size = 4 * 1024 * 1024;
                                                        let end = (offset as usize + chunk_size).min(data.len());
                                                        let chunk_data = data[offset as usize..end].to_vec();
                                                        let is_last = end == data.len();
                                                        
                                                        status_msg.set(format!(
                                                            "Uploading chunk ({:.1}MB / {:.1}MB)...",
                                                            offset as f64 / 1024.0 / 1024.0,
                                                            data.len() as f64 / 1024.0 / 1024.0
                                                        ));
                                                        
                                                        do_dispatch(
                                                            auth,
                                                            poll_hwid.clone(),
                                                            FileAction::WriteFileChunk {
                                                                path,
                                                                offset,
                                                                data: chunk_data,
                                                                is_last,
                                                            },
                                                            is_loading,
                                                            status_msg,
                                                        );
                                                    } else {
                                                        // Done chunked upload!
                                                        drop(data);
                                                        upload_file_path.set(String::new());
                                                        upload_data.set(Vec::new());
                                                        upload_offset.set(0);
                                                        status_msg.set("Upload complete".into());
                                                        
                                                        // Refresh directory listing
                                                        do_navigate(
                                                            path_input(),
                                                            auth,
                                                            poll_hwid.clone(),
                                                            selected_idx,
                                                            entries,
                                                            path_input,
                                                            is_loading,
                                                            status_msg,
                                                            directory_cache,
                                                        );
                                                    }
                                                }
                                            }
                                            FileResponse::FileContent {
                                                path,
                                                data,
                                                size: _,
                                             } => {
                                                if downloading_file.peek()
                                                    .as_ref()
                                                    .is_some_and(|e| e.path == path)
                                                {
                                                    let b64 =
                                                        base64::engine::general_purpose::STANDARD
                                                            .encode(&data);
                                                    let name = downloading_file.peek().as_ref().unwrap().name.clone();
                                                    let js = format!("
                                                        const a = document.createElement('a');
                                                        a.href = 'data:application/octet-stream;base64,{}';
                                                        a.download = '{}';
                                                        a.click();
                                                    ", b64, name);
                                                    let _ = document::eval(&js);
                                                    downloading_file.set(None);
                                                    status_msg.set("Download complete".into());
                                                } else if editing_file.peek()
                                                    .as_ref()
                                                    .is_some_and(|e| e.path == path)
                                                {
                                                    let text =
                                                        String::from_utf8_lossy(&data).into_owned();
                                                    edit_content.set(text);
                                                    status_msg.set("Ready to edit".into());
                                                }
                                            }
                                            FileResponse::FileChunk {
                                                path,
                                                offset,
                                                data,
                                                total_size,
                                            } => {
                                                if downloading_file.peek()
                                                    .as_ref()
                                                    .is_some_and(|e| e.path == path)
                                                {
                                                    // Append chunk data
                                                    let mut buf = download_buffer.write();
                                                    let end_offset = offset as usize + data.len();
                                                    if buf.len() < end_offset {
                                                        buf.resize(end_offset, 0);
                                                    }
                                                    buf[offset as usize..end_offset].copy_from_slice(&data);

                                                    let next_offset = end_offset as u64;
                                                    if next_offset < total_size {
                                                        status_msg.set(format!(
                                                            "Downloading chunk ({:.1}MB / {:.1}MB)...",
                                                            next_offset as f64 / 1024.0 / 1024.0,
                                                            total_size as f64 / 1024.0 / 1024.0
                                                        ));
                                                        do_dispatch(
                                                            auth,
                                                            poll_hwid.clone(),
                                                            FileAction::ReadFileChunk {
                                                                path: path.clone(),
                                                                offset: next_offset,
                                                                size: 4 * 1024 * 1024,
                                                            },
                                                            is_loading,
                                                            status_msg,
                                                        );
                                                    } else {
                                                        // Done chunked download!
                                                        let b64 = base64::engine::general_purpose::STANDARD
                                                            .encode(&*buf);
                                                        let name = downloading_file.peek().as_ref().unwrap().name.clone();
                                                        let js = format!("
                                                            const a = document.createElement('a');
                                                            a.href = 'data:application/octet-stream;base64,{}';
                                                            a.download = '{}';
                                                            a.click();
                                                        ", b64, name);
                                                        let _ = document::eval(&js);
                                                        drop(buf);
                                                        downloading_file.set(None);
                                                        download_buffer.set(Vec::new());
                                                        status_msg.set("Download complete".into());
                                                    }
                                                }
                                            }
                                            FileResponse::DetailedError { error, message } => {
                                                status_msg.set(format!("❌ {:?}", error));
                                                // Reset chunk upload and download state machines on error
                                                upload_file_path.set(String::new());
                                                upload_data.set(Vec::new());
                                                upload_offset.set(0);
                                                downloading_file.set(None);
                                                download_buffer.set(Vec::new());

                                                let js = format!("alert('Error: {}');", message.replace('\'', "\\'"));
                                                let _ = document::eval(&js);
                                            }
                                            FileResponse::Error { message } => {
                                                status_msg.set("❌ Error".into());
                                                // Reset chunk upload and download state machines on error
                                                upload_file_path.set(String::new());
                                                upload_data.set(Vec::new());
                                                upload_offset.set(0);
                                                downloading_file.set(None);
                                                download_buffer.set(Vec::new());

                                                let js = format!("alert('Error: {}');", message.replace('\'', "\\'"));
                                                let _ = document::eval(&js);
                                            }
                                        }
                                    }
                                }
                                is_loading.set(false);
                            }
                        }
                    }
                }
            }
        }
    });

    let init_hwid = hwid.clone();
    use_effect(move || {
        if !init_hwid.is_empty() {
            let hwid_val = init_hwid.clone();
            spawn(async move {
                let api_url = AuthState::api_url();
                let mut resolved_os_is_windows = true;
                if let Some(client) = auth.api_client() {
                    if let Ok(resp) = client.get(format!("{}/api/clients", api_url)).send().await {
                        if let Ok(clients) = resp.json::<Vec<shared::models::client::ClientInfo>>().await {
                            if let Some(info) = clients.into_iter().find(|c| c.hwid == hwid_val) {
                                resolved_os_is_windows = info.os_version.to_lowercase().contains("windows");
                                client_info.set(Some(info));
                            }
                        }
                    }
                }
                
                let start_path = if resolved_os_is_windows {
                    "C:\\".to_string()
                } else {
                    "/".to_string()
                };
                
                do_navigate(
                    start_path,
                    auth,
                    hwid_val,
                    selected_idx,
                    entries,
                    path_input,
                    is_loading,
                    status_msg,
                    directory_cache,
                );
            });
        }
    });

    let h = use_signal(move || hwid_clone.clone());

    let on_navigate = move |path: String| {
        let current = path_input();
        if current != path {
            history.write().push(current);
            forward_history.write().clear();
        }
        do_navigate(
            path,
            auth,
            h(),
            selected_idx,
            entries,
            path_input,
            is_loading,
            status_msg,
            directory_cache,
        );
    };

    let handle_upload = {
        let auth = auth.clone();
        let path_input = path_input.clone();
        let mut upload_file_path = upload_file_path.clone();
        let mut upload_data = upload_data.clone();
        let mut upload_offset = upload_offset.clone();
        let is_loading = is_loading.clone();
        let mut status_msg = status_msg.clone();
        let h_hwid = h.clone();
        move |name: String, data: Vec<u8>| {
            let current_path = path_input();
            let is_slash = current_path.contains('/');
            let path = if current_path.ends_with('\\') || current_path.ends_with('/') {
                format!("{}{}", current_path, name)
            } else if is_slash {
                format!("{}/{}", current_path, name)
            } else {
                format!("{}\\{}", current_path, name)
            };
            if data.len() > 10 * 1024 * 1024 {
                upload_file_path.set(path.clone());
                upload_data.set(data.clone());
                upload_offset.set(0);
                
                let chunk_size = 4 * 1024 * 1024;
                let chunk_data = data[0..chunk_size.min(data.len())].to_vec();
                let is_last = chunk_data.len() == data.len();
                
                status_msg.set(format!("Uploading chunk 1 (0 / {} bytes)...", data.len()));
                do_dispatch(
                    auth.clone(),
                    h_hwid(),
                    FileAction::WriteFileChunk {
                        path,
                        offset: 0,
                        data: chunk_data,
                        is_last,
                    },
                    is_loading,
                    status_msg,
                );
            } else {
                do_dispatch(
                    auth.clone(),
                    h_hwid(),
                    FileAction::WriteFile {
                        path,
                        data,
                    },
                    is_loading,
                    status_msg,
                );
            }
        }
    };

    let bounce_style = r#"
        @keyframes premium-bounce {
            0%, 100% { transform: translateY(0); }
            50% { transform: translateY(-10px); }
        }
    "#;

    rsx! {
        div {
            style: "display:flex;flex-direction:column;height:100%;width:100%;background:transparent;color:var(--text);font-family:'Segoe UI Variable','Segoe UI',system-ui,sans-serif;font-size:14px;border-radius:8px;overflow:hidden;position:relative;",
            onclick: move |_| {
                ctx_show.set(false);
            },
            ondragover: move |e| {
                e.prevent_default();
            },
            ondragenter: move |e| {
                e.prevent_default();
                is_dragging.set(true);
            },
            ondrop: {
                let up = handle_upload.clone();
                move |e: DragEvent| {
                    e.prevent_default();
                    is_dragging.set(false);
                    let files = e.files();
                    let mut upload_cb = up.clone();
                    spawn(async move {
                        for file in files {
                            let name = file.name();
                            if let Ok(bytes) = file.read_bytes().await {
                                let filename = if let Some(idx) = name.rfind('/') {
                                    name[idx + 1..].to_string()
                                } else if let Some(idx) = name.rfind('\\') {
                                    name[idx + 1..].to_string()
                                } else {
                                    name.clone()
                                };
                                upload_cb(filename, bytes.to_vec());
                            }
                        }
                    });
                }
            },

            style { "{bounce_style}" }

            div {
                style: {
                    let pe = if is_dragging() { "auto" } else { "none" };
                    let op = if is_dragging() { "1" } else { "0" };
                    let vis = if is_dragging() { "visible" } else { "hidden" };
                    format!("position:absolute;inset:0;background:rgba(10,11,14,0.65);backdrop-filter:blur(8px);display:flex;flex-direction:column;align-items:center;justify-content:center;z-index:9999;border:2px dashed var(--accent);border-radius:8px;margin:8px;transition:all 0.25s ease-in-out;box-shadow:inset 0 0 40px rgba(0,0,0,0.5);pointer-events:{pe};opacity:{op};visibility:{vis};")
                },
                ondragover: move |e| {
                    e.prevent_default();
                },
                ondragenter: move |e| {
                    e.prevent_default();
                },
                ondragleave: move |e| {
                    e.prevent_default();
                    is_dragging.set(false);
                },
                ondrop: {
                    let up = handle_upload.clone();
                    move |e: DragEvent| {
                        e.prevent_default();
                        is_dragging.set(false);
                        let files = e.files();
                        let mut upload_cb = up.clone();
                        spawn(async move {
                            for file in files {
                                let name = file.name();
                                if let Ok(bytes) = file.read_bytes().await {
                                    let filename = if let Some(idx) = name.rfind('/') {
                                        name[idx + 1..].to_string()
                                    } else if let Some(idx) = name.rfind('\\') {
                                        name[idx + 1..].to_string()
                                    } else {
                                        name.clone()
                                    };
                                    upload_cb(filename, bytes.to_vec());
                                }
                            }
                        });
                    }
                },
                div {
                    style: "display:flex;flex-direction:column;align-items:center;gap:16px;pointer-events:none;animation: premium-bounce 1.5s infinite ease-in-out;",
                    span {
                        style: "font-size:4rem;text-shadow:0 0 20px rgba(255,123,36,0.3);",
                        "📥"
                    }
                    span {
                        style: "font-size:18px;font-weight:700;color:var(--text-primary);letter-spacing:1px;text-transform:uppercase;text-align:center;",
                        "Drop files here to upload"
                    }
                    span {
                        style: "font-size:12px;color:var(--text-muted);opacity:0.8;",
                        "Upload directly to the current directory"
                    }
                }
            }

            Toolbar {
                display_name,
                path_input,
                can_go_back: !history.read().is_empty(),
                can_go_forward: !forward_history.read().is_empty(),
                on_back: move |_| {
                    if let Some(prev) = history.write().pop() {
                        let current = path_input();
                        forward_history.write().push(current);
                        do_navigate(
                            prev,
                            auth,
                            h(),
                            selected_idx,
                            entries,
                            path_input,
                            is_loading,
                            status_msg,
                            directory_cache,
                        );
                    }
                },
                on_forward: move |_| {
                    if let Some(next) = forward_history.write().pop() {
                        let current = path_input();
                        history.write().push(current);
                        do_navigate(
                            next,
                            auth,
                            h(),
                            selected_idx,
                            entries,
                            path_input,
                            is_loading,
                            status_msg,
                            directory_cache,
                        );
                    }
                },
                on_navigate: {
                    let mut on_nav = on_navigate.clone();
                    move |p| on_nav(p)
                },
                on_upload: {
                    let mut up = handle_upload.clone();
                    move |(name, data)| up(name, data)
                },
            }

            div { style: "display:flex;flex:1;overflow:hidden;",
                Sidebar {
                    client_info: client_info(),
                    on_navigate: {
                        let mut on_nav = on_navigate.clone();
                        move |p| on_nav(p)
                    },
                }
                FileList {
                    entries,
                    is_loading,
                    selected_idx,
                    ctx_show,
                    ctx_x,
                    ctx_y,
                    ctx_entry,
                    on_navigate: {
                        let mut on_nav = on_navigate.clone();
                        move |p| on_nav(p)
                    },
                }
            }

            ContextMenu {
                ctx_show,
                ctx_x,
                ctx_y,
                ctx_entry,
                path_input,
                status_msg,
                renaming,
                rename_value,
                on_navigate: {
                    let mut on_nav = on_navigate.clone();
                    move |p| on_nav(p)
                },
                on_dispatch: move |action: FileAction| {
                    do_dispatch(auth, h(), action, is_loading, status_msg);
                },
                on_download: move |entry: FileEntry| {
                    download_buffer.set(Vec::new());
                    if entry.size > 10 * 1024 * 1024 {
                        downloading_file.set(Some(entry.clone()));
                        status_msg.set(format!("Downloading chunk 1 (0 / {} bytes)...", entry.size));
                        do_dispatch(
                            auth,
                            h(),
                            FileAction::ReadFileChunk {
                                path: entry.path.clone(),
                                offset: 0,
                                size: 4 * 1024 * 1024,
                            },
                            is_loading,
                            status_msg,
                        );
                    } else {
                        downloading_file.set(Some(entry.clone()));
                        do_dispatch(
                            auth,
                            h(),
                            FileAction::ReadFile {
                                path: entry.path,
                            },
                            is_loading,
                            status_msg,
                        );
                    }
                },
                on_edit: move |entry: FileEntry| {
                    editing_file.set(Some(entry.clone()));
                    do_dispatch(
                        auth,
                        h(),
                        FileAction::ReadFile {
                            path: entry.path,
                        },
                        is_loading,
                        status_msg,
                    );
                },
            }

            RenameDialog {
                renaming,
                rename_value,
                ctx_entry,
                on_dispatch: move |action: FileAction| {
                    do_dispatch(auth, h(), action, is_loading, status_msg);
                },
            }

            // Editor Dialog
            if let Some(entry) = editing_file() {
                div { style: "position:absolute;inset:0;background:rgba(0,0,0,0.5);display:flex;align-items:center;justify-content:center;z-index:10000;",
                    div { style: "background:#1e1e1e;border:1px solid #444;border-radius:8px;padding:20px;width:80%;height:80%;display:flex;flex-direction:column;box-shadow:0 12px 40px rgba(0,0,0,0.6);",
                        div { style: "font-size:16px;font-weight:600;margin-bottom:12px;color:#e2e8f0;",
                            "Editing: {entry.name}"
                        }
                        textarea {
                            class: "premium-input premium-input-mono",
                            style: "flex: 1; resize: none;",
                            value: "{edit_content}",
                            oninput: move |e| edit_content.set(e.value()),
                        }
                        div { style: "display:flex;gap:12px;justify-content:flex-end;margin-top:16px;",
                            button {
                                style: "padding:8px 20px;background:transparent;border:1px solid #555;border-radius:6px;color:#ccc;cursor:pointer;",
                                onclick: move |_| {
                                    editing_file.set(None);
                                    edit_content.set(String::new());
                                },
                                "Cancel"
                            }
                            button {
                                style: "padding:8px 20px;background:#0078d4;border:none;border-radius:6px;color:#fff;cursor:pointer;",
                                onclick: move |_| {
                                    let data = edit_content().into_bytes();
                                    do_dispatch(
                                        auth,
                                        h(),
                                        FileAction::WriteFile {
                                            path: entry.path.clone(),
                                            data,
                                        },
                                        is_loading,
                                        status_msg,
                                    );
                                    editing_file.set(None);
                                    edit_content.set(String::new());
                                },
                                "Save"
                            }
                        }
                    }
                }
            }

            // Status Bar
            div {
                style: "display:flex;align-items:center;justify-content:space-between;padding:6px 16px;background:var(--surface-glass);backdrop-filter:blur(8px);border-top:1px solid var(--border-subtle);font-size:11px;color:var(--text-secondary);font-family:monospace;letter-spacing:0.3px;",
                span { class: "font-semibold", "{item_count()} ITEMS" }
                span {
                    class: "flex items-center gap-1.5",
                    if is_loading() {
                        span {
                            class: "w-1.5 h-1.5 rounded-full bg-[var(--accent)]",
                            style: "box-shadow: 0 0 8px var(--accent); animation: premium-fade 1.2s infinite ease-in-out;"
                        }
                    }
                    span { "{status_msg.read().to_uppercase()}" }
                }
            }
        }
    }
}
