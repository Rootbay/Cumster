use crate::auth_state::AuthState;
use crate::components::VideoCanvas;
use dioxus::prelude::*;
use shared::models::webcam::*;

#[component]
pub fn Webcam(hwid: String) -> Element {
    let auth = use_context::<AuthState>();
    let mut is_connected = use_signal(|| false);
    let mut error_msg = use_signal(|| None::<String>);
    let mut devices = use_signal(Vec::<WebcamDevice>::new);
    let mut selected_device = use_signal(|| 0u32);
    let mut target_fps = use_signal(|| 15u32);
    let canvas_initialized = use_signal(|| false);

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
            style: "display: flex; flex-direction: column; width: 100%; height: 100%; background: transparent; color: var(--text); font-family: 'Inter', sans-serif;",
            
            div {
                style: "display: flex; align-items: center; padding: 10px 15px; background: rgba(255,255,255,0.05); border-bottom: 1px solid rgba(255,255,255,0.1); gap: 15px;",
                select {
                    class: "premium-select",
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
                    class: "premium-select",
                    onchange: move |evt| {
                        if let Ok(val) = evt.value().parse::<u32>() {
                            target_fps.set(val);
                        }
                    },
                    option { value: "15", "15 FPS" }
                    option { value: "30", "30 FPS" }
                    option { value: "60", "60 FPS" }
                }
                if !is_connected() {
                    button {
                        style: "background: #d97706; color: white; border: none; padding: 5px 15px; border-radius: 4px; cursor: pointer;",
                        disabled: devices().is_empty(),
                        opacity: if devices().is_empty() { "0.5" } else { "1" },
                        onclick: start_capture,
                        "Start Capture"
                    }
                } else {
                    button {
                        style: "background: #ef4444; color: white; border: none; padding: 5px 15px; border-radius: 4px; cursor: pointer;",
                        onclick: stop_capture,
                        "Stop Capture"
                    }
                }
            }

            if let Some(err) = error_msg() {
                div {
                    style: "padding: 8px 16px; background: rgba(239,68,68,0.1); border-bottom: 1px solid rgba(239,68,68,0.2); color: #ef4444; font-size: 0.85rem;",
                    "{err}"
                }
            }

            div {
                style: "flex: 1; display: flex; align-items: center; justify-content: center; overflow: hidden; background: #000;",
                VideoCanvas {
                    hwid: hwid.clone(),
                    is_connected,
                    canvas_initialized,
                    ws_endpoint: "/webcam/ws".to_string(),
                    namespace: "webcam".to_string(),
                }
            }
        }
    }
}
