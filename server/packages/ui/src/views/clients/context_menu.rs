use crate::auth_state::AuthState;
use crate::views::clients::utils::is_client_online;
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
    let is_online_selected = selected_client_info().is_some_and(|info| is_client_online(&info.last_seen));

    // Tool window/modal spawning helper
    let open_tool = move |tool_type: &'static str, title: &str, width: f64, height: f64, sysinfo: Option<ClientInfo>| {
        let title_formatted = format!("Cumster - {}", title);
        #[cfg(feature = "desktop")]
        spawn_sub_window(
            selected_hwid(),
            auth.token.read().clone(),
            tool_type,
            &title_formatted,
            width,
            height,
            sysinfo,
        );
        #[cfg(not(feature = "desktop"))]
        {
            let _ = sysinfo; // Keep compiler happy for non-desktop
            let _ = width;
            let _ = height;
            view_modal_hwid.set(selected_hwid());
            view_modal_type.set(tool_type.to_string());
            view_modal_title.set(title_formatted);
            show_view_modal.set(true);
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
            class: "context-menu glass",
            style: "position: fixed; left: {menu_x}px; top: {menu_y}px;",
            if selected_clients().len() > 1 {
                // Bulk Actions Menu
                div { class: "context-menu-section-label", "Bulk Actions" }
                button {
                    class: "context-menu-item",
                    style: "color: #fbbf24;",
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
                    span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                        PowerOff {}
                    }
                    "Disconnect Selected"
                }
                button {
                    class: "context-menu-item danger",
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
                    span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                        Trash2 {}
                    }
                    "Remove Selected"
                }
            } else {
                // Single Client Menu
                button {
                    class: "context-menu-item",
                    onclick: move |_| {
                        show_menu.set(false);
                        open_tool("sysinfo", "System Info", 950.0, 600.0, selected_client_info());
                    },
                    span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                        Info {}
                    }
                    "System Info"
                }
                button {
                    class: "context-menu-item",
                    onclick: move |_| {
                        show_menu.set(false);

                        #[cfg(feature = "desktop")]
                        {
                            spawn_sub_window(
                                selected_hwid(),
                                auth.token.read().clone(),
                                "notes",
                                "Cumster - Notes",
                                620.0,
                                500.0,
                                None,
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
                    span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                        Notebook {}
                    }
                    "Notes"
                }
                button {
                    class: "context-menu-item",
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
                    span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                        Settings2 {}
                    }
                    "Change Group"
                }

                button {
                    class: "context-menu-item",
                    disabled: !is_online_selected,
                    onclick: move |_| {
                        show_menu.set(false);

                        let is_windows = selected_client_info()
                            .map(|info| info.os_version.to_lowercase().contains("windows"))
                            .unwrap_or(true);
                        let shell_title = if is_windows { "PowerShell" } else { "Bash" };

                        open_tool("shell", shell_title, 950.0, 500.0, None);
                    },
                    span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                        Terminal {}
                    }
                    "Remote Shell"
                }

                div { class: "context-menu-divider" }

                div {
                    class: "context-menu-parent",
                    style: if !is_online_selected { "opacity: 0.5; pointer-events: none;" } else { "" },
                    span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                        MonitorPlay {}
                    }
                    "Control"
                    span { class: "context-menu-chevron", "▶" }
                    div { class: "context-submenu context-menu glass",
                        button {
                            class: "context-menu-item",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("webcam", "Webcam Control", 850.0, 530.0, None);
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                Camera {}
                            }
                            "Webcam Control"
                        }
                        button {
                            class: "context-menu-item",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("remotedesktop", "Remote Desktop", 1050.0, 630.0, None);
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                Monitor {}
                            }
                            "Remote Desktop"
                        }
                        button {
                            class: "context-menu-item",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("audio", "Audio Stream Monitor", 800.0, 600.0, None);
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                Mic {}
                            }
                            "Audio Stream"
                        }
                        button {
                            class: "context-menu-item",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("avnc", "aVNC App Stream", 900.0, 600.0, None);
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                MonitorPlay {}
                            }
                            "aVNC"
                        }
                        button {
                            class: "context-menu-item",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("keylogger", "Live Keylogger", 850.0, 600.0, None);
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                Keyboard {}
                            }
                            "Keylogger"
                        }
                    }
                }

                div {
                    class: "context-menu-parent",
                    style: if !is_online_selected { "opacity: 0.5; pointer-events: none;" } else { "" },
                    span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                        Settings2 {}
                    }
                    "Management"
                    span { class: "context-menu-chevron", "▶" }
                    div { class: "context-submenu context-menu glass",
                        button {
                            class: "context-menu-item",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("filemanager", "File Manager", 1050.0, 650.0, None);
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                FolderOpen {}
                            }
                            "File Manager"
                        }
                        button {
                            class: "context-menu-item",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("taskmanager", "Task Manager", 1100.0, 600.0, None);
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                Activity {}
                            }
                            "Task Manager"
                        }
                        button {
                            class: "context-menu-item",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("registry", "Registry Manager", 900.0, 650.0, None);
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                Database {}
                            }
                            "Registry Manager"
                        }
                        button {
                            class: "context-menu-item",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("clipboard", "Clipboard Manager", 900.0, 650.0, None);
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                Clipboard {}
                            }
                            "Clipboard Manager"
                        }
                    }
                }

                div { class: "context-menu-divider" }

                button {
                    class: "context-menu-item",
                    disabled: !is_online_selected,
                    onclick: move |_| {
                        show_menu.set(false);
                        open_tool("recovery", "Credential Recovery", 900.0, 600.0, None);
                    },
                    span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                        Shield {}
                    }
                    "Recovery"
                }
                button {
                    class: "context-menu-item",
                    onclick: move |_| {
                        show_menu.set(false);
                        open_tool("options", "Client Options", 850.0, 620.0, None);
                    },
                    span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                        Settings {}
                    }
                    "Options"
                }

                div {
                    class: "context-menu-parent",
                    style: if !is_online_selected { "opacity: 0.5; pointer-events: none;" } else { "" },
                    span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                        TriangleAlert {}
                    }
                    "Miscellaneous"
                    span { class: "context-menu-chevron", "▶" }
                    div { class: "context-submenu context-menu glass",
                        button {
                            class: "context-menu-item",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("openurl", "Open URL Remote", 550.0, 420.0, None);
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                Globe {}
                            }
                            "Open URL"
                        }
                        button {
                            class: "context-menu-item",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("chat", "Client Chat", 600.0, 500.0, None);
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                MessageCircle {}
                            }
                            "Client Chat"
                        }
                        button {
                            class: "context-menu-item",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("windowwatcher", "Window Watcher (Active Window Alerts)", 850.0, 600.0, None);
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                TriangleAlert {}
                            }
                            "Window Watcher"
                        }
                        button {
                            class: "context-menu-item",
                            onclick: move |_| {
                                show_menu.set(false);
                                open_tool("envmanager", "Environment Variables", 850.0, 550.0, None);
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                FileTerminal {}
                            }
                            "Environment Variables"
                        }
                    }
                }

                div { class: "context-menu-divider" }

                div { class: "context-menu-parent",
                    span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                        Settings {}
                    }
                    "System Controls"
                    span { class: "context-menu-chevron", "▶" }
                    div { class: "context-submenu context-menu glass",
                        button {
                            class: "context-menu-item",
                            style: "color: #34d399;",
                            disabled: !is_online_selected,
                            onclick: move |_| {
                                show_menu.set(false);
                                execute_cmd("echo reconnect");
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                RefreshCcw {}
                            }
                            "Reconnect"
                        }
                        button {
                            class: "context-menu-item",
                            style: "color: #fbbf24;",
                            disabled: !is_online_selected,
                            onclick: move |_| {
                                show_menu.set(false);
                                execute_cmd("taskkill /f /pid %SELF_PID% 2>nul & exit");
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                PowerOff {}
                            }
                            "Disconnect"
                        }
                        button {
                            class: "context-menu-item",
                            style: "color: #ef4444;",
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
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                Trash2 {}
                            }
                            "Remove Client"
                        }
                    }
                }

                div {
                    class: "context-menu-parent",
                    style: if !is_online_selected { "opacity: 0.5; pointer-events: none;" } else { "" },
                    span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                        Power {}
                    }
                    "Power"
                    span { class: "context-menu-chevron", "▶" }
                    div { class: "context-submenu context-menu glass",
                        button {
                            class: "context-menu-item",
                            disabled: !is_online_selected,
                            onclick: move |_| {
                                show_menu.set(false);
                                execute_cmd("shutdown /l /f");
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                LogOut {}
                            }
                            "Logoff"
                        }
                        button {
                            class: "context-menu-item",
                            disabled: !is_online_selected,
                            onclick: move |_| {
                                show_menu.set(false);
                                execute_cmd("rundll32.exe powrprof.dll,SetSuspendState 0,1,0");
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                Moon {}
                            }
                            "Sleep"
                        }
                        button {
                            class: "context-menu-item",
                            disabled: !is_online_selected,
                            onclick: move |_| {
                                show_menu.set(false);
                                execute_cmd("shutdown /s /t 0 /f");
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                PowerOff {}
                            }
                            "Shut down"
                        }
                        button {
                            class: "context-menu-item",
                            disabled: !is_online_selected,
                            onclick: move |_| {
                                show_menu.set(false);
                                execute_cmd("shutdown /r /t 0 /f");
                            },
                            span { style: "display: inline-flex; align-items: center; justify-content: center; width: 14px; height: 14px; margin-right: 8px; vertical-align: middle;",
                                RefreshCcw {}
                            }
                            "Restart"
                        }
                    }
                }
            }
        }
    }
}
