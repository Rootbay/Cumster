pub mod audio;
pub mod toolbar;
pub mod canvas;

use crate::auth_state::AuthState;
use dioxus::prelude::*;
use shared::models::remotedesktop::*;
use shared::models::client::ClientInfo;

use toolbar::Toolbar;
use canvas::RemoteDesktopCanvas;

#[component]
pub fn RemoteDesktop(
    hwid: String,
    view_modal_title: Option<Signal<String>>,
) -> Element {
    let auth = use_context::<AuthState>();
    let is_connected = use_signal(|| false);
    let fps_display = use_signal(|| 0u32);
    let frame_count = use_signal(|| 0u64);
    let quality = use_signal(|| 23u8);
    let target_fps = use_signal(|| 30u8);
    let scale_factor = use_signal(|| 1.0f32);
    let mut error_msg = use_signal(|| None::<String>);
    let canvas_initialized = use_signal(|| false);
    let selected_monitor = use_signal(|| 0u8);
    let mut monitors = use_signal(Vec::<MonitorInfo>::new);
    let mouse_input_enabled = use_signal(|| false);
    let keyboard_input_enabled = use_signal(|| false);
    let active_backend = use_signal(|| "Auto".to_string());
    let preferred_backend = use_signal(|| CaptureBackendPreference::Auto);

    let mut show_macos_warning = use_signal(|| false);
    let mut start_capture_triggered = use_signal(|| false);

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
                    start_capture_triggered.set(true);
                }
            }
        });
    });

    // Start capture when triggered (by mount or manual confirmation)
    let hwid_capture = hwid.clone();
    use_effect(move || {
        if !start_capture_triggered() {
            return;
        }
        let hwid = hwid_capture.clone();
        spawn(async move {
            let api_url = AuthState::api_url();
            if let Some(client) = auth.api_client() {
                let action = RemoteDesktopAction::EnumerateMonitors;
                let _ = client
                    .post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid))
                    .json(&action)
                    .send()
                    .await;
                
                // Automatically start streaming the primary display on mount with a safe scaled resolution
                // to prevent massive native 4K streams from congesting the WebSocket on first load.
                let mut is_conn = is_connected;
                
                // Give EnumerateMonitors time to finish its DXGI initialization to prevent DXGI_ERROR_ACCESS_DENIED race condition
                crate::sleep(std::time::Duration::from_millis(500)).await;
                
                let start_action = RemoteDesktopAction::StartCapture {
                    fps: 30,
                    quality: 23,
                    width: 0, // Match the dropdown behavior
                    height: 0, // Match the dropdown behavior
                    monitor_index: 0,
                    preferred_backend: CaptureBackendPreference::Auto,
                };
                if let Ok(resp) = client.post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid)).json(&start_action).send().await {
                    if resp.status().is_success() {
                        is_conn.set(true);
                    }
                }
                
                // Poll for results
                for _ in 0..15 {
                    crate::sleep(std::time::Duration::from_secs(1)).await;
                    if let Ok(resp) = client
                        .get(format!("{}/api/clients/{}/results?plugin_id=4&desc=true", api_url, hwid))
                        .send()
                        .await
                    {
                        if let Ok(results) = resp.json::<Vec<serde_json::Value>>().await {
                            for r in results.into_iter().rev() {
                                if let Some(data) = r.get("data") {
                                    if let Some(monitors_obj) = data.get("Monitors") {
                                        if let Some(monitors_array) = monitors_obj.get("monitors").and_then(|m| m.as_array()) {
                                            if let Ok(m_list) = serde_json::from_value::<Vec<MonitorInfo>>(serde_json::Value::Array(monitors_array.clone())) {
                                                monitors.set(m_list);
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

    // Stop capture when the component is unmounted (navigate away, close tab, etc.)
    // Note: We do NOT send an out-of-band StopCapture HTTP call here, because closing the
    // WebSocket is already handled by VideoCanvas, which will cause the C2 server to detect
    // 0 active viewers and send StopCapture automatically. Sending it via HTTP causes race
    // conditions with popout window session initialization!
    let view_modal_title_drop = view_modal_title.clone();
    use_drop(move || {
        let view_modal_title_drop = view_modal_title_drop.clone();
        spawn(async move {
            let _ = document::eval(
                "document.title = 'Cumster'; \
                 const el = document.getElementById('view-modal-title'); \
                 if (el) el.innerText = 'Remote Desktop';"
            ).await;
            if let Some(mut title_sig) = view_modal_title_drop {
                title_sig.set("Remote Desktop".to_string());
            }
            #[cfg(feature = "desktop")]
            {
                dioxus::desktop::window().set_title("Cumster");
            }
        });
    });

    let view_modal_title_effect = view_modal_title.clone();
    use_effect(move || {
        let fps = fps_display();
        let title_sig_opt = view_modal_title_effect.clone();
        spawn(async move {
            let _ = document::eval(&format!(
                "document.title = 'Cumster - Remote Desktop | {} FPS'; \
                 const el = document.getElementById('view-modal-title'); \
                 if (el) el.innerText = 'Cumster - Remote Desktop | {} FPS';",
                fps, fps
            )).await;
            if let Some(mut title_sig) = title_sig_opt {
                title_sig.set(format!("Cumster - Remote Desktop | {} FPS", fps));
            }
            #[cfg(feature = "desktop")]
            {
                dioxus::desktop::window().set_title(&format!("Cumster - Remote Desktop | {} FPS", fps));
            }
        });
    });

    rsx! {
        div {
            id: "remote-desktop-container",
            class: "h-full flex flex-col",
            style: "background: #0a0a0f;",
            
            Toolbar {
                hwid: hwid.clone(),
                is_connected,
                quality,
                target_fps,
                scale_factor,
                selected_monitor,
                monitors,
                mouse_input_enabled,
                keyboard_input_enabled,
                preferred_backend,
                active_backend,
            }

            if let Some(err) = error_msg() {
                div {
                    class: "px-4 py-2 bg-red-500/10 border-b border-red-500/20 text-red-500 text-sm",
                    "{err}"
                }
            }

            RemoteDesktopCanvas {
                hwid: hwid.clone(),
                is_connected,
                canvas_initialized,
                frame_count,
                quality,
                fps_display,
                mouse_input_enabled,
                keyboard_input_enabled,
                active_backend,
            }

            // Status bar
            div {
                class: "flex items-center justify-between px-3 py-1.5 bg-[var(--surface-glass)] border-t border-[var(--border-subtle)]",
                div { class: "flex items-center gap-3",
                    span { class: "font-mono text-[10px]", style: "color: var(--status-online);",
                        if is_connected() { "● Connected" } else { "○ Disconnected" }
                    }
                    if is_connected() {
                        span {
                            class: "font-mono text-[9px] px-1 rounded font-bold uppercase",
                            style: if active_backend() == "DXGI" {
                                "background: rgba(34, 197, 94, 0.1); color: #22c55e; border: 1px solid rgba(34, 197, 94, 0.2);"
                            } else {
                                "background: rgba(249, 115, 22, 0.1); color: #f97316; border: 1px solid rgba(249, 115, 22, 0.2);"
                            },
                            "{active_backend}"
                        }
                    }
                    span { class: "font-mono text-[10px] text-[var(--text-secondary)]",
                        "{fps_display} fps"
                    }
                }
                span { class: "font-mono text-[10px] text-[var(--text-secondary)]",
                    "Target: {target_fps()} fps | Q: {quality()}"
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
                            "macOS Screen Recording Warning"
                        }
                    }

                    // Message Content
                    div { style: "display: flex; flex-direction: column; gap: 1rem; color: #94a3b8; font-size: 0.95rem; line-height: 1.6; text-align: left; background: rgba(0,0,0,0.2); padding: 1.25rem; border-radius: 8px; border: 1px solid rgba(255,255,255,0.03);",
                        p { style: "margin: 0; color: #cbd5e1; font-weight: 500;",
                            "The target client is running macOS, which requires explicit user consent for screen recording."
                        }
                        p { style: "margin: 0; font-size: 0.9rem;",
                            "Opening the remote desktop session will trigger a system-level permission popup on the macOS user's screen."
                        }
                        p { style: "margin: 0; font-size: 0.85rem; color: #fca5a5; font-style: italic;",
                            "If the target user has not already granted screen recording permission, they will have to allow it in System Settings to establish the stream."
                        }
                    }

                    // Actions
                    div { style: "display: flex; justify-content: stretch; gap: 12px; margin-top: 0.5rem; width: 100%;",
                        button {
                            style: "flex: 1; padding: 0.75rem 1.25rem; border-radius: 8px; background: rgba(255,255,255,0.04); color: #cbd5e1; border: 1px solid rgba(255,255,255,0.08); cursor: pointer; transition: all 0.2s; font-weight: 600; font-size: 0.95rem; hover:background: rgba(255,255,255,0.08); hover:border-color: rgba(255,255,255,0.15);",
                            onclick: move |_| {
                                show_macos_warning.set(false);
                                error_msg.set(Some("Connection cancelled by user.".to_string()));
                            },
                            "Deny / Cancel"
                        }
                        button {
                            style: "flex: 1; padding: 0.75rem 1.25rem; border-radius: 8px; background: #ef4444; color: white; border: none; cursor: pointer; transition: all 0.2s; font-weight: 600; font-size: 0.95rem; box-shadow: 0 4px 12px rgba(239, 68, 68, 0.2); hover:background: #dc2626; hover:box-shadow: 0 6px 16px rgba(239, 68, 68, 0.35);",
                            onclick: move |_| {
                                show_macos_warning.set(false);
                                start_capture_triggered.set(true);
                            },
                            "Confirm & Open"
                        }
                    }
                }
            }
        }
    }
}
