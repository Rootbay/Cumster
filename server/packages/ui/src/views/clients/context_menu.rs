use crate::auth_state::AuthState;
use crate::views::clients::utils::is_client_online;
use crate::tab_state::TabState;
#[cfg(feature = "desktop")]
use crate::views::clients::desktop::spawn_sub_window;
use dioxus::prelude::*;
use lucide_dioxus::{
    Activity, Camera, Clipboard, Database, FileTerminal, FolderOpen, Globe, Info, Keyboard, LogOut,
    MessageCircle, Mic, Monitor, MonitorPlay, Moon, Notebook, Power, PowerOff,
    RefreshCcw, Settings, Settings2, Shield, Terminal, Trash2, TriangleAlert,
};
use shared::models::client::ClientInfo;
use std::collections::HashSet;

#[component]
pub fn ContextMenu(
    mut show_menu: Signal<bool>,
    menu_x: f64,
    menu_y: f64,
    selected_hwid: Signal<String>,
    selected_client_info: Signal<Option<ClientInfo>>,
    mut selected_clients: Signal<HashSet<String>>,
    mut notes_modal_hwid: Signal<String>,
    mut notes_modal_hostname: Signal<String>,
    mut notes_modal_text: Signal<String>,
    mut notes_modal_loading: Signal<bool>,
    mut show_notes_modal: Signal<bool>,
    mut group_modal_hwid: Signal<String>,
    mut group_modal_hostname: Signal<String>,
    mut group_modal_text: Signal<String>,
    mut show_group_modal: Signal<bool>,
    mut view_modal_hwid: Signal<String>,
    mut view_modal_type: Signal<String>,
    mut view_modal_title: Signal<String>,
    mut show_view_modal: Signal<bool>,
) -> Element {
    let auth = use_context::<AuthState>();
    let tab_state = use_context::<TabState>();
    let is_online_selected = selected_client_info().is_some_and(|info| is_client_online(&info.last_seen));

    // Tool window/modal spawning helper (overridden to use tab state)
    let open_tool = move |tool_type: &'static str, title: &str, width: f64, height: f64, sysinfo: Option<ClientInfo>| {
        let hwid = selected_hwid();
        let hostname = selected_client_info().map_or("".to_string(), |info| info.hostname.clone());
        let username = selected_client_info().map_or("".to_string(), |info| info.username.clone());
        
        // We handle sysinfo or other local tools with fallback to sub-windows if needed, but tabs is preferred
        if tool_type == "sysinfo" {
            #[cfg(feature = "desktop")]
            {
                let title_formatted = format!("Cumster - {}", title);
                spawn_sub_window(
                    hwid,
                    auth.token.read().clone(),
                    tool_type,
                    &title_formatted,
                    width,
                    height,
                    sysinfo,
                    Some(username),
                    Some(hostname),
                );
            }
        } else {
            tab_state.open_client_tool(&hwid, &username, &hostname, tool_type);
        }
    };

    // Remote client execute command helper
    let execute_cmd = move |command: &'static str| {
        let hwid = selected_hwid();
        let api_url = AuthState::api_url();
        if let Some(client) = auth.api_client() {
            spawn(async move {
                let req = shared::models::shell::ShellRequest {
                    shell: shared::models::shell::ShellType::Cmd,
                    command: command.to_string(),
                };
                let _ = client
                    .post(format!("{}/api/clients/{}/execute", api_url, hwid))
                    .json(&req)
                    .send()
                    .await;
            });
        }
    };

    rsx! {
        div {
            class: "fixed w-56 bg-[var(--surface-glass)] backdrop-blur-md border border-[var(--border-subtle)] rounded shadow-2xl py-1.5 z-[200] font-['Inter'] flex flex-col shadow-black/50 text-[var(--text-primary)]",
            style: "left: {menu_x}px; top: {menu_y}px;",
            if selected_clients().len() > 1 {
                // Bulk Actions Menu
                div { class: "px-3 py-1 text-[10px] font-semibold text-[var(--text-secondary)] uppercase tracking-wider mb-0.5", "Bulk Actions" }
                button {
                    class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-amber-500 hover:bg-amber-500/10 hover:text-amber-400 text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                    onclick: move |_| {
                        show_menu.set(false);
                        // Temporary disconnect: send a kill command via the shell endpoint
                        let hwids: Vec<String> = selected_clients().iter().cloned().collect();
                        let api_url = AuthState::api_url();
                        if let Some(client) = auth.api_client() {
                            spawn(async move {
                                for hwid in hwids {
                                    let req = shared::models::shell::ShellRequest {
                                        shell: shared::models::shell::ShellType::Cmd,
                                        command: "taskkill /f /pid %SELF_PID% 2>nul & exit".to_string(),
                                    };
                                    let _ = client
                                        .post(format!("{}/api/clients/{}/execute", api_url, hwid))
                                        .json(&req)
                                        .send()
                                        .await;
                                }
                            });
                        }
                        selected_clients.set(HashSet::new());
                    },
                    PowerOff { size: 14 }
                    "Disconnect Selected"
                }
                button {
                    class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-red-500 hover:bg-red-500/10 hover:text-red-400 text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                    onclick: move |_| {
                        show_menu.set(false);
                        let hwids: Vec<String> = selected_clients().iter().cloned().collect();
                        let api_url = AuthState::api_url();
                        if let Some(client) = auth.api_client() {
                            spawn(async move {
                                for hwid in hwids {
                                    let _ = client
                                        .delete(format!("{}/api/clients/{}", api_url, hwid))
                                        .send()
                                        .await;
                                }
                            });
                        }
                        selected_clients.set(HashSet::new());
                    },
                    Trash2 { size: 14 }
                    "Remove Selected"
                }
            } else {
                // Single Client Menu
                button {
                    class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                    onclick: move |_| {
                        show_menu.set(false);
                        open_tool("sysinfo", "System Info", 950.0, 600.0, selected_client_info());
                    },
                    Info { size: 14 }
                    "System Info"
                }
                button {
                    class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                    onclick: move |_| {
                        show_menu.set(false);

                        #[cfg(feature = "desktop")]
                        {
                            let hwid = selected_hwid();
                            let hostname = selected_client_info().map(|info| info.hostname.clone());
                            let username = selected_client_info().map(|info| info.username.clone());
                            spawn_sub_window(
                                hwid,
                                auth.token.read().clone(),
                                "notes",
                                "Cumster - Notes",
                                620.0,
                                500.0,
                                None,
                                username,
                                hostname,
                            );
                        }

                        #[cfg(not(feature = "desktop"))]
                        {
                            let hwid = selected_hwid();
                            let hostname = selected_client_info()
                                .map_or("".to_string(), |info| info.hostname.clone());
                            notes_modal_hwid.set(hwid.clone());
                            notes_modal_hostname.set(hostname);
                            notes_modal_text.set(String::new());
                            notes_modal_loading.set(true);
                            show_notes_modal.set(true);
                            let api_url = AuthState::api_url();
                            if let Some(client) = auth.api_client() {
                                spawn(async move {
                                    if let Ok(resp) = client
                                        .get(format!("{}/api/clients/{}/notes", api_url, hwid))
                                        .send()
                                        .await
                                    {
                                        #[derive(serde::Deserialize)]
                                        struct NoteResponse {
                                            note: String,
                                        }
                                        if let Ok(res) = resp.json::<NoteResponse>().await {
                                            notes_modal_text.set(res.note);
                                        }
                                    }
                                    notes_modal_loading.set(false);
                                });
                            } else {
                                notes_modal_loading.set(false);
                            }
                        }
                    },
                    Notebook { size: 14 }
                    "Notes"
                }
                button {
                    class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                    onclick: move |_| {
                        show_menu.set(false);
                        let hwid = selected_hwid();
                        let hostname = selected_client_info()
                            .map_or("".to_string(), |info| info.hostname.clone());
                        let group = selected_client_info()
                            .and_then(|info| info.group.clone())
                            .unwrap_or_else(|| "Default".to_string());
                        group_modal_hwid.set(hwid);
                        group_modal_hostname.set(hostname);
                        group_modal_text.set(group);
                        show_group_modal.set(true);
                    },
                    Settings2 { size: 14 }
                    "Change Group"
                }

                button {
                    class: format!("w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-left transition-colors border-none bg-transparent outline-none {}", if is_online_selected { "text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] cursor-pointer" } else { "text-[var(--text-secondary)] opacity-50 cursor-not-allowed" }),
                    disabled: !is_online_selected,
                    onclick: move |_| {
                        show_menu.set(false);

                        let is_windows = selected_client_info()
                            .map(|info| info.os_version.to_lowercase().contains("windows"))
                            .unwrap_or(true);
                        let shell_title = if is_windows { "PowerShell" } else { "Bash" };

                        open_tool("shell", shell_title, 950.0, 500.0, None);
                    },
                    Terminal { size: 14 }
                    "Remote Shell"
                }

                div { class: "h-px w-full bg-[var(--border-subtle)] my-1" }

                div {
                    class: format!("group relative w-full flex items-center justify-between px-3 py-1.5 text-xs text-left transition-colors border-none bg-transparent outline-none {}", if is_online_selected { "text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] cursor-pointer" } else { "text-[var(--text-secondary)] opacity-50 cursor-not-allowed" }),
                    div { class: "flex items-center gap-2.5", MonitorPlay { size: 14 } "Control" }
                    span { class: "text-[10px] opacity-50", "▶" }
                    div { class: "hidden group-hover:block absolute left-full top-0 ml-1 w-48 bg-[var(--surface-glass)] backdrop-blur-md border border-[var(--border-subtle)] rounded shadow-2xl py-1.5 z-[201]",
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("webcam", "Webcam Control", 850.0, 530.0, None);
                            },
                            Camera { size: 14 }
                            "Webcam Control"
                        }
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("remotedesktop", "Remote Desktop", 1050.0, 630.0, None);
                            },
                            Monitor { size: 14 }
                            "Remote Desktop"
                        }
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("audio", "Audio Stream Monitor", 800.0, 600.0, None);
                            },
                            Mic { size: 14 }
                            "Audio Stream"
                        }
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("avnc", "aVNC App Stream", 900.0, 600.0, None);
                            },
                            MonitorPlay { size: 14 }
                            "aVNC"
                        }
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("keylogger", "Live Keylogger", 850.0, 600.0, None);
                            },
                            Keyboard { size: 14 }
                            "Keylogger"
                        }
                    }
                }

                div {
                    class: format!("group relative w-full flex items-center justify-between px-3 py-1.5 text-xs text-left transition-colors border-none bg-transparent outline-none {}", if is_online_selected { "text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] cursor-pointer" } else { "text-[var(--text-secondary)] opacity-50 cursor-not-allowed" }),
                    div { class: "flex items-center gap-2.5", Settings2 { size: 14 } "Management" }
                    span { class: "text-[10px] opacity-50", "▶" }
                    div { class: "hidden group-hover:block absolute left-full top-0 ml-1 w-48 bg-[var(--surface-glass)] backdrop-blur-md border border-[var(--border-subtle)] rounded shadow-2xl py-1.5 z-[201]",
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("filemanager", "File Manager", 1050.0, 650.0, None);
                            },
                            FolderOpen { size: 14 }
                            "File Manager"
                        }
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("taskmanager", "Task Manager", 1100.0, 600.0, None);
                            },
                            Activity { size: 14 }
                            "Task Manager"
                        }
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("registry", "Registry Manager", 900.0, 650.0, None);
                            },
                            Database { size: 14 }
                            "Registry Manager"
                        }
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("clipboard", "Clipboard Manager", 900.0, 650.0, None);
                            },
                            Clipboard { size: 14 }
                            "Clipboard Manager"
                        }
                    }
                }

                div { class: "h-px w-full bg-[var(--border-subtle)] my-1" }

                button {
                    class: format!("w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-left transition-colors border-none bg-transparent outline-none {}", if is_online_selected { "text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] cursor-pointer" } else { "text-[var(--text-secondary)] opacity-50 cursor-not-allowed" }),
                    disabled: !is_online_selected,
                    onclick: move |_| {
                        show_menu.set(false);
                        open_tool("recovery", "Credential Recovery", 900.0, 600.0, None);
                    },
                    Shield { size: 14 }
                    "Recovery"
                }
                button {
                    class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                    onclick: move |_| {
                        show_menu.set(false);
                        open_tool("options", "Client Options", 850.0, 620.0, None);
                    },
                    Settings { size: 14 }
                    "Options"
                }

                div {
                    class: format!("group relative w-full flex items-center justify-between px-3 py-1.5 text-xs text-left transition-colors border-none bg-transparent outline-none {}", if is_online_selected { "text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] cursor-pointer" } else { "text-[var(--text-secondary)] opacity-50 cursor-not-allowed" }),
                    div { class: "flex items-center gap-2.5", TriangleAlert { size: 14 } "Miscellaneous" }
                    span { class: "text-[10px] opacity-50", "▶" }
                    div { class: "hidden group-hover:block absolute left-full top-0 ml-1 w-48 bg-[var(--surface-glass)] backdrop-blur-md border border-[var(--border-subtle)] rounded shadow-2xl py-1.5 z-[201]",
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("openurl", "Open URL Remote", 550.0, 420.0, None);
                            },
                            Globe { size: 14 }
                            "Open URL"
                        }
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("chat", "Client Chat", 600.0, 500.0, None);
                            },
                            MessageCircle { size: 14 }
                            "Client Chat"
                        }
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("windowwatcher", "Window Watcher (Active Window Alerts)", 850.0, 600.0, None);
                            },
                            TriangleAlert { size: 14 }
                            "Window Watcher"
                        }
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("envmanager", "Environment Variables", 850.0, 550.0, None);
                            },
                            FileTerminal { size: 14 }
                            "Environment Variables"
                        }
                    }
                }

                div { class: "h-px w-full bg-[var(--border-subtle)] my-1" }

                div { class: "group relative w-full flex items-center justify-between px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                    div { class: "flex items-center gap-2.5", Settings { size: 14 } "System Controls" }
                    span { class: "text-[10px] opacity-50", "▶" }
                    div { class: "hidden group-hover:block absolute left-full top-0 ml-1 w-48 bg-[var(--surface-glass)] backdrop-blur-md border border-[var(--border-subtle)] rounded shadow-2xl py-1.5 z-[201]",
                        button {
                            class: format!("w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-emerald-400 hover:bg-emerald-500/10 text-left transition-colors border-none bg-transparent outline-none {}", if is_online_selected { "cursor-pointer" } else { "opacity-50 cursor-not-allowed" }),
                            disabled: !is_online_selected,
                            onclick: move |_| {
                                show_menu.set(false);
                                execute_cmd("echo reconnect");
                            },
                            RefreshCcw { size: 14 }
                            "Reconnect"
                        }
                        button {
                            class: format!("w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-amber-500 hover:bg-amber-500/10 text-left transition-colors border-none bg-transparent outline-none {}", if is_online_selected { "cursor-pointer" } else { "opacity-50 cursor-not-allowed" }),
                            disabled: !is_online_selected,
                            onclick: move |_| {
                                show_menu.set(false);
                                execute_cmd("taskkill /f /pid %SELF_PID% 2>nul & exit");
                            },
                            PowerOff { size: 14 }
                            "Disconnect"
                        }
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-red-500 hover:bg-red-500/10 hover:text-red-400 text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            onclick: move |_| {
                                show_menu.set(false);
                                let hwid = selected_hwid();
                                let api_url = AuthState::api_url();
                                if let Some(client) = auth.api_client() {
                                    spawn(async move {
                                        let _ = client
                                            .delete(format!("{}/api/clients/{}", api_url, hwid))
                                            .send()
                                            .await;
                                    });
                                }
                            },
                            Trash2 { size: 14 }
                            "Remove Client"
                        }
                    }
                }

                div {
                    class: format!("group relative w-full flex items-center justify-between px-3 py-1.5 text-xs text-left transition-colors border-none bg-transparent outline-none {}", if is_online_selected { "text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] cursor-pointer" } else { "text-[var(--text-secondary)] opacity-50 cursor-not-allowed" }),
                    div { class: "flex items-center gap-2.5", Power { size: 14 } "Power" }
                    span { class: "text-[10px] opacity-50", "▶" }
                    div { class: "hidden group-hover:block absolute left-full top-0 ml-1 w-48 bg-[var(--surface-glass)] backdrop-blur-md border border-[var(--border-subtle)] rounded shadow-2xl py-1.5 z-[201]",
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            disabled: !is_online_selected,
                            onclick: move |_| {
                                show_menu.set(false);
                                execute_cmd("shutdown /l /f");
                            },
                            LogOut { size: 14 }
                            "Logoff"
                        }
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            disabled: !is_online_selected,
                            onclick: move |_| {
                                show_menu.set(false);
                                execute_cmd("rundll32.exe powrprof.dll,SetSuspendState 0,1,0");
                            },
                            Moon { size: 14 }
                            "Sleep"
                        }
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            disabled: !is_online_selected,
                            onclick: move |_| {
                                show_menu.set(false);
                                execute_cmd("shutdown /s /t 0 /f");
                            },
                            PowerOff { size: 14 }
                            "Shut down"
                        }
                        button {
                            class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                            disabled: !is_online_selected,
                            onclick: move |_| {
                                show_menu.set(false);
                                execute_cmd("shutdown /r /t 0 /f");
                            },
                            RefreshCcw { size: 14 }
                            "Restart"
                        }
                    }
                }
            }
        }
    }
}
