pub mod audio;
pub mod toolbar;
pub mod canvas;

use crate::auth_state::AuthState;
use dioxus::prelude::*;
use shared::models::remotedesktop::*;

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
    let error_msg = use_signal(|| None::<String>);
    let canvas_initialized = use_signal(|| false);
    let selected_monitor = use_signal(|| 0u8);
    let mut monitors = use_signal(Vec::<MonitorInfo>::new);
    let mouse_input_enabled = use_signal(|| false);
    let keyboard_input_enabled = use_signal(|| false);
    let active_backend = use_signal(|| "Auto".to_string());
    let preferred_backend = use_signal(|| CaptureBackendPreference::Auto);

    // Fetch monitors
    let hwid_enum = hwid.clone();
    use_effect(move || {
        let hwid = hwid_enum.clone();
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
    }
}
