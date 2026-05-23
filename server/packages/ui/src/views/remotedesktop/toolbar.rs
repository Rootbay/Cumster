use super::audio::AudioControls;
use crate::auth_state::AuthState;
use dioxus::prelude::*;
use lucide_dioxus::{Play, Square, MousePointer2};
use shared::models::remotedesktop::*;

#[component]
pub fn Toolbar(
    hwid: String,
    is_connected: Signal<bool>,
    fps_display: Signal<u32>,
    frame_count: Signal<u64>,
    quality: Signal<u8>,
    target_fps: Signal<u8>,
    mut scale_factor: Signal<f32>,
    selected_monitor: Signal<u8>,
    monitors: Signal<Vec<MonitorInfo>>,
    mut input_enabled: Signal<bool>,
) -> Element {
    let auth = use_context::<AuthState>();
    let hwid_clone = hwid.clone();

    rsx! {
        // Toolbar
        div { style: "display: flex; align-items: center; gap: 16px; padding: 10px 16px; background: rgba(255,255,255,0.03); border-bottom: 1px solid rgba(255,255,255,0.08); flex-shrink: 0;",


            // Spacer
            div { style: "flex: 1;" }

            // FPS counter
            div { style: "display: flex; align-items: center; gap: 6px; padding: 4px 10px; background: rgba(217,119,6,0.12); border-radius: 6px;",
                span { style: "font-size: 0.8rem; color: #d97706;", "{fps_display()} fps" }
            }

            // Frame counter
            div { style: "display: flex; align-items: center; gap: 6px; padding: 4px 10px; background: rgba(255,255,255,0.05); border-radius: 6px;",
                span { style: "font-size: 0.8rem; color: #94a3b8;", "Frames: {frame_count()}" }
            }

            // Quality dropdown
            div { style: "display: flex; align-items: center; gap: 8px;",
                span { style: "font-size: 0.8rem; color: #94a3b8;", "Quality:" }
                select {
                    style: "background: var(--input-bg); border: 1px solid var(--border); color: var(--text); border-radius: 4px; padding: 2px 6px; font-size: 0.8rem; outline: none; transition: border-color 0.2s; cursor: pointer; focus:border-color: var(--accent);",
                    value: "{quality()}",
                    onchange: {
                        let hwid = hwid_clone.clone();
                        let mut quality_sig = quality;
                        move |e: FormEvent| {
                            if let Ok(v) = e.value().parse::<u8>() {
                                quality_sig.set(v);
                                let hwid = hwid.clone();
                                spawn(async move {
                                    let api_url = AuthState::api_url();
                                    if let Some(client) = auth.api_client() {
                                        let action = RemoteDesktopAction::SetParams {
                                            fps: None,
                                            quality: Some(v),
                                        };
                                        let _ = client
                                            .post(
                                                format!("{}/api/clients/{}/remote-desktop", api_url, hwid),
                                            )
                                            .json(&action)
                                            .send()
                                            .await;
                                    }
                                });
                            }
                        }
                    },
                    option { value: "10", "Very High" }
                    option { value: "18", "High" }
                    option { value: "23", "Medium" }
                    option { value: "35", "Low" }
                    option { value: "51", "Ultra Low" }
                }
            }

            // FPS dropdown
            div { style: "display: flex; align-items: center; gap: 8px;",
                span { style: "font-size: 0.8rem; color: #94a3b8;", "FPS:" }
                select {
                    style: "background: var(--input-bg); border: 1px solid var(--border); color: var(--text); border-radius: 4px; padding: 2px 6px; font-size: 0.8rem; outline: none; transition: border-color 0.2s; cursor: pointer; focus:border-color: var(--accent);",
                    value: "{target_fps()}",
                    onchange: {
                        let hwid = hwid_clone.clone();
                        let mut fps_sig = target_fps;
                        move |e: FormEvent| {
                            if let Ok(v) = e.value().parse::<u8>() {
                                fps_sig.set(v);
                                let hwid = hwid.clone();
                                spawn(async move {
                                    let api_url = AuthState::api_url();
                                    if let Some(client) = auth.api_client() {
                                        let action = RemoteDesktopAction::SetParams {
                                            fps: Some(v),
                                            quality: None,
                                        };
                                        let _ = client
                                            .post(
                                                format!("{}/api/clients/{}/remote-desktop", api_url, hwid),
                                            )
                                            .json(&action)
                                            .send()
                                            .await;
                                    }
                                });
                            }
                        }
                    },
                    option { value: "15", "15 FPS" }
                    option { value: "30", "30 FPS" }
                    option { value: "60", "60 FPS" }
                }
            }

            // Resolution dropdown
            div { style: "display: flex; align-items: center; gap: 8px;",
                span { style: "font-size: 0.8rem; color: #94a3b8;", "Resolution:" }
                select {
                    style: "background: var(--input-bg); border: 1px solid var(--border); color: var(--text); border-radius: 4px; padding: 2px 6px; font-size: 0.8rem; outline: none; transition: border-color 0.2s; cursor: pointer; focus:border-color: var(--accent);",
                    value: "{scale_factor()}",
                    onchange: {
                        let hwid_clone = hwid_clone.clone();
                        let mut is_connected_sig = is_connected;
                        let mut scale_factor_sig = scale_factor;
                        let monitors_sig = monitors;
                        let selected_monitor_sig = selected_monitor;
                        move |evt| {
                            if let Ok(scale) = evt.value().parse::<f32>() {
                                scale_factor_sig.set(scale);
                                is_connected_sig.set(false);
                                
                                let mut target_w = 0;
                                let mut target_h = 0;
                                if let Some(m) = monitors_sig().iter().find(|m| m.id == selected_monitor_sig()) {
                                    target_w = (m.width as f32 * scale) as u16;
                                    target_h = (m.height as f32 * scale) as u16;
                                }

                                let hwid = hwid_clone.clone();
                                spawn(async move {
                                    let api_url = AuthState::api_url();
                                    if let Some(client) = auth.api_client() {
                                        let _ = client
                                            .post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid))
                                            .json(&RemoteDesktopAction::StopCapture)
                                            .send()
                                            .await;
                                    }
                                    let _ = document::eval("if (window.__rdCleanup) window.__rdCleanup();").await;
                                    crate::sleep(std::time::Duration::from_millis(500)).await;
                                    let api_url = AuthState::api_url();
                                    if let Some(client) = auth.api_client() {
                                        let action = RemoteDesktopAction::StartCapture {
                                            fps: target_fps(),
                                            quality: quality(),
                                            width: target_w,
                                            height: target_h,
                                            monitor_index: selected_monitor_sig(),
                                        };
                                        if let Ok(resp) = client.post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid)).json(&action).send().await {
                                            if resp.status().is_success() {
                                                is_connected_sig.set(true);
                                            }
                                        }
                                    }
                                });
                            }
                        }
                    },
                    option { value: "1", "100% (Native)" }
                    option { value: "0.75", "75% (Smooth)" }
                    option { value: "0.5", "50% (Fastest)" }
                }
            }

            // Monitor dropdown
            div { style: "display: flex; align-items: center; gap: 8px;",
                span { style: "font-size: 0.8rem; color: #94a3b8;", "Display:" }
                select {
                    style: "background: var(--input-bg); border: 1px solid var(--border); color: var(--text); border-radius: 4px; padding: 2px 6px; font-size: 0.8rem; outline: none; transition: border-color 0.2s; cursor: pointer; focus:border-color: var(--accent);",
                    value: "{selected_monitor()}",
                    onchange: {
                        let hwid_clone = hwid_clone.clone();
                        let mut is_connected_sig = is_connected;
                        let mut selected_monitor_sig = selected_monitor;
                        move |evt| {
                            if let Ok(idx) = evt.value().parse::<u8>() {
                                selected_monitor_sig.set(idx);
                                is_connected_sig.set(false);
                                let hwid = hwid_clone.clone();
                                spawn(async move {
                                    // Send stop first
                                    let api_url = AuthState::api_url();
                                    if let Some(client) = auth.api_client() {
                                        let _ = client
                                            .post(

                                                format!("{}/api/clients/{}/remote-desktop", api_url, hwid),
                                            )
                                            .json(&RemoteDesktopAction::StopCapture)
                                            .send()
                                            .await;
                                    }
                                    let _ = document::eval(
                                            "if (window.__rdCleanup) window.__rdCleanup();",
                                        )
                                        .await;
                                    crate::sleep(std::time::Duration::from_millis(500)).await;
                                    let api_url = AuthState::api_url();
                                    if let Some(client) = auth.api_client() {
                                        let mut target_w = 0;
                                        let mut target_h = 0;
                                        if let Some(m) = monitors().iter().find(|m| m.id == idx) {
                                            target_w = (m.width as f32 * scale_factor()) as u16;
                                            target_h = (m.height as f32 * scale_factor()) as u16;
                                        }
                                        let action = RemoteDesktopAction::StartCapture {
                                            fps: target_fps(),
                                            quality: quality(),
                                            width: target_w,
                                            height: target_h,
                                            monitor_index: idx,
                                        };
                                        if let Ok(resp) = client
                                            .post(
                                                format!("{}/api/clients/{}/remote-desktop", api_url, hwid),
                                            )
                                            .json(&action)
                                            .send()
                                            .await
                                        {
                                            if resp.status().is_success() {
                                                is_connected_sig.set(true);
                                            }
                                        }
                                    }
                                });
                            }
                        }
                    },
                    if monitors().is_empty() {
                        option { value: "0", "Primary Display" }
                    } else {
                        for (i, m) in monitors().into_iter().enumerate() {
                            option { value: "{m.id}", "Display {i + 1} ({m.width}x{m.height})" }
                        }
                    }
                }
            }

            // Request Keyframe button
            button {
                style: "padding: 4px 12px; background: rgba(217,119,6,0.16); border: 1px solid rgba(217,119,6,0.25); border-radius: 6px; color: #d97706; cursor: pointer; font-size: 0.8rem; font-family: 'Inter', sans-serif;",
                onclick: {
                    let hwid = hwid_clone.clone();
                    move |_| {
                        let hwid = hwid.clone();
                        spawn(async move {
                            let api_url = AuthState::api_url();
                            if let Some(client) = auth.api_client() {
                                let action = RemoteDesktopAction::RequestKeyframe;
                                let _ = client
                                    .post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid))
                                    .json(&action)
                                    .send()
                                    .await;
                            }
                        });
                    }
                },
                "⟳ Keyframe"
            }

            // Video Start/Stop Toggle
            button {
                style: if is_connected() { "padding: 4px 12px; background: rgba(239,68,68,0.15); border: 1px solid rgba(239,68,68,0.3); border-radius: 6px; color: #ef4444; cursor: pointer; font-size: 0.8rem; font-family: 'Inter', sans-serif; display: flex; align-items: center; gap: 6px;" } else { "padding: 4px 12px; background: rgba(52,211,153,0.15); border: 1px solid rgba(52,211,153,0.3); border-radius: 6px; color: #34d399; cursor: pointer; font-size: 0.8rem; font-family: 'Inter', sans-serif; display: flex; align-items: center; gap: 6px;" },
                onclick: {
                    let hwid = hwid_clone.clone();
                    let mut is_connected_sig = is_connected;
                    move |_| {
                        let hwid = hwid.clone();
                        if is_connected_sig() {
                            is_connected_sig.set(false);
                            spawn(async move {
                                let api_url = AuthState::api_url();
                                if let Some(client) = auth.api_client() {
                                    let _ = client
                                        .post(
                                            format!("{}/api/clients/{}/remote-desktop", api_url, hwid),
                                        )
                                        .json(&RemoteDesktopAction::StopCapture)
                                        .send()
                                        .await;
                                }
                                let _ = document::eval(
                                        "if (window.__rdCleanup) window.__rdCleanup();",
                                    )
                                    .await;
                            });
                        } else {
                            spawn(async move {
                                let api_url = AuthState::api_url();
                                if let Some(client) = auth.api_client() {
                                    let mut target_w = 0;
                                    let mut target_h = 0;
                                    if let Some(m) = monitors().iter().find(|m| m.id == selected_monitor()) {
                                        target_w = (m.width as f32 * scale_factor()) as u16;
                                        target_h = (m.height as f32 * scale_factor()) as u16;
                                    }
                                    let action = RemoteDesktopAction::StartCapture {
                                        fps: target_fps(),
                                        quality: quality(),
                                        width: target_w,
                                        height: target_h,
                                        monitor_index: selected_monitor(),
                                    };
                                    if let Ok(resp) = client
                                        .post(
                                            format!("{}/api/clients/{}/remote-desktop", api_url, hwid),
                                        )
                                        .json(&action)
                                        .send()
                                        .await
                                    {
                                        if resp.status().is_success() {
                                            is_connected_sig.set(true);
                                        }
                                    }
                                }
                            });
                        }
                    }
                },
                if is_connected() {
                    span { style: "display: flex; align-items: center; justify-content: center; width: 14px; height: 14px;",
                        Square {}
                    }
                    "Stop Video"
                } else {
                    span { style: "display: flex; align-items: center; justify-content: center; width: 14px; height: 14px;",
                        Play {}
                    }
                    "Start Video"
                }
            }

            // Input control toggle
            button {
                style: if input_enabled() { "padding: 4px 12px; background: rgba(52,211,153,0.15); border: 1px solid rgba(52,211,153,0.3); border-radius: 6px; color: #34d399; cursor: pointer; font-size: 0.8rem; font-family: 'Inter', sans-serif; display: flex; align-items: center; gap: 6px;" } else { "padding: 4px 12px; background: rgba(255,255,255,0.05); border: 1px solid rgba(255,255,255,0.1); border-radius: 6px; color: #94a3b8; cursor: pointer; font-size: 0.8rem; font-family: 'Inter', sans-serif; display: flex; align-items: center; gap: 6px;" },
                onclick: move |_| {
                    input_enabled.set(!input_enabled());
                },
                span { style: "display: flex; align-items: center; justify-content: center; width: 14px; height: 14px;",
                    MousePointer2 {}
                }
                if input_enabled() {
                    "Control: ON"
                } else {
                    "Control: OFF"
                }
            }

            // Pointer Lock button
            if input_enabled() {
                button {
                    style: "padding: 4px 12px; background: rgba(120,113,108,0.20); border: 1px solid rgba(120,113,108,0.28); border-radius: 6px; color: #a8a29e; cursor: pointer; font-size: 0.8rem; font-family: 'Inter', sans-serif; display: flex; align-items: center; gap: 6px; transition: all 0.2s;",
                    title: "Locks the cursor and sends relative mouse movements (great for 3D games). Press ESC to unlock.",
                    onclick: move |_| {
                        let _ = document::eval("const c = document.getElementById('rd-canvas'); if (c) c.requestPointerLock();");
                    },
                    "⌖ Lock Pointer"
                }
            }

            div { style: "width: 1px; height: 24px; background: rgba(255,255,255,0.1); margin: 0 4px;" }

            AudioControls { hwid: hwid.clone() }
        }
    }
}
