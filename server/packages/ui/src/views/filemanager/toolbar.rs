use dioxus::prelude::*;
use lucide_dioxus::{FolderOpen, Upload, RefreshCw, ChevronLeft, ChevronRight, CornerLeftUp};

#[allow(non_snake_case)]
#[component]
pub fn Toolbar(
    display_name: String,
    path_input: Signal<String>,
    can_go_back: bool,
    can_go_forward: bool,
    on_back: EventHandler<()>,
    on_forward: EventHandler<()>,
    on_navigate: EventHandler<String>,
    on_upload: EventHandler<(String, Vec<u8>)>,
) -> Element {
    // Breadcrumb segments
    let breadcrumbs: Vec<(String, String)> = {
        let p = path_input();
        let is_slash = p.contains('/');
        let sep = if is_slash { '/' } else { '\\' };
        let mut segs = Vec::new();
        let parts: Vec<&str> = p.split(sep).filter(|s| !s.is_empty()).collect();
        let mut acc = String::new();
        
        if is_slash {
            segs.push(("/".to_string(), "/".to_string()));
            for part in &parts {
                if acc.is_empty() {
                    acc = format!("/{}", part);
                } else {
                    acc = format!("{}/{}", acc, part);
                }
                segs.push((part.to_string(), acc.clone()));
            }
        } else {
            for part in &parts {
                if acc.is_empty() && part.ends_with(':') {
                    acc = format!("{}\\", part);
                } else {
                    acc = format!("{}{}\\", acc, part);
                }
                segs.push((part.to_string(), acc.clone()));
            }
        }
        segs
    };

    rsx! {
        div {
            class: "flex items-center justify-between px-3 py-2 bg-[var(--surface-glass)] border-b border-[var(--border-subtle)]",
            
            // Left Side: Icon, Display Name, Current Path Breadcrumbs
            div {
                class: "flex items-center gap-2 overflow-x-auto whitespace-nowrap",
                FolderOpen { size: 13, style: "color: var(--accent);" }
                span { class: "text-xs font-medium text-[var(--text-primary)] mr-2", "{display_name}" }
                
                div {
                    class: "flex items-center gap-1 bg-[#1a1a1a] rounded px-2 py-0.5 border border-[var(--border-subtle)]",
                    for (label, full_path) in breadcrumbs.iter().cloned() {
                        button {
                            class: "text-[10px] font-mono text-[var(--text-secondary)] hover:text-[var(--accent)] bg-transparent border-none cursor-pointer outline-none transition-colors",
                            onclick: move |_| { on_navigate.call(full_path.clone()); },
                            "{label}"
                        }
                        span { class: "text-[10px] text-[var(--text-secondary)] opacity-50", "›" }
                    }
                }
            }

            // Right Side: Navigation & Actions
            div {
                class: "flex items-center gap-1",
                
                button {
                    class: "flex items-center justify-center w-7 h-7 rounded transition-colors bg-transparent border-none outline-none cursor-pointer text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]",
                    style: if !can_go_back { "opacity: 0.3; cursor: not-allowed;" } else { "" },
                    disabled: !can_go_back,
                    title: "Back",
                    onclick: move |_| { on_back.call(()); },
                    ChevronLeft { size: 13 }
                }
                button {
                    class: "flex items-center justify-center w-7 h-7 rounded transition-colors bg-transparent border-none outline-none cursor-pointer text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]",
                    style: if !can_go_forward { "opacity: 0.3; cursor: not-allowed;" } else { "" },
                    disabled: !can_go_forward,
                    title: "Forward",
                    onclick: move |_| { on_forward.call(()); },
                    ChevronRight { size: 13 }
                }
                button {
                    class: "flex items-center justify-center w-7 h-7 rounded transition-colors bg-transparent border-none outline-none cursor-pointer text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]",
                    title: "Up one level",
                    onclick: move |_| {
                        let current = path_input();
                        let is_slash = current.contains('/');
                        let sep = if is_slash { "/" } else { "\\" };
                        let trimmed = current.trim_end_matches(sep);
                        
                        if let Some((parent, _)) = trimmed.rsplit_once(sep) {
                            let mut p = parent.to_string();
                            if is_slash && p.is_empty() {
                                p = "/".to_string();
                            } else if !is_slash && p.ends_with(':') {
                                p = format!("{}{}", p, sep);
                            }
                            on_navigate.call(p);
                        } else if !is_slash && trimmed.ends_with(':') {
                            // Already root
                        } else if is_slash && trimmed != "/" {
                            on_navigate.call("/".to_string());
                        }
                    },
                    CornerLeftUp { size: 13 }
                }
                button {
                    class: "flex items-center justify-center w-7 h-7 rounded transition-colors bg-transparent border-none outline-none cursor-pointer text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]",
                    title: "Refresh",
                    onclick: move |_| { on_navigate.call(path_input()); },
                    RefreshCw { size: 13 }
                }

                div { class: "w-px h-4 bg-[var(--border-subtle)] mx-1" }

                input {
                    id: "upload-input",
                    type: "file",
                    style: "display:none",
                    multiple: true,
                    onchange: move |evt| {
                        spawn(async move {
                            for file in evt.files() {
                                if let Ok(bytes) = file.read_bytes().await {
                                    on_upload.call((file.name(), bytes.to_vec()));
                                }
                            }
                        });
                    }
                }
                label {
                    "for": "upload-input",
                    class: "flex items-center justify-center w-7 h-7 rounded transition-colors cursor-pointer text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]",
                    title: "Upload File",
                    Upload { size: 13 }
                }
            }
        }
    }
}
