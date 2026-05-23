use dioxus::prelude::*;
use shared::models::client::ClientInfo;

#[component]
pub fn Sidebar(
    client_info: Option<ClientInfo>,
    on_navigate: EventHandler<String>,
) -> Element {
    let mut desktop_path = "C:\\Users".to_string();
    let mut docs_path = "C:\\Users\\Public\\Documents".to_string();
    let mut downloads_path = "C:\\Users\\Public\\Downloads".to_string();
    let mut is_windows = true;
    let mut disks = vec![];

    if let Some(info) = &client_info {
        is_windows = info.os_version.to_lowercase().contains("windows");
        let username = &info.username;
        if is_windows {
            desktop_path = format!("C:\\Users\\{}\\Desktop", username);
            docs_path = format!("C:\\Users\\{}\\Documents", username);
            downloads_path = format!("C:\\Users\\{}\\Downloads", username);
        } else {
            // Unix
            desktop_path = if username == "root" {
                "/root/Desktop".to_string()
            } else {
                format!("/home/{}/Desktop", username)
            };
            docs_path = if username == "root" {
                "/root/Documents".to_string()
            } else {
                format!("/home/{}/Documents", username)
            };
            downloads_path = if username == "root" {
                "/root/Downloads".to_string()
            } else {
                format!("/home/{}/Downloads", username)
            };
        }
        disks = info.disks.clone();
    }

    rsx! {
        div { style: "width:220px;background:#252525;border-right:1px solid #333;padding:12px 0;overflow-y:auto;flex-shrink:0;display:flex;flex-direction:column;gap:16px;",
            style {
                r#"
                .sidebar-btn {{
                    display: flex;
                    align-items: center;
                    gap: 10px;
                    width: 100%;
                    padding: 8px 16px;
                    border: none;
                    background: transparent;
                    color: #ccc;
                    cursor: pointer;
                    font-size: 13px;
                    text-align: left;
                    border-radius: 0;
                    transition: all 0.15s ease;
                    outline: none;
                }}
                .sidebar-btn:hover {{
                    background: #2f2f2f;
                    color: #fff;
                }}
                "#
            }
            div {
                div { style: "padding:0 16px 6px;font-size:11px;color:#888;text-transform:uppercase;letter-spacing:0.5px;font-weight:600;",
                    "Quick Access"
                }
                div { style: "display:flex;flex-direction:column;",
                    for (label, path) in [
                        ("Desktop", desktop_path),
                        ("Documents", docs_path),
                        ("Downloads", downloads_path),
                    ]
                    {
                        button {
                            class: "sidebar-btn",
                            onclick: move |_| {
                                on_navigate.call(path.clone());
                            },
                            span { style: "font-size:15px;opacity:0.8;", "📁" }
                            "{label}"
                        }
                    }
                }
            }
            
            div {
                div { style: "padding:0 16px 6px;font-size:11px;color:#888;text-transform:uppercase;letter-spacing:0.5px;font-weight:600;",
                    if is_windows { "Drives" } else { "Mount Points" }
                }
                div { style: "display:flex;flex-direction:column;",
                    if disks.is_empty() {
                        if is_windows {
                            for letter in ["C:", "D:"] {
                                button {
                                    class: "sidebar-btn",
                                    onclick: move |_| {
                                        on_navigate.call(format!("{}\\", letter));
                                    },
                                    span { style: "font-size:15px;opacity:0.8;", "💾" }
                                    "Local Disk ({letter})"
                                }
                            }
                        } else {
                            button {
                                class: "sidebar-btn",
                                onclick: move |_| {
                                    on_navigate.call("/".to_string());
                                },
                                span { style: "font-size:15px;opacity:0.8;", "💾" }
                                "Root (/)"
                            }
                        }
                    } else {
                        for disk in disks {
                            button {
                                class: "sidebar-btn",
                                onclick: {
                                    let p = if is_windows {
                                        if disk.name.ends_with('\\') {
                                            disk.name.clone()
                                        } else {
                                            format!("{}\\", disk.name)
                                        }
                                    } else {
                                        disk.name.clone()
                                    };
                                    move |_| {
                                        on_navigate.call(p.clone());
                                    }
                                },
                                span { style: "font-size:16px;opacity:0.85;flex-shrink:0;", "💾" }
                                div { style: "display:flex;flex-direction:column;gap:1px;overflow:hidden;",
                                    span { style: "font-weight:500;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;",
                                        {
                                            if is_windows {
                                                format!("Local Disk ({})", disk.name.trim_end_matches('\\'))
                                            } else {
                                                format!("Mount ({})", disk.name)
                                            }
                                        }
                                    }
                                    if disk.total_space > 0 {
                                        span { style: "font-size:10px;color:#777;",
                                            "{super::helpers::fmt_size(disk.available_space)} free of {super::helpers::fmt_size(disk.total_space)}"
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
