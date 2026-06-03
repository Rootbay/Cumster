use crate::auth_state::AuthState;
use crate::components::{VideoCanvas, dropdown::{Dropdown, DropdownOption}};
use crate::tab_state::TabState;
use dioxus::prelude::*;
use lucide_dioxus::{Camera, Square, Video, ChevronDown, Zap};
use shared::models::webcam::*;
use shared::models::client::ClientInfo;

#[component]
pub fn Webcam(
    hwid: String,
    view_modal_title: Option<Signal<String>>,
) -> Element {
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

    let mut is_connected = use_signal(|| false);
    let mut error_msg = use_signal(|| None::<String>);
    let mut devices = use_signal(Vec::<WebcamDevice>::new);
    let selected_device = use_signal(|| 0u32);
    let target_fps = use_signal(|| 15u32);
    let canvas_initialized = use_signal(|| false);

    let mut show_macos_warning = use_signal(|| false);
    let mut start_flow_triggered = use_signal(|| false);

    let view_modal_title_future = view_modal_title.clone();
    use_future(move || {
        let is_conn = is_connected();
        let title_sig_opt = view_modal_title_future.clone();
        async move {
            if is_conn {
                loop {
                    crate::sleep(std::time::Duration::from_secs(1)).await;
                    
                    let fps = if let Ok(val) = document::eval("return window.__webcamGetFps ? window.__webcamGetFps() : 0;").await {
                        val.as_u64().unwrap_or(0)
                    } else {
                        0
                    };
                    
                    let title = format!("Cumster - Webcam Control | {} FPS", fps);
                    
                    let _ = document::eval(&format!(
                        "document.title = '{}'; \
                         const el = document.getElementById('view-modal-title'); \
                         if (el) el.innerText = '{}';",
                        title, title
                    )).await;
                    
                    if let Some(title_sig) = title_sig_opt.clone() {
                        let mut ts = title_sig;
                        ts.set(title.clone());
                    }
                    
                    #[cfg(feature = "desktop")]
                    {
                        dioxus::desktop::window().set_title(&title);
                    }
                }
            } else {
                let title = "Cumster - Webcam Control";
                let _ = document::eval(&format!(
                    "document.title = 'Cumster'; \
                     const el = document.getElementById('view-modal-title'); \
                     if (el) el.innerText = '{}';",
                    title
                )).await;
                if let Some(title_sig) = title_sig_opt {
                    let mut ts = title_sig;
                    ts.set(title.to_string());
                }
                #[cfg(feature = "desktop")]
                {
                    dioxus::desktop::window().set_title("Cumster");
                }
            }
        }
    });

    let view_modal_title_drop = view_modal_title.clone();
    use_drop(move || {
        let view_modal_title_drop = view_modal_title_drop.clone();
        spawn(async move {
            let _ = document::eval(
                "document.title = 'Cumster'; \
                 const el = document.getElementById('view-modal-title'); \
                 if (el) el.innerText = 'Webcam Control';"
            ).await;
            if let Some(title_sig) = view_modal_title_drop {
                let mut ts = title_sig;
                ts.set("Webcam Control".to_string());
            }
            #[cfg(feature = "desktop")]
            {
                dioxus::desktop::window().set_title("Cumster");
            }
        });
    });

    // OS Check on mount
    let hwid_os_check = hwid.clone();
    use_effect(move || {
        let hwid = hwid_os_check.clone();
        spawn(async move {
            let api_url = AuthState::api_url();
            if let Some(client) = auth.api_client() {
                let mut is_macos = false;
                if let Ok(resp) = client.get(format!("{}/api/clients", api_url)).send().await {
                    if let Ok(list) = resp.json::<Vec<ClientInfo>>().await {
                        if let Some(c) = list.into_iter().find(|c| c.hwid == hwid) {
                            let os = c.os_version.to_lowercase();
                            if os.contains("mac") || os.contains("darwin") || os.contains("os x") {
                                is_macos = true;
                            }
                        }
                    }
                }

                if is_macos {
                    show_macos_warning.set(true);
                } else {
                    start_flow_triggered.set(true);
                }
            }
        });
    });

    // Fetch devices once flow is triggered
    let hwid_enum = hwid.clone();
    use_effect(move || {
        if !start_flow_triggered() {
            return;
        }
        let hwid = hwid_enum.clone();
        spawn(async move {
            let api_url = AuthState::api_url();
            if let Some(client) = auth.api_client() {
                let action = WebcamAction::GetDevices;
                let _ = client
                    .post(format!("{}/api/clients/{}/webcam", api_url, hwid))
                    .json(&action)
                    .send()
                    .await;
                
                // Poll for results
                for _ in 0..15 {
                    crate::sleep(std::time::Duration::from_secs(1)).await;
                    if let Ok(resp) = client
                        .get(format!("{}/api/clients/{}/results?plugin_id=7", api_url, hwid))
                        .send()
                        .await
                    {
                        if let Ok(results) = resp.json::<Vec<serde_json::Value>>().await {
                            for r in results.into_iter().rev() {
                                if let Some(data) = r.get("data") {
                                    if let Some(devices_obj) = data.get("Devices") {
                                        if let Some(devices_array) = devices_obj.get("devices").and_then(|m| m.as_array()) {
                                            if let Ok(m_list) = serde_json::from_value::<Vec<WebcamDevice>>(serde_json::Value::Array(devices_array.clone())) {
                                                devices.set(m_list);
                                                return;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        });
    });

    let start_capture = {
        let hwid = hwid.clone();
        move |_| {
            let hwid = hwid.clone();
            spawn(async move {
                let api_url = AuthState::api_url();
                if let Some(client) = auth.api_client() {
                    let action = WebcamAction::Start {
                        device_index: selected_device(),
                        fps: target_fps(),
                    };
                    match client
                        .post(format!("{}/api/clients/{}/webcam", api_url, hwid))
                        .json(&action)
                        .send()
                        .await
                    {
                        Ok(resp) if resp.status().is_success() => {
                            is_connected.set(true);
                            error_msg.set(None);
                        }
                        Ok(resp) => {
                            error_msg.set(Some(format!("Failed to start: HTTP {}", resp.status())));
                        }
                        Err(e) => {
                            error_msg.set(Some(format!("Connection error: {}", e)));
                        }
                    }
                }
            });
        }
    };

    let stop_capture = {
        let hwid = hwid.clone();
        move |_| {
            let hwid = hwid.clone();
            spawn(async move {
                let api_url = AuthState::api_url();
                if let Some(client) = auth.api_client() {
                    let action = WebcamAction::Stop;
                    let _ = client
                        .post(format!("{}/api/clients/{}/webcam", api_url, hwid))
                        .json(&action)
                        .send()
                        .await;
                    is_connected.set(false);
                }
            });
        }
    };

    let device_name = devices().iter()
        .find(|d| d.index == selected_device())
        .map(|d| d.name.clone())
        .unwrap_or_else(|| "Webcam".to_string());

    rsx! {
        div {
            class: "h-full flex flex-col font-['Inter'] text-[var(--text-primary)] bg-[#0a0a0f]",
            
            // Toolbar
            div {
                class: "flex items-center justify-between px-3 py-2 bg-[var(--surface-glass)] border-b border-[var(--border-subtle)]",
                
                // Left Side (Icon + Name)
                div {
                    class: "flex items-center gap-2",
                    Video { size: 13, style: "color: var(--accent);" }
                    span {
                        class: "text-xs font-medium text-[var(--text-primary)]",
                        "{display_name}"
                    }
                }
                
                // Right Side (Controls)
                div {
                    class: "flex items-center gap-2",
                    
                    // Device Dropdown
                    Dropdown {
                        options: if devices().is_empty() {
                            vec![DropdownOption::new("0", "No webcams found")]
                        } else {
                            devices().iter().map(|d| DropdownOption::new(d.index.to_string(), d.name.clone())).collect()
                        },
                        selected_id: selected_device().to_string(),
                        button_class: "flex items-center justify-center h-6 px-1.5 rounded transition-colors text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]".to_string(),
                        custom_button_content: rsx! { 
                            div { class: "flex items-center gap-1",
                                Camera { size: 13 }
                                ChevronDown { size: 12, class: "opacity-60" }
                            }
                        },
                        menu_width: "250px".to_string(),
                        disabled: devices().is_empty(),
                        on_select: {
                            let mut sd = selected_device;
                            move |id: String| {
                                if let Ok(val) = id.parse::<u32>() {
                                    sd.set(val);
                                }
                            }
                        }
                    }
                    
                    // FPS Dropdown
                    Dropdown {
                        options: vec![
                            DropdownOption::new("15", "15 FPS"),
                            DropdownOption::new("30", "30 FPS"),
                            DropdownOption::new("60", "60 FPS"),
                        ],
                        selected_id: target_fps().to_string(),
                        button_class: "flex items-center justify-center h-6 px-1.5 rounded transition-colors text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]".to_string(),
                        custom_button_content: rsx! { 
                            div { class: "flex items-center gap-1",
                                Zap { size: 13 }
                                ChevronDown { size: 12, class: "opacity-60" }
                            }
                        },
                        menu_width: "100px".to_string(),
                        on_select: {
                            let mut tf = target_fps;
                            move |id: String| {
                                if let Ok(val) = id.parse::<u32>() {
                                    tf.set(val);
                                }
                            }
                        }
                    }
                    
                    div { class: "w-[1px] h-3.5 mx-1 bg-[var(--border-subtle)]" }
                    
                    // Start/Stop Toggle Button
                    button {
                        class: if is_connected() {
                            "flex items-center h-6 px-2.5 rounded transition-colors text-[var(--accent)] bg-[var(--surface-hover)] border border-[var(--accent)]/20 text-[11px] font-medium gap-1.5 cursor-pointer"
                        } else {
                            "flex items-center h-6 px-2.5 rounded transition-colors text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--text-primary)] border border-transparent text-[11px] font-medium gap-1.5 cursor-pointer"
                        },
                        title: if is_connected() { "Stop Camera Stream" } else { "Start Camera Stream" },
                        disabled: devices().is_empty(),
                        onclick: move |_| {
                            if is_connected() {
                                stop_capture(());
                            } else {
                                start_capture(());
                            }
                        },
                        if is_connected() {
                            Square { size: 12 }
                            "Stop"
                        } else {
                            Camera { size: 12 }
                            "Start"
                        }
                    }
                }
            }

            if let Some(err) = error_msg() {
                div {
                    class: "px-4 py-2 bg-red-500/10 border-b border-red-500/20 text-red-500 text-sm",
                    "{err}"
                }
            }

            // Stream Viewport
            div {
                class: "flex-1 flex items-center justify-center p-4 bg-[#0a0a0f]",
                
                div {
                    class: "relative rounded overflow-hidden flex items-center justify-center border border-[var(--border-subtle)] bg-[#111118]",
                    style: "width: 100%; height: 100%; max-width: 1280px; max-height: 720px;",
                    
                    if is_connected() {
                        VideoCanvas {
                            hwid: hwid.clone(),
                            is_connected,
                            canvas_initialized,
                            ws_endpoint: "/webcam/ws".to_string(),
                            namespace: "webcam".to_string(),
                        }
                    } else {
                        div {
                            class: "flex flex-col items-center gap-2",
                            Camera { size: 32, style: "color: var(--text-secondary); opacity: 0.3;" }
                            span {
                                class: "text-xs text-[var(--text-secondary)]",
                                "Camera stream not active"
                            }
                            span {
                                class: "text-[10px] text-[var(--text-secondary)] opacity-60",
                                "Click Start to begin streaming"
                            }
                        }
                    }
                }
            }
            
            // Status bar
            div {
                class: "flex items-center justify-between px-3 py-1.5 bg-[var(--surface-glass)] border-t border-[var(--border-subtle)]",
                div { class: "flex items-center gap-3",
                    span { class: "font-mono text-[10px]", style: if is_connected() { "color: var(--status-online);" } else { "color: var(--text-secondary);" },
                        if is_connected() { "● Connected" } else { "○ Disconnected" }
                    }
                    if is_connected() {
                        div { class: "w-[1px] h-3 mx-1 bg-[var(--border-subtle)]" }
                        span { class: "font-mono text-[10px] text-[var(--text-secondary)]",
                            "{device_name}"
                        }
                        div { class: "w-[1px] h-3 mx-1 bg-[var(--border-subtle)]" }
                        span { class: "font-mono text-[10px] text-[var(--text-secondary)]",
                            "{target_fps()} FPS"
                        }
                    }
                }
                span { class: "font-mono text-[10px] text-[var(--text-secondary)]",
                    if is_connected() { "Streaming" } else { "Idle" }
                }
            }
        }

        if show_macos_warning() {
            div {
                style: "position: fixed; inset: 0; background: rgba(2, 6, 23, 0.85); backdrop-filter: blur(12px); z-index: 2000; display: flex; align-items: center; justify-content: center; padding: 2rem; box-sizing: border-box;",
                div {
                    class: "glass",
                    style: "width: 480px; max-width: 95%; background: rgba(15, 23, 42, 0.95); border: 1px solid rgba(239, 68, 68, 0.2); border-radius: 16px; padding: 2rem; box-shadow: 0 25px 50px -12px rgba(0, 0, 0, 0.6); display: flex; flex-direction: column; gap: 1.5rem; text-align: center;",
                    
                    // Alert Icon & Header
                    div { style: "display: flex; flex-direction: column; align-items: center; gap: 0.75rem;",
                        div {
                            style: "width: 56px; height: 56px; background: rgba(239, 68, 68, 0.1); border: 1px solid rgba(239, 68, 68, 0.2); border-radius: 50%; display: flex; align-items: center; justify-content: center; color: #ef4444; font-size: 1.75rem; font-weight: bold; margin-bottom: 0.5rem;",
                            "!"
                        }
                        h3 { style: "margin: 0; font-size: 1.3rem; font-weight: 700; color: #f8fafc; font-family: 'Inter', sans-serif; letter-spacing: -0.02em;",
                            "macOS Webcam Access Warning"
                        }
                    }

                    // Message Content
                    div { style: "display: flex; flex-direction: column; gap: 1rem; color: #94a3b8; font-size: 0.95rem; line-height: 1.6; text-align: left; background: rgba(0,0,0,0.2); padding: 1.25rem; border-radius: 8px; border: 1px solid rgba(255,255,255,0.03);",
                        p { style: "margin: 0; color: #cbd5e1; font-weight: 500;",
                            "The target client is running macOS, which requires explicit user consent for webcam capture."
                        }
                        p { style: "margin: 0; font-size: 0.9rem;",
                            "Opening the webcam session will trigger a system-level permission popup on the macOS user's screen."
                        }
                        p { style: "margin: 0; font-size: 0.85rem; color: #fca5a5; font-style: italic;",
                            "If the target user has not already granted camera permission, they will have to allow it in System Settings to establish the stream."
                        }
                    }

                    // Actions
                    div { style: "display: flex; justify-content: stretch; gap: 12px; margin-top: 0.5rem; width: 100%;",
                        button {
                            style: "flex: 1; padding: 0.75rem 1.25rem; border-radius: 8px; background: rgba(255,255,255,0.04); color: #cbd5e1; border: 1px solid rgba(255,255,255,0.08); cursor: pointer; transition: all 0.2s; font-weight: 600; font-size: 0.95rem; hover:background: rgba(255,255,255,0.08); hover:border-color: rgba(255,255,255,0.15);",
                            onclick: move |_| {
                                show_macos_warning.set(false);
                                error_msg.set(Some("Webcam capture cancelled by user.".to_string()));
                            },
                            "Deny / Cancel"
                        }
                        button {
                            style: "flex: 1; padding: 0.75rem 1.25rem; border-radius: 8px; background: #ef4444; color: white; border: none; cursor: pointer; transition: all 0.2s; font-weight: 600; font-size: 0.95rem; box-shadow: 0 4px 12px rgba(239, 68, 68, 0.2); hover:background: #dc2626; hover:box-shadow: 0 6px 16px rgba(239, 68, 68, 0.35);",
                            onclick: move |_| {
                                show_macos_warning.set(false);
                                start_flow_triggered.set(true);
                            },
                            "Confirm & Open"
                        }
                    }
                }
            }
        }
    }
}
