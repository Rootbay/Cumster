use dioxus::prelude::*;
use shared::models::client::ClientInfo;
use lucide_dioxus::{Folder, HardDrive};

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
        div { class: "w-[220px] bg-[var(--surface-glass)] border-r border-[var(--border-subtle)] py-3 overflow-y-auto flex-shrink-0 flex flex-col gap-4",
            div {
                div { class: "px-4 pb-1.5 text-[10px] text-[var(--text-secondary)] uppercase tracking-wider font-semibold",
                    "Quick Access"
                }
                div { class: "flex flex-col",
                    for (label, path) in [
                        ("Desktop", desktop_path),
                        ("Documents", docs_path),
                        ("Downloads", downloads_path),
                    ]
                    {
                        button {
                            class: "flex items-center gap-2.5 w-full px-4 py-1.5 border-none bg-transparent text-[var(--text-primary)] cursor-pointer text-[13px] text-left transition-colors outline-none hover:bg-[var(--surface-hover)]",
                            onclick: move |_| {
                                on_navigate.call(path.clone());
                            },
                            Folder { size: 14, class: "opacity-80 text-[var(--accent)]" }
                            "{label}"
                        }
                    }
                }
            }
            
            div {
                div { class: "px-4 pb-1.5 text-[10px] text-[var(--text-secondary)] uppercase tracking-wider font-semibold",
                    if is_windows { "Drives" } else { "Mount Points" }
                }
                div { class: "flex flex-col",
                    if disks.is_empty() {
                        if is_windows {
                            for letter in ["C:", "D:"] {
                                button {
                                    class: "flex items-center gap-2.5 w-full px-4 py-1.5 border-none bg-transparent text-[var(--text-primary)] cursor-pointer text-[13px] text-left transition-colors outline-none hover:bg-[var(--surface-hover)]",
                                    onclick: move |_| {
                                        on_navigate.call(format!("{}\\", letter));
                                    },
                                    HardDrive { size: 14, class: "opacity-80 text-[var(--accent)]" }
                                    "Local Disk ({letter})"
                                }
                            }
                        } else {
                            button {
                                class: "flex items-center gap-2.5 w-full px-4 py-1.5 border-none bg-transparent text-[var(--text-primary)] cursor-pointer text-[13px] text-left transition-colors outline-none hover:bg-[var(--surface-hover)]",
                                onclick: move |_| {
                                    on_navigate.call("/".to_string());
                                },
                                HardDrive { size: 14, class: "opacity-80 text-[var(--accent)]" }
                                "Root (/)"
                            }
                        }
                    } else {
                        for disk in disks {
                            button {
                                class: "flex items-center gap-2.5 w-full px-4 py-2 border-none bg-transparent text-[var(--text-primary)] cursor-pointer text-[13px] text-left transition-colors outline-none hover:bg-[var(--surface-hover)]",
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
                                HardDrive { size: 15, class: "opacity-85 flex-shrink-0 text-[var(--accent)]" }
                                div { class: "flex flex-col gap-0.5 overflow-hidden",
                                    span { class: "font-medium overflow-hidden text-ellipsis whitespace-nowrap",
                                        {
                                            if is_windows {
                                                format!("Local Disk ({})", disk.name.trim_end_matches('\\'))
                                            } else {
                                                format!("Mount ({})", disk.name)
                                            }
                                        }
                                    }
                                    if disk.total_space > 0 {
                                        span { class: "text-[10px] text-[var(--text-secondary)] opacity-80",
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
