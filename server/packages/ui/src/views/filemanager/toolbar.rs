use dioxus::prelude::*;

#[allow(non_snake_case)]
#[component]
pub fn Toolbar(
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
        div { style: "display:flex;align-items:center;gap:6px;padding:6px 12px;background:#2d2d2d;border-bottom:1px solid #383838;",
            // Back
            button { 
                style: {
                    let opacity = if can_go_back { "1.0" } else { "0.3" };
                    let cursor = if can_go_back { "pointer" } else { "not-allowed" };
                    format!("width:32px;height:32px;border:none;background:transparent;color:#999;border-radius:4px;font-size:16px;display:flex;align-items:center;justify-content:center;opacity:{};cursor:{};", opacity, cursor)
                },
                disabled: !can_go_back,
                title: "Back",
                onclick: move |_| {
                    on_back.call(());
                },
                "←"
            }
            // Forward
            button { 
                style: {
                    let opacity = if can_go_forward { "1.0" } else { "0.3" };
                    let cursor = if can_go_forward { "pointer" } else { "not-allowed" };
                    format!("width:32px;height:32px;border:none;background:transparent;color:#999;border-radius:4px;font-size:16px;display:flex;align-items:center;justify-content:center;opacity:{};cursor:{};", opacity, cursor)
                },
                disabled: !can_go_forward,
                title: "Forward",
                onclick: move |_| {
                    on_forward.call(());
                },
                "→"
            }
            // Up
            button { style: "width:32px;height:32px;border:none;background:transparent;color:#999;border-radius:4px;cursor:pointer;font-size:14px;display:flex;align-items:center;justify-content:center;",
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
                "↑"
            }
            // Refresh
            button { style: "width:32px;height:32px;border:none;background:transparent;color:#999;border-radius:4px;cursor:pointer;font-size:14px;display:flex;align-items:center;justify-content:center;",
                title: "Refresh",
                onclick: move |_| { on_navigate.call(path_input()); },
                "⟳"
            }

            // Address Bar (breadcrumbs)
            div { style: "flex:1;display:flex;align-items:center;background:#1a1a1a;border:1px solid #404040;border-radius:4px;padding:0 4px;height:32px;overflow-x:auto;",
                for (label, full_path) in breadcrumbs.iter().cloned() {
                    button { style: "background:none;border:none;color:#d97706;cursor:pointer;padding:2px 6px;font-size:13px;white-space:nowrap;border-radius:3px;",
                        onclick: move |_| { on_navigate.call(full_path.clone()); },
                        "{label}"
                    }
                    span { style: "color:#555;font-size:11px;margin:0 1px;", "›" }
                }
            }

            // Upload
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
                style: "height:32px;border:none;background:transparent;color:#999;border-radius:4px;cursor:pointer;font-size:14px;display:flex;align-items:center;justify-content:center;padding:0 8px;",
                title: "Upload File",
                "⬆ Upload"
            }
        }
    }
}
