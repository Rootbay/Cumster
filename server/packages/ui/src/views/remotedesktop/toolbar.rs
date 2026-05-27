use super::audio::AudioControls;
use crate::auth_state::AuthState;
use dioxus::prelude::*;
use lucide_dioxus::{MousePointer2, Keyboard, Monitor, Equal, Zap};
use shared::models::remotedesktop::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Preset {
    HighFidelity,
    Balanced,
    HighPerformance,
    Eco,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ToolbarPosition {
    Top,
    Left,
    Right,
    Bottom,
}

#[component]
pub fn Toolbar(
    hwid: String,
    is_connected: Signal<bool>,
    quality: Signal<u8>,
    target_fps: Signal<u8>,
    mut scale_factor: Signal<f32>,
    selected_monitor: Signal<u8>,
    monitors: Signal<Vec<MonitorInfo>>,
    mut mouse_input_enabled: Signal<bool>,
    mut keyboard_input_enabled: Signal<bool>,
) -> Element {
    let auth = use_context::<AuthState>();
    let hwid_clone = hwid.clone();
    let mut is_collapsed = use_signal(|| false);
    let mut show_display_dropdown = use_signal(|| false);
    let mut show_preset_dropdown = use_signal(|| false);
    let mut toolbar_position = use_signal(|| ToolbarPosition::Top);

    let current_preset = {
        let q = quality();
        let f = target_fps();
        let s = scale_factor();
        if q == 10 && f == 60 && s == 1.0 {
            Preset::HighFidelity
        } else if q == 23 && f == 30 && s == 0.75 {
            Preset::Balanced
        } else if q == 35 && f == 30 && s == 0.5 {
            Preset::HighPerformance
        } else if q == 51 && f == 15 && s == 0.5 {
            Preset::Eco
        } else {
            Preset::Balanced // Fallback
        }
    };

    let change_preset = {
        let hwid_clone = hwid_clone.clone();
        let auth = auth.clone();
        let mut is_connected_sig = is_connected;
        let selected_monitor_sig = selected_monitor;
        let monitors_sig = monitors;
        let mut quality_sig = quality;
        let mut fps_sig = target_fps;
        let mut scale_sig = scale_factor;
        move |new_preset: Preset| {
            let (new_quality, new_fps, new_scale) = match new_preset {
                Preset::HighFidelity => (10, 60, 1.0f32),
                Preset::Balanced => (23, 30, 0.75f32),
                Preset::HighPerformance => (35, 30, 0.5f32),
                Preset::Eco => (51, 15, 0.5f32),
            };

            let scale_changed = scale_sig() != new_scale;

            quality_sig.set(new_quality);
            fps_sig.set(new_fps);
            scale_sig.set(new_scale);

            let hwid = hwid_clone.clone();
            let auth = auth.clone();
            spawn(async move {
                let api_url = AuthState::api_url();
                if let Some(client) = auth.api_client() {
                    if scale_changed {
                        is_connected_sig.set(false);
                        let _ = client
                            .post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid))
                            .json(&RemoteDesktopAction::StopCapture)
                            .send()
                            .await;

                        let _ = document::eval("if (window.__rdCleanup) window.__rdCleanup();").await;
                        crate::sleep(std::time::Duration::from_millis(500)).await;

                        let mut target_w = 0;
                        let mut target_h = 0;
                        if let Some(m) = monitors_sig().iter().find(|m| m.id == selected_monitor_sig()) {
                            target_w = (m.width as f32 * new_scale) as u16;
                            target_h = (m.height as f32 * new_scale) as u16;
                        }

                        let action = RemoteDesktopAction::StartCapture {
                            fps: new_fps,
                            quality: new_quality,
                            width: target_w,
                            height: target_h,
                            monitor_index: selected_monitor_sig(),
                        };
                        if let Ok(resp) = client.post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid)).json(&action).send().await {
                            if resp.status().is_success() {
                                is_connected_sig.set(true);
                            }
                        }
                    } else {
                        let action = RemoteDesktopAction::SetParams {
                            fps: Some(new_fps),
                            quality: Some(new_quality),
                        };
                        let _ = client
                            .post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid))
                            .json(&action)
                            .send()
                            .await;
                    }
                }
            });
        }
    };

    use_effect(move || {
        let js = r#"
            (function() {
                // Wait for the DOM element to load
                setTimeout(() => {
                    let thumb = document.getElementById("toolbar-drag-thumb");
                    if (!thumb) {
                        console.error("[Toolbar] Drag thumb not found");
                        return;
                    }

                    let isDragging = false;
                    let hasDragged = false;
                    let startX, startY;

                    // Get container element
                    let container = document.getElementById("remote-desktop-container") || document.body;

                    // Create snap preview element
                    let preview = document.getElementById("toolbar-snap-preview");
                    if (!preview) {
                        preview = document.createElement("div");
                        preview.id = "toolbar-snap-preview";
                        preview.style.position = "absolute";
                        preview.style.background = "rgba(52,211,153,0.15)";
                        preview.style.border = "2px dashed #34d399";
                        preview.style.borderRadius = "8px";
                        preview.style.pointerEvents = "none";
                        preview.style.display = "none";
                        preview.style.zIndex = "999";
                        preview.style.transition = "all 0.15s ease";
                        container.appendChild(preview);
                    }

                    thumb.onmousedown = function(e) {
                        if (e.button !== 0) return; // Only left click
                        isDragging = true;
                        hasDragged = false;
                        startX = e.clientX;
                        startY = e.clientY;
                        thumb.style.cursor = "grabbing";
                        e.preventDefault();
                    };

                    window.onmousemove = function(e) {
                        if (!isDragging) return;
                        
                        let dx = e.clientX - startX;
                        let dy = e.clientY - startY;
                        if (Math.abs(dx) > 5 || Math.abs(dy) > 5) {
                            hasDragged = true;
                        }

                        let rect = container.getBoundingClientRect();
                        let distTop = e.clientY - rect.top;
                        let distBottom = rect.bottom - e.clientY;
                        let distLeft = e.clientX - rect.left;
                        let distRight = rect.right - e.clientX;

                        let minDist = Math.min(distTop, distBottom, distLeft, distRight);
                        
                        preview.style.display = "block";
                        if (minDist === distTop) {
                            preview.style.top = "0px";
                            preview.style.left = "0px";
                            preview.style.width = "100%";
                            preview.style.height = "60px";
                        } else if (minDist === distBottom) {
                            preview.style.top = (rect.height - 60) + "px";
                            preview.style.left = "0px";
                            preview.style.width = "100%";
                            preview.style.height = "60px";
                        } else if (minDist === distLeft) {
                            preview.style.top = "0px";
                            preview.style.left = "0px";
                            preview.style.width = "88px";
                            preview.style.height = "100%";
                        } else if (minDist === distRight) {
                            preview.style.top = "0px";
                            preview.style.left = (rect.width - 88) + "px";
                            preview.style.width = "88px";
                            preview.style.height = "100%";
                        }
                    };

                    window.onmouseup = function(e) {
                        if (!isDragging) return;
                        isDragging = false;
                        thumb.style.cursor = "pointer";
                        preview.style.display = "none";

                        let rect = container.getBoundingClientRect();
                        let distTop = e.clientY - rect.top;
                        let distBottom = rect.bottom - e.clientY;
                        let distLeft = e.clientX - rect.left;
                        let distRight = rect.right - e.clientX;

                        let minDist = Math.min(distTop, distBottom, distLeft, distRight);
                        let side = "top";
                        if (minDist === distTop) side = "top";
                        else if (minDist === distBottom) side = "bottom";
                        else if (minDist === distLeft) side = "left";
                        else if (minDist === distRight) side = "right";

                        // Send snapped side back to Dioxus!
                        dioxus.send(side);
                    };

                    // Silence accidental clicks on the thumb if we just dragged
                    thumb.onclick = function(e) {
                        if (hasDragged) {
                            e.stopPropagation();
                            e.preventDefault();
                            hasDragged = false;
                        }
                    };

                    // Close dropdowns when clicking outside
                    let clickListener = function(e) {
                        let dispBtn = document.getElementById("display-dropdown-btn");
                        let dispMenu = document.getElementById("display-dropdown-menu");
                        let presetBtn = document.getElementById("preset-dropdown-btn");
                        let presetMenu = document.getElementById("preset-dropdown-menu");

                        let insideDisp = (dispBtn && dispBtn.contains(e.target)) || (dispMenu && dispMenu.contains(e.target));
                        let insidePreset = (presetBtn && presetBtn.contains(e.target)) || (presetMenu && presetMenu.contains(e.target));

                        if (!insideDisp && !insidePreset) {
                            dioxus.send("close_toolbar_dropdowns");
                        }
                    };
                    window.addEventListener("mousedown", clickListener);
                    window.__toolbarMenuListener = clickListener;
                }, 100);
            })();
        "#;
        let mut ev = document::eval(js);
        spawn(async move {
            while let Ok(msg_val) = ev.recv::<serde_json::Value>().await {
                if let Some(side_str) = msg_val.as_str() {
                    match side_str {
                        "top" => toolbar_position.set(ToolbarPosition::Top),
                        "bottom" => toolbar_position.set(ToolbarPosition::Bottom),
                        "left" => toolbar_position.set(ToolbarPosition::Left),
                        "right" => toolbar_position.set(ToolbarPosition::Right),
                        "close_toolbar_dropdowns" => {
                            show_display_dropdown.set(false);
                            show_preset_dropdown.set(false);
                        }
                        _ => {}
                    }
                }
            }
        });
    });

    use_drop(move || {
        spawn(async move {
            let _ = document::eval("if (window.__toolbarMenuListener) { window.removeEventListener('mousedown', window.__toolbarMenuListener); window.__toolbarMenuListener = null; }").await;
        });
    });


    let wrapper_style = match toolbar_position() {
        ToolbarPosition::Top => "position: absolute; top: 0; left: 0; width: 100%; height: auto; display: flex; flex-direction: column; align-items: center; z-index: 999; transform: translate3d(0,0,0); pointer-events: none;",
        ToolbarPosition::Bottom => "position: absolute; bottom: 0; left: 0; width: 100%; height: auto; display: flex; flex-direction: column-reverse; align-items: center; z-index: 999; transform: translate3d(0,0,0); pointer-events: none;",
        ToolbarPosition::Left => "position: absolute; top: 0; left: 0; width: auto; height: 100%; display: flex; flex-direction: row; align-items: stretch; z-index: 999; transform: translate3d(0,0,0); pointer-events: none;",
        ToolbarPosition::Right => "position: absolute; top: 0; right: 0; width: auto; height: 100%; display: flex; flex-direction: row-reverse; align-items: stretch; z-index: 999; transform: translate3d(0,0,0); pointer-events: none;",
    };

    let toolbar_style = match toolbar_position() {
        ToolbarPosition::Top => {
            if is_collapsed() {
                "width: 100%; height: auto; max-width: 100%; max-height: 0px; display: flex; flex-direction: row; align-items: center; gap: 16px; padding: 0px 16px; opacity: 0; pointer-events: none; overflow: hidden; background: rgba(10,10,15,0.95); border-bottom: 0px solid transparent; border-top: none; border-left: none; border-right: none; transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);"
            } else {
                "width: 100%; height: auto; max-width: 100%; max-height: 60px; display: flex; flex-direction: row; align-items: center; gap: 16px; padding: 10px 16px; opacity: 1; pointer-events: auto; background: rgba(10,10,15,0.85); backdrop-filter: blur(8px); border-bottom: 1px solid rgba(255,255,255,0.08); border-top: none; border-left: none; border-right: none; transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);"
            }
        }
        ToolbarPosition::Bottom => {
            if is_collapsed() {
                "width: 100%; height: auto; max-width: 100%; max-height: 0px; display: flex; flex-direction: row; align-items: center; gap: 16px; padding: 0px 16px; opacity: 0; pointer-events: none; overflow: hidden; background: rgba(10,10,15,0.95); border-top: 0px solid transparent; border-bottom: none; border-left: none; border-right: none; transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);"
            } else {
                "width: 100%; height: auto; max-width: 100%; max-height: 60px; display: flex; flex-direction: row; align-items: center; gap: 16px; padding: 10px 16px; opacity: 1; pointer-events: auto; background: rgba(10,10,15,0.85); backdrop-filter: blur(8px); border-top: 1px solid rgba(255,255,255,0.08); border-bottom: none; border-left: none; border-right: none; transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);"
            }
        }
        ToolbarPosition::Left => {
            if is_collapsed() {
                "width: auto; height: 100%; max-width: 0px; max-height: 100%; display: flex; flex-direction: column; align-items: center; gap: 16px; padding: 16px 0px; opacity: 0; pointer-events: none; overflow: hidden; background: rgba(10,10,15,0.95); border-right: 0px solid transparent; border-left: none; border-top: none; border-bottom: none; transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);"
            } else {
                "width: auto; height: 100%; max-width: 88px; max-height: 100%; display: flex; flex-direction: column; align-items: center; gap: 16px; padding: 16px 6px; opacity: 1; pointer-events: auto; background: rgba(10,10,15,0.85); backdrop-filter: blur(8px); border-right: 1px solid rgba(255,255,255,0.08); border-left: none; border-top: none; border-bottom: none; transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);"
            }
        }
        ToolbarPosition::Right => {
            if is_collapsed() {
                "width: auto; height: 100%; max-width: 0px; max-height: 100%; display: flex; flex-direction: column; align-items: center; gap: 16px; padding: 16px 0px; opacity: 0; pointer-events: none; overflow: hidden; background: rgba(10,10,15,0.95); border-left: 0px solid transparent; border-right: none; border-top: none; border-bottom: none; transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);"
            } else {
                "width: auto; height: 100%; max-width: 88px; max-height: 100%; display: flex; flex-direction: column; align-items: center; gap: 16px; padding: 16px 6px; opacity: 1; pointer-events: auto; background: rgba(10,10,15,0.85); backdrop-filter: blur(8px); border-left: 1px solid rgba(255,255,255,0.08); border-right: none; border-top: none; border-bottom: none; transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);"
            }
        }
    };

    let thumb_style = match toolbar_position() {
        ToolbarPosition::Top => "width: 48px; height: 20px; border-radius: 0 0 8px 8px; border-top: none; pointer-events: auto; flex-shrink: 0; align-self: center;",
        ToolbarPosition::Bottom => "width: 48px; height: 20px; border-radius: 8px 8px 0 0; border-bottom: none; pointer-events: auto; flex-shrink: 0; align-self: center;",
        ToolbarPosition::Left => "width: 20px; height: 48px; border-radius: 0 8px 8px 0; border-left: none; pointer-events: auto; flex-shrink: 0; align-self: center;",
        ToolbarPosition::Right => "width: 20px; height: 48px; border-radius: 8px 0 0 8px; border-right: none; pointer-events: auto; flex-shrink: 0; align-self: center;",
    };

    let dropdown_style = match toolbar_position() {
        ToolbarPosition::Top => "position: absolute; top: 32px; left: 0; background: #1e293b; border: 1px solid rgba(255,255,255,0.1); border-radius: 6px; padding: 4px; display: flex; flex-direction: column; min-width: 220px; max-height: 240px; overflow-y: auto; z-index: 100;",
        ToolbarPosition::Bottom => "position: absolute; bottom: 32px; left: 0; background: #1e293b; border: 1px solid rgba(255,255,255,0.1); border-radius: 6px; padding: 4px; display: flex; flex-direction: column; min-width: 220px; max-height: 240px; overflow-y: auto; z-index: 100;",
        ToolbarPosition::Left => "position: absolute; left: 32px; top: 0; background: #1e293b; border: 1px solid rgba(255,255,255,0.1); border-radius: 6px; padding: 4px; display: flex; flex-direction: column; min-width: 220px; max-height: 240px; overflow-y: auto; z-index: 100;",
        ToolbarPosition::Right => "position: absolute; right: 32px; top: 0; background: #1e293b; border: 1px solid rgba(255,255,255,0.1); border-radius: 6px; padding: 4px; display: flex; flex-direction: column; min-width: 220px; max-height: 240px; overflow-y: auto; z-index: 100;",
    };



    rsx! {
        div {
            style: "{wrapper_style}",

            style {
                "
                .toolbar-thumb {{
                    background: rgba(10,10,15,0.8);
                    backdrop-filter: blur(4px);
                    border: 1px solid rgba(255,255,255,0.1);
                    display: flex;
                    align-items: center;
                    justify-content: center;
                    cursor: pointer;
                    transition: all 0.2s;
                }}
                .toolbar-thumb:hover {{
                    background: rgba(10,10,15,0.95);
                    border-color: rgba(255,255,255,0.25);
                }}
                .display-item {{
                    padding: 8px 12px;
                    background: transparent;
                    border: none;
                    border-left: 3px solid transparent;
                    color: #cbd5e1;
                    text-align: left;
                    cursor: pointer;
                    font-size: 0.8rem;
                    display: flex;
                    align-items: center;
                    justify-content: space-between;
                    transition: all 0.2s;
                    border-radius: 4px;
                    width: 100%;
                }}
                .display-item:hover {{
                    background: rgba(255,255,255,0.05);
                    color: #fff;
                }}
                .display-item.active {{
                    border-left: 3px solid #34d399;
                    background: rgba(255,255,255,0.05);
                    color: #fff;
                }}
                "
            }

            // Main Sliding Toolbar
            div {
                style: "{toolbar_style}",

                // Monitor dropdown button and popup
                div {
                    style: "position: relative; display: flex;",
                    button {
                        id: "display-dropdown-btn",
                        style: if show_display_dropdown() || is_connected() {
                            "padding: 4px 8px; background: rgba(52,211,153,0.15); border: 1px solid rgba(52,211,153,0.3); border-radius: 6px; color: #34d399; cursor: pointer; font-size: 0.8rem; font-family: 'Inter', sans-serif; display: flex; align-items: center; justify-content: center; flex-shrink: 0;"
                        } else {
                            "padding: 4px 8px; background: rgba(255,255,255,0.05); border: 1px solid rgba(255,255,255,0.1); border-radius: 6px; color: #94a3b8; cursor: pointer; font-size: 0.8rem; font-family: 'Inter', sans-serif; display: flex; align-items: center; justify-content: center; flex-shrink: 0;"
                        },
                        title: "Select Display",
                        onclick: move |_| {
                            show_display_dropdown.set(!show_display_dropdown());
                        },
                        span { style: "display: flex; align-items: center; justify-content: center; width: 14px; height: 14px;",
                            Monitor {}
                        }
                    }
                    if show_display_dropdown() {
                        div {
                            id: "display-dropdown-menu",
                            style: "{dropdown_style}",
                            if monitors().is_empty() {
                                button {
                                    class: if selected_monitor() == 0 { "display-item active" } else { "display-item" },
                                    onclick: {
                                        let hwid_clone = hwid_clone.clone();
                                        let mut is_connected_sig = is_connected;
                                        let mut selected_monitor_sig = selected_monitor;
                                        let mut show_dropdown_sig = show_display_dropdown;
                                        let is_active = selected_monitor() == 0 && is_connected();
                                        move |_| {
                                            show_dropdown_sig.set(false);
                                            selected_monitor_sig.set(0);
                                            is_connected_sig.set(false);
                                            let hwid = hwid_clone.clone();
                                            if is_active {
                                                spawn(async move {
                                                    let api_url = AuthState::api_url();
                                                    if let Some(client) = auth.api_client() {
                                                        let _ = client
                                                            .post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid))
                                                            .json(&RemoteDesktopAction::StopCapture)
                                                            .send()
                                                            .await;
                                                    }
                                                    let ns = "rd";
                                                    let _ = document::eval(&format!("if (window['__{}Cleanup']) window['__{}Cleanup']();", ns, ns)).await;
                                                });
                                            } else {
                                                spawn(async move {
                                                    let api_url = AuthState::api_url();
                                                    if let Some(client) = auth.api_client() {
                                                        let _ = client
                                                            .post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid))
                                                            .json(&RemoteDesktopAction::StopCapture)
                                                            .send()
                                                            .await;
                                                    }
                                                    let ns = "rd";
                                                    let _ = document::eval(&format!("if (window['__{}Cleanup']) window['__{}Cleanup']();", ns, ns)).await;
                                                    crate::sleep(std::time::Duration::from_millis(500)).await;
                                                    let api_url = AuthState::api_url();
                                                    if let Some(client) = auth.api_client() {
                                                        let target_w = 0;
                                                        let target_h = 0;
                                                        let action = RemoteDesktopAction::StartCapture {
                                                            fps: target_fps(),
                                                            quality: quality(),
                                                            width: target_w,
                                                            height: target_h,
                                                            monitor_index: 0,
                                                        };
                                                        if let Ok(resp) = client
                                                            .post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid))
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
                                    "Primary Display"
                                }
                            } else {
                                for (i, m) in monitors().into_iter().enumerate() {
                                    button {
                                        key: "{m.id}",
                                        class: if selected_monitor() == m.id { "display-item active" } else { "display-item" },
                                        onclick: {
                                            let hwid_clone = hwid_clone.clone();
                                            let mut is_connected_sig = is_connected;
                                            let mut selected_monitor_sig = selected_monitor;
                                            let mut show_dropdown_sig = show_display_dropdown;
                                            let idx = m.id;
                                            let is_active = selected_monitor() == idx && is_connected();
                                            move |_| {
                                                show_dropdown_sig.set(false);
                                                selected_monitor_sig.set(idx);
                                                is_connected_sig.set(false);
                                                let hwid = hwid_clone.clone();
                                                if is_active {
                                                    spawn(async move {
                                                        let api_url = AuthState::api_url();
                                                        if let Some(client) = auth.api_client() {
                                                            let _ = client
                                                                .post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid))
                                                                .json(&RemoteDesktopAction::StopCapture)
                                                                .send()
                                                                .await;
                                                        }
                                                        let ns = "rd";
                                                    let _ = document::eval(&format!("if (window['__{}Cleanup']) window['__{}Cleanup']();", ns, ns)).await;
                                                    });
                                                } else {
                                                    spawn(async move {
                                                        let api_url = AuthState::api_url();
                                                        if let Some(client) = auth.api_client() {
                                                            let _ = client
                                                                .post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid))
                                                                .json(&RemoteDesktopAction::StopCapture)
                                                                .send()
                                                                .await;
                                                        }
                                                        let ns = "rd";
                                                    let _ = document::eval(&format!("if (window['__{}Cleanup']) window['__{}Cleanup']();", ns, ns)).await;
                                                        crate::sleep(std::time::Duration::from_millis(500)).await;
                                                        let api_url = AuthState::api_url();
                                                        if let Some(client) = auth.api_client() {
                                                            let mut target_w = 0;
                                                            let mut target_h = 0;
                                                            if let Some(mon) = monitors().iter().find(|mon| mon.id == idx) {
                                                                target_w = (mon.width as f32 * scale_factor()) as u16;
                                                                target_h = (mon.height as f32 * scale_factor()) as u16;
                                                            }
                                                            let action = RemoteDesktopAction::StartCapture {
                                                                fps: target_fps(),
                                                                quality: quality(),
                                                                width: target_w,
                                                                height: target_h,
                                                                monitor_index: idx,
                                                            };
                                                            if let Ok(resp) = client
                                                                .post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid))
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
                                        span { "Display {i + 1}" }
                                        span { style: "font-size: 0.75rem; color: #64748b;", "({m.width}x{m.height})" }
                                    }
                                }
                            }
                        }
                    }
                }

                // Mouse control toggle
                button {
                    style: if mouse_input_enabled() { "padding: 4px 8px; background: rgba(52,211,153,0.15); border: 1px solid rgba(52,211,153,0.3); border-radius: 6px; color: #34d399; cursor: pointer; font-size: 0.8rem; font-family: 'Inter', sans-serif; display: flex; align-items: center; justify-content: center; flex-shrink: 0;" } else { "padding: 4px 8px; background: rgba(255,255,255,0.05); border: 1px solid rgba(255,255,255,0.1); border-radius: 6px; color: #94a3b8; cursor: pointer; font-size: 0.8rem; font-family: 'Inter', sans-serif; display: flex; align-items: center; justify-content: center; flex-shrink: 0;" },
                    title: if mouse_input_enabled() { "Disable Mouse Control" } else { "Enable Mouse Control" },
                    onclick: move |_| {
                        mouse_input_enabled.set(!mouse_input_enabled());
                    },
                    span { style: "display: flex; align-items: center; justify-content: center; width: 14px; height: 14px;",
                        MousePointer2 {}
                    }
                }

                // Keyboard control toggle
                button {
                    style: if keyboard_input_enabled() { "padding: 4px 8px; background: rgba(52,211,153,0.15); border: 1px solid rgba(52,211,153,0.3); border-radius: 6px; color: #34d399; cursor: pointer; font-size: 0.8rem; font-family: 'Inter', sans-serif; display: flex; align-items: center; justify-content: center; flex-shrink: 0;" } else { "padding: 4px 8px; background: rgba(255,255,255,0.05); border: 1px solid rgba(255,255,255,0.1); border-radius: 6px; color: #94a3b8; cursor: pointer; font-size: 0.8rem; font-family: 'Inter', sans-serif; display: flex; align-items: center; justify-content: center; flex-shrink: 0;" },
                    title: if keyboard_input_enabled() { "Disable Keyboard Control" } else { "Enable Keyboard Control" },
                    onclick: move |_| {
                        keyboard_input_enabled.set(!keyboard_input_enabled());
                    },
                    span { style: "display: flex; align-items: center; justify-content: center; width: 14px; height: 14px;",
                        Keyboard {}
                    }
                }

                // Spacer
                div { style: "flex: 1;" }

                // Performance Presets Custom Selector
                div {
                    style: "position: relative; display: flex; flex-shrink: 0;",
                    button {
                        id: "preset-dropdown-btn",
                        style: if show_preset_dropdown() {
                            "padding: 4px 10px; background: rgba(52,211,153,0.15); border: 1px solid rgba(52,211,153,0.3); border-radius: 6px; color: #34d399; cursor: pointer; font-size: 0.8rem; font-family: 'Inter', sans-serif; display: flex; align-items: center; gap: 6px; flex-shrink: 0;"
                        } else {
                            "padding: 4px 10px; background: rgba(255,255,255,0.05); border: 1px solid rgba(255,255,255,0.1); border-radius: 6px; color: #cbd5e1; cursor: pointer; font-size: 0.8rem; font-family: 'Inter', sans-serif; display: flex; align-items: center; gap: 6px; flex-shrink: 0;"
                        },
                        title: "Select Performance/Quality Preset",
                        onclick: move |_| {
                            show_preset_dropdown.set(!show_preset_dropdown());
                        },
                        span { style: "display: flex; align-items: center; justify-content: center; width: 14px; height: 14px;",
                            Zap {}
                        }
                        span {
                            style: if toolbar_position() == ToolbarPosition::Top || toolbar_position() == ToolbarPosition::Bottom {
                                "font-weight: 500;"
                            } else {
                                "display: none;"
                            },
                            match current_preset {
                                Preset::HighFidelity => "High Fidelity",
                                Preset::Balanced => "Balanced",
                                Preset::HighPerformance => "High Performance",
                                Preset::Eco => "Eco Speed",
                            }
                        }
                    }
                    if show_preset_dropdown() {
                        div {
                            id: "preset-dropdown-menu",
                            style: "{dropdown_style}",
                            
                            // Preset HighFidelity
                            button {
                                class: if current_preset == Preset::HighFidelity { "display-item active" } else { "display-item" },
                                onclick: {
                                    let mut show_sig = show_preset_dropdown;
                                    let mut change_preset_fn = change_preset.clone();
                                    move |_| {
                                        show_sig.set(false);
                                        change_preset_fn(Preset::HighFidelity);
                                    }
                                },
                                div { style: "display: flex; flex-direction: column; align-items: flex-start; gap: 2px;",
                                    span { style: "font-weight: 600; color: #fff;", "💎 High Fidelity" }
                                    span { style: "font-size: 0.7rem; color: #64748b;", "100% Quality • 60 FPS • Native" }
                                }
                            }
                            
                            // Preset Balanced
                            button {
                                class: if current_preset == Preset::Balanced { "display-item active" } else { "display-item" },
                                onclick: {
                                    let mut show_sig = show_preset_dropdown;
                                    let mut change_preset_fn = change_preset.clone();
                                    move |_| {
                                        show_sig.set(false);
                                        change_preset_fn(Preset::Balanced);
                                    }
                                },
                                div { style: "display: flex; flex-direction: column; align-items: flex-start; gap: 2px;",
                                    span { style: "font-weight: 600; color: #fff;", "⚡ Balanced" }
                                    span { style: "font-size: 0.7rem; color: #64748b;", "75% Scale • 30 FPS • Clean" }
                                }
                            }

                            // Preset HighPerformance
                            button {
                                class: if current_preset == Preset::HighPerformance { "display-item active" } else { "display-item" },
                                onclick: {
                                    let mut show_sig = show_preset_dropdown;
                                    let mut change_preset_fn = change_preset.clone();
                                    move |_| {
                                        show_sig.set(false);
                                        change_preset_fn(Preset::HighPerformance);
                                    }
                                },
                                div { style: "display: flex; flex-direction: column; align-items: flex-start; gap: 2px;",
                                    span { style: "font-weight: 600; color: #fff;", "🏎️ High Performance" }
                                    span { style: "font-size: 0.7rem; color: #64748b;", "50% Scale • 30 FPS • Ultra Fast" }
                                }
                            }

                            // Preset Eco
                            button {
                                class: if current_preset == Preset::Eco { "display-item active" } else { "display-item" },
                                onclick: {
                                    let mut show_sig = show_preset_dropdown;
                                    let mut change_preset_fn = change_preset.clone();
                                    move |_| {
                                        show_sig.set(false);
                                        change_preset_fn(Preset::Eco);
                                    }
                                },
                                div { style: "display: flex; flex-direction: column; align-items: flex-start; gap: 2px;",
                                    span { style: "font-weight: 600; color: #fff;", "📶 Eco Speed" }
                                    span { style: "font-size: 0.7rem; color: #64748b;", "50% Scale • 15 FPS • Low Bandwidth" }
                                }
                            }
                        }
                    }
                }

                div {
                    style: if toolbar_position() == ToolbarPosition::Top || toolbar_position() == ToolbarPosition::Bottom {
                        "width: 1px; height: 24px; background: rgba(255,255,255,0.1); margin: 0 4px;"
                    } else {
                        "height: 1px; width: 24px; background: rgba(255,255,255,0.1); margin: 4px 0;"
                    }
                }

                AudioControls { hwid: hwid.clone(), position: toolbar_position() }
            }

            // Toggle Thumb
            div {
                id: "toolbar-drag-thumb",
                class: "toolbar-thumb",
                style: "{thumb_style}",
                title: if is_collapsed() { "Expand Toolbar" } else { "Collapse Toolbar (Drag to snap to edges)" },
                onclick: move |_| {
                    is_collapsed.set(!is_collapsed());
                },
                span {
                    style: if toolbar_position() == ToolbarPosition::Top || toolbar_position() == ToolbarPosition::Bottom {
                        "display: flex; align-items: center; justify-content: center; width: 14px; height: 14px; color: rgba(255,255,255,0.6); transform: rotate(0deg);"
                    } else {
                        "display: flex; align-items: center; justify-content: center; width: 14px; height: 14px; color: rgba(255,255,255,0.6); transform: rotate(90deg);"
                    },
                    Equal { size: 14 }
                }
            }
        }
    }
}
