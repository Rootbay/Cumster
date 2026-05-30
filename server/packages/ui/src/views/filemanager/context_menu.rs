use dioxus::prelude::*;
use lucide_dioxus::{Copy, Download, FileText, FolderOpen, FolderPlus, Pencil, RefreshCw, Trash2};
use shared::models::filemanager::{FileAction, FileEntry};

#[allow(non_snake_case)]
#[component]
pub fn ContextMenu(
    ctx_show: Signal<bool>,
    ctx_x: Signal<f64>,
    ctx_y: Signal<f64>,
    ctx_entry: Signal<Option<FileEntry>>,
    path_input: Signal<String>,
    status_msg: Signal<String>,
    renaming: Signal<bool>,
    rename_value: Signal<String>,
    on_navigate: EventHandler<String>,
    on_dispatch: EventHandler<FileAction>,
    on_download: EventHandler<FileEntry>,
    on_edit: EventHandler<FileEntry>,
) -> Element {
    if !ctx_show() {
        return rsx! {};
    }

    rsx! {
        div {
            class: "fixed w-56 bg-[var(--surface-glass)] backdrop-blur-md border border-[var(--border-subtle)] rounded shadow-2xl py-1.5 z-[200] font-['Inter'] flex flex-col shadow-black/50 text-[var(--text-primary)]",
            style: "left: {ctx_x()}px; top: {ctx_y()}px;",
            onclick: move |e: Event<MouseData>| {
                e.stop_propagation();
            },

            div { class: "px-3 py-1 text-[10px] font-semibold text-[var(--text-secondary)] uppercase tracking-wider mb-0.5", "File Actions" }

            // Open (navigate into dirs)
            if ctx_entry().is_some_and(|e| e.is_dir) {
                {
                    let path = ctx_entry().unwrap().path.clone();
                    rsx! {
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            onclick: move |_| {
                                ctx_show.set(false);
                                on_navigate.call(path.clone());
                            },
                            FolderOpen { size: 14 }
                            span { "Open" }
                        }
                    }
                }
            }

            // Copy Path
            if let Some(entry) = ctx_entry() {
                {
                    let path = entry.path.clone();
                    rsx! {
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            onclick: move |_| {
                                ctx_show.set(false);
                                status_msg.set(format!("Copied: {}", path));
                            },
                            Copy { size: 14 }
                            span { "Copy Path" }
                        }
                    }
                }
            }

            div { class: "h-px w-full bg-[var(--border-subtle)] my-1" }

            // Download
            if let Some(entry) = ctx_entry() {
                if !entry.is_dir {
                    button {
                        class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                        onclick: move |_| {
                            ctx_show.set(false);
                            on_download.call(entry.clone());
                        },
                        Download { size: 14 }
                        span { "Download" }
                    }
                }
            }

            // Edit Text
            if let Some(entry) = ctx_entry() {
                if !entry.is_dir {
                    button {
                        class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                        onclick: move |_| {
                            ctx_show.set(false);
                            on_edit.call(entry.clone());
                        },
                        FileText { size: 14 }
                        span { "Edit Text" }
                    }
                }
            }

            div { class: "h-px w-full bg-[var(--border-subtle)] my-1" }

            // Rename
            if ctx_entry().is_some() {
                button {
                    class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                    onclick: move |_| {
                        ctx_show.set(false);
                        if let Some(e) = ctx_entry() {
                            rename_value.set(e.name.clone());
                            renaming.set(true);
                        }
                    },
                    Pencil { size: 14 }
                    span { "Rename" }
                }
            }

            // New Folder
            {
                let cur_path = path_input();
                rsx! {
                    button {
                        class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                        onclick: move |_| {
                            ctx_show.set(false);
                            on_dispatch
                                .call(FileAction::CreateDir {
                                    path: format!("{}New Folder", cur_path),
                                });
                        },
                        FolderPlus { size: 14 }
                        span { "New Folder" }
                    }
                }
            }

            div { class: "h-px w-full bg-[var(--border-subtle)] my-1" }

            // Delete
            if let Some(entry) = ctx_entry() {
                {
                    let path = entry.path.clone();
                    rsx! {
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-red-500 hover:bg-red-500/10 hover:text-red-400 text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            onclick: move |_| {
                                ctx_show.set(false);
                                on_dispatch
                                    .call(FileAction::Delete {
                                        path: path.clone(),
                                    });
                            },
                            Trash2 { size: 14 }
                            span { "Delete" }
                        }
                    }
                }
            }

            div { class: "h-px w-full bg-[var(--border-subtle)] my-1" }

            // Refresh
            {
                let cur_path = path_input();
                rsx! {
                    button {
                        class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                        onclick: move |_| {
                            ctx_show.set(false);
                            on_dispatch
                                .call(FileAction::ListDir {
                                    path: cur_path.clone(),
                                });
                        },
                        RefreshCw { size: 14 }
                        span { "Refresh" }
                    }
                }
            }
        }
    }
}

