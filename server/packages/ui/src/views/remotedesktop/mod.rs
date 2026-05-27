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
    let hwid_drop = hwid.clone();
    let view_modal_title_drop = view_modal_title.clone();
    use_drop(move || {
        let hwid = hwid_drop.clone();
        let view_modal_title_drop = view_modal_title_drop.clone();
        spawn(async move {
            let api_url = AuthState::api_url();
            if let Some(client) = auth.api_client() {
                let _ = client
                    .post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid))
                    .json(&RemoteDesktopAction::StopCapture)
                    .send()
                    .await;
            }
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
            style: "display: flex; flex-direction: column; width: 100%; height: 100%; background: #0a0a0f; color: white; font-family: 'Inter', sans-serif; position: relative;",
            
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
            }

            if let Some(err) = error_msg() {
                div {
                    style: "padding: 8px 16px; background: rgba(239,68,68,0.1); border-bottom: 1px solid rgba(239,68,68,0.2); color: #ef4444; font-size: 0.85rem;",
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
            }
        }
    }
}
