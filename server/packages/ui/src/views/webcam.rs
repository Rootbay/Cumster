use crate::auth_state::AuthState;
use crate::components::VideoCanvas;
use crate::tab_state::TabState;
use dioxus::prelude::*;
use lucide_dioxus::{Camera, Square, Video};
use shared::models::webcam::*;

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
    let mut selected_device = use_signal(|| 0u32);
    let mut target_fps = use_signal(|| 15u32);
    let canvas_initialized = use_signal(|| false);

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

    // Fetch devices on mount
    let hwid_enum = hwid.clone();
    use_effect(move || {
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

    rsx! {
        div {
            class: "h-full flex flex-col font-['Inter'] text-[var(--text-primary)] bg-transparent",
            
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
                    select {
                        class: "bg-transparent text-[10px] px-2 py-1 rounded border border-[var(--border-subtle)] text-[var(--text-primary)] outline-none focus:border-[var(--accent)]",
                        onchange: move |evt| {
                            if let Ok(val) = evt.value().parse::<u32>() {
                                selected_device.set(val);
                            }
                        },
                        if devices().is_empty() {
                            option { value: "0", "No webcams found" }
                        } else {
                            for device in devices().iter() {
                                option { value: "{device.index}", "{device.name}" }
                            }
                        }
                    }
                    select {
                        class: "bg-transparent text-[10px] px-2 py-1 rounded border border-[var(--border-subtle)] text-[var(--text-primary)] outline-none focus:border-[var(--accent)]",
                        onchange: move |evt| {
                            if let Ok(val) = evt.value().parse::<u32>() {
                                target_fps.set(val);
                            }
                        },
                        option { value: "15", "15 FPS" }
                        option { value: "30", "30 FPS" }
                        option { value: "60", "60 FPS" }
                    }
                    
                    button {
                        class: "flex items-center gap-1.5 px-3 py-1 rounded text-[10px] font-medium transition-colors border-none outline-none cursor-pointer",
                        style: if is_connected() {
                            "background: rgba(255, 51, 51, 0.15); color: var(--severity-high);"
                        } else {
                            "background: var(--accent-dim); color: var(--accent);"
                        },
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
                    class: "px-4 py-2 bg-[rgba(239,68,68,0.1)] border-b border-[rgba(239,68,68,0.2)] text-[#ef4444] text-[13px]",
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
        }
    }
}