#[allow(non_snake_case)]
#[component]
pub fn RenameDialog(
    renaming: Signal<bool>,
    rename_value: Signal<String>,
    ctx_entry: Signal<Option<FileEntry>>,
    on_dispatch: EventHandler<FileAction>,
) -> Element {
    if !renaming() {
        return rsx! {};
    }

    rsx! {
        div {
            style: "position:absolute;inset:0;background:rgba(0,0,0,0.5);display:flex;align-items:center;justify-content:center;z-index:10000;",
            onclick: move |_| {
                renaming.set(false);
            },
            div {
                style: "background:#2d2d2d;border:1px solid #444;border-radius:8px;padding:20px;min-width:320px;box-shadow:0 12px 40px rgba(0,0,0,0.6);",
                onclick: move |e: Event<MouseData>| {
                    e.stop_propagation();
                },
                div { style: "font-size:14px;font-weight:600;margin-bottom:12px;color:#e2e8f0;",
                    "Rename"
                }
                input {
                    class: "premium-input",
                    style: "width:100%;padding:8px 12px;font-size:13px;border-radius:6px;box-sizing:border-box;",
                    value: "{rename_value}",
                    oninput: move |e| rename_value.set(e.value()),
                    onkeydown: move |e: Event<KeyboardData>| {
                        if e.key() == Key::Enter {
                            if let Some(entry) = ctx_entry() {
                                let is_slash = entry.path.contains('/');
                                let sep = if is_slash { '/' } else { '\\' };
                                let parent = entry
                                    .path
                                    .rsplit_once(sep)
                                    .map(|(p, _)| p.to_string())
                                    .unwrap_or_default();
                                let new_path = if is_slash {
                                    format!("{}/{}", parent, rename_value())
                                } else {
                                    format!("{}\\{}", parent, rename_value())
                                };
                                on_dispatch
                                    .call(FileAction::Rename {
                                        from: entry.path.clone(),
                                        to: new_path,
                                    });
                            }
                            renaming.set(false);
                        } else if e.key() == Key::Escape {
                            renaming.set(false);
                        }
                    },
                }
                div { style: "display:flex;gap:8px;justify-content:flex-end;margin-top:12px;",
                    button {
                        style: "padding:6px 16px;background:transparent;border:1px solid #555;border-radius:6px;color:#ccc;cursor:pointer;font-size:13px;font-family:inherit;",
                        onclick: move |_| {
                            renaming.set(false);
                        },
                        "Cancel"
                    }
                    button {
                        style: "padding:6px 16px;background:#0078d4;border:none;border-radius:6px;color:#fff;cursor:pointer;font-size:13px;font-family:inherit;",
                        onclick: move |_| {
                            if let Some(entry) = ctx_entry() {
                                let is_slash = entry.path.contains('/');
                                let sep = if is_slash { '/' } else { '\\' };
                                let parent = entry
                                    .path
                                    .rsplit_once(sep)
                                    .map(|(p, _)| p.to_string())
                                    .unwrap_or_default();
                                let new_path = if is_slash {
                                    format!("{}/{}", parent, rename_value())
                                } else {
                                    format!("{}\\{}", parent, rename_value())
                                };
                                on_dispatch
                                    .call(FileAction::Rename {
                                        from: entry.path.clone(),
                                        to: new_path,
                                    });
                            }
                            renaming.set(false);
                        },
                        "Rename"
                    }
                }
            }
        }
    }
}
