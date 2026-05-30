use super::audio::AudioControls;
use crate::auth_state::AuthState;
use crate::tab_state::TabState;
use dioxus::prelude::*;
use lucide_dioxus::{MousePointer2, Keyboard, Monitor, Zap, Cpu};
use shared::models::remotedesktop::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Preset {
    HighFidelity,
    Balanced,
    HighPerformance,
    Eco,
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
    mut preferred_backend: Signal<CaptureBackendPreference>,
    active_backend: Signal<String>,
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

    let hwid_clone = hwid.clone();
    let mut show_display_dropdown = use_signal(|| false);
    let mut show_preset_dropdown = use_signal(|| false);
    let mut show_backend_dropdown = use_signal(|| false);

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
        let preferred_backend_sig = preferred_backend;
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
                            preferred_backend: preferred_backend_sig(),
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
        spawn(async move {
            let js = r#"
                let clickListener = function(e) {
                    let dispBtn = document.getElementById("display-dropdown-btn");
                    let dispMenu = document.getElementById("display-dropdown-menu");
                    let presetBtn = document.getElementById("preset-dropdown-btn");
                    let presetMenu = document.getElementById("preset-dropdown-menu");
                    let backendBtn = document.getElementById("backend-dropdown-btn");
                    let backendMenu = document.getElementById("backend-dropdown-menu");
 
                    let insideDisp = (dispBtn && dispBtn.contains(e.target)) || (dispMenu && dispMenu.contains(e.target));
                    let insidePreset = (presetBtn && presetBtn.contains(e.target)) || (presetMenu && presetMenu.contains(e.target));
                    let insideBackend = (backendBtn && backendBtn.contains(e.target)) || (backendMenu && backendMenu.contains(e.target));
 
                    if (!insideDisp && !insidePreset && !insideBackend) {
                        dioxus.send("close_toolbar_dropdowns");
                    }
                };
                window.addEventListener("mousedown", clickListener);
                window.__toolbarMenuListener = clickListener;
            "#;
            let mut ev = document::eval(js);
            while let Ok(msg_val) = ev.recv::<serde_json::Value>().await {
                if let Some(msg_str) = msg_val.as_str() {
                    if msg_str == "close_toolbar_dropdowns" {
                        show_display_dropdown.set(false);
                        show_preset_dropdown.set(false);
                        show_backend_dropdown.set(false);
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

    rsx! {
        div {
            class: "flex items-center justify-between px-3 py-2 bg-[var(--surface-glass)] border-b border-[var(--border-subtle)]",
            
            style {
                "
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

            // Left side (Client ID/Host)
            div {
                class: "flex items-center gap-3",
                Monitor { size: 13, style: "color: var(--accent);" }
                span { class: "text-xs font-medium text-[var(--text-primary)]",
                    "{display_name}"
                }
            }

            // Right side (Controls)
            div {
                class: "flex items-center gap-2",
                
                // Monitor dropdown button
                div {
                    class: "relative flex items-center",
                    button {
                        id: "display-dropdown-btn",
                        class: if show_display_dropdown() || is_connected() {
                            "flex items-center justify-center w-6 h-6 rounded transition-colors text-[var(--accent)]"
                        } else {
                            "flex items-center justify-center w-6 h-6 rounded transition-colors text-[var(--text-secondary)]"
                        },
                        title: "Select Display",
                        onclick: move |_| {
                            show_display_dropdown.set(!show_display_dropdown());
                        },
                        Monitor { size: 13 }
                    }
                    if show_display_dropdown() {
                        div {
                            id: "display-dropdown-menu",
                            class: "absolute top-8 left-0 bg-[#1e293b] border border-white/10 rounded-md p-1 flex flex-col min-w-[220px] max-h-[240px] overflow-y-auto z-[100]",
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
                                                            preferred_backend: preferred_backend(),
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
                                                                preferred_backend: preferred_backend(),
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

                // Presets Dropdown
                div {
                    class: "relative flex items-center",
                    button {
                        id: "preset-dropdown-btn",
                        class: if show_preset_dropdown() {
                            "flex items-center justify-center w-6 h-6 rounded transition-colors text-[var(--accent)]"
                        } else {
                            "flex items-center justify-center w-6 h-6 rounded transition-colors text-[var(--text-secondary)]"
                        },
                        title: "Select Performance/Quality Preset",
                        onclick: move |_| {
                            show_preset_dropdown.set(!show_preset_dropdown());
                        },
                        Zap { size: 13 }
                    }
                    if show_preset_dropdown() {
                        div {
                            id: "preset-dropdown-menu",
                            class: "absolute top-8 left-0 bg-[#1e293b] border border-white/10 rounded-md p-1 flex flex-col min-w-[220px] max-h-[240px] overflow-y-auto z-[100]",
                            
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
                                div { class: "flex flex-col items-start gap-0.5",
                                    span { class: "font-semibold text-white", "💎 High Fidelity" }
                                    span { class: "text-[0.7rem] text-[#64748b]", "100% Quality • 60 FPS • Native" }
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
                                div { class: "flex flex-col items-start gap-0.5",
                                    span { class: "font-semibold text-white", "⚡ Balanced" }
                                    span { class: "text-[0.7rem] text-[#64748b]", "75% Scale • 30 FPS • Clean" }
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
                                div { class: "flex flex-col items-start gap-0.5",
                                    span { class: "font-semibold text-white", "🏎️ High Performance" }
                                    span { class: "text-[0.7rem] text-[#64748b]", "50% Scale • 30 FPS • Ultra Fast" }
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
                                div { class: "flex flex-col items-start gap-0.5",
                                    span { class: "font-semibold text-white", "📶 Eco Speed" }
                                    span { class: "text-[0.7rem] text-[#64748b]", "50% Scale • 15 FPS • Low Bandwidth" }
                                }
                            }
                        }
                    }
                }
 
                // Backend Selection Dropdown
                div {
                    class: "relative flex items-center",
                    button {
                        id: "backend-dropdown-btn",
                        class: if show_backend_dropdown() {
                            "flex items-center justify-center w-6 h-6 rounded transition-colors text-[var(--accent)]"
                        } else {
                            "flex items-center justify-center w-6 h-6 rounded transition-colors text-[var(--text-secondary)]"
                        },
                        title: "Select Capture Backend",
                        onclick: move |_| {
                            show_backend_dropdown.set(!show_backend_dropdown());
                        },
                        Cpu { size: 13 }
                    }
                    if show_backend_dropdown() {
                        div {
                            id: "backend-dropdown-menu",
                            class: "absolute top-8 left-0 bg-[#1e293b] border border-white/10 rounded-md p-1 flex flex-col min-w-[240px] max-h-[240px] overflow-y-auto z-[100]",
                            
                            // Auto Selection
                            button {
                                class: if preferred_backend() == CaptureBackendPreference::Auto { "display-item active" } else { "display-item" },
                                onclick: {
                                    let hwid_clone = hwid_clone.clone();
                                    let mut show_sig = show_backend_dropdown;
                                    let mut pref_sig = preferred_backend;
                                    let mut is_connected_sig = is_connected;
                                    let mon_sig = selected_monitor;
                                    let monitors_sig = monitors;
                                    let scale_sig = scale_factor;
                                    move |_| {
                                        show_sig.set(false);
                                        pref_sig.set(CaptureBackendPreference::Auto);
                                        
                                        // Re-trigger StartCapture
                                        is_connected_sig.set(false);
                                        let hwid = hwid_clone.clone();
                                        spawn(async move {
                                            let api_url = AuthState::api_url();
                                            if let Some(client) = auth.api_client() {
                                                let _ = client
                                                    .post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid))
                                                    .json(&RemoteDesktopAction::StopCapture)
                                                    .send()
                                                    .await;
                                                let ns = "rd";
                                                let _ = document::eval(&format!("if (window['__{}Cleanup']) window['__{}Cleanup']();", ns, ns)).await;
                                                crate::sleep(std::time::Duration::from_millis(500)).await;
                                                
                                                let mut target_w = 0;
                                                let mut target_h = 0;
                                                if let Some(m) = monitors_sig().iter().find(|m| m.id == mon_sig()) {
                                                    target_w = (m.width as f32 * scale_sig()) as u16;
                                                    target_h = (m.height as f32 * scale_sig()) as u16;
                                                }
                                                
                                                let action = RemoteDesktopAction::StartCapture {
                                                    fps: target_fps(),
                                                    quality: quality(),
                                                    width: target_w,
                                                    height: target_h,
                                                    monitor_index: mon_sig(),
                                                    preferred_backend: CaptureBackendPreference::Auto,
                                                };
                                                if let Ok(resp) = client.post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid)).json(&action).send().await {
                                                    if resp.status().is_success() {
                                                        is_connected_sig.set(true);
                                                     }
                                                 }
                                             }
                                         });
                                     }
                                 },
                                 div { class: "flex flex-col items-start gap-0.5",
                                     span { class: "font-semibold text-white", "🧠 Auto-Select" }
                                     span { class: "text-[0.7rem] text-[#64748b]", "DXGI Preferred • GDI Fallback" }
                                 }
                             }
                             
                             // DXGI selection
                             button {
                                 class: if preferred_backend() == CaptureBackendPreference::Dxgi { "display-item active" } else { "display-item" },
                                 // Disable DXGI if currently reported active backend is GDI AND GDI was forced due to failure
                                 disabled: active_backend() == "GDI" && preferred_backend() == CaptureBackendPreference::Dxgi,
                                 onclick: {
                                     let hwid_clone = hwid_clone.clone();
                                     let mut show_sig = show_backend_dropdown;
                                     let mut pref_sig = preferred_backend;
                                     let mut is_connected_sig = is_connected;
                                     let mon_sig = selected_monitor;
                                     let monitors_sig = monitors;
                                     let scale_sig = scale_factor;
                                     move |_| {
                                         show_sig.set(false);
                                         pref_sig.set(CaptureBackendPreference::Dxgi);
                                         
                                         // Re-trigger StartCapture
                                         is_connected_sig.set(false);
                                         let hwid = hwid_clone.clone();
                                         spawn(async move {
                                             let api_url = AuthState::api_url();
                                             if let Some(client) = auth.api_client() {
                                                 let _ = client
                                                     .post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid))
                                                     .json(&RemoteDesktopAction::StopCapture)
                                                     .send()
                                                     .await;
                                                 let ns = "rd";
                                                 let _ = document::eval(&format!("if (window['__{}Cleanup']) window['__{}Cleanup']();", ns, ns)).await;
                                                 crate::sleep(std::time::Duration::from_millis(500)).await;
                                                 
                                                 let mut target_w = 0;
                                                 let mut target_h = 0;
                                                 if let Some(m) = monitors_sig().iter().find(|m| m.id == mon_sig()) {
                                                     target_w = (m.width as f32 * scale_sig()) as u16;
                                                     target_h = (m.height as f32 * scale_sig()) as u16;
                                                 }
                                                 
                                                 let action = RemoteDesktopAction::StartCapture {
                                                     fps: target_fps(),
                                                     quality: quality(),
                                                     width: target_w,
                                                     height: target_h,
                                                     monitor_index: mon_sig(),
                                                     preferred_backend: CaptureBackendPreference::Dxgi,
                                                 };
                                                 if let Ok(resp) = client.post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid)).json(&action).send().await {
                                                     if resp.status().is_success() {
                                                         is_connected_sig.set(true);
                                                     }
                                                 }
                                             }
                                         });
                                     }
                                 },
                                 div { class: "flex flex-col items-start gap-0.5",
                                     span { class: "font-semibold text-white", "⚡ Force DXGI" }
                                     span { class: "text-[0.7rem] text-[#64748b]", "GPU-Accelerated • 60+ FPS" }
                                 }
                             }
                             
                             // GDI selection
                             button {
                                 class: if preferred_backend() == CaptureBackendPreference::Gdi { "display-item active" } else { "display-item" },
                                 onclick: {
                                     let hwid_clone = hwid_clone.clone();
                                     let mut show_sig = show_backend_dropdown;
                                     let mut pref_sig = preferred_backend;
                                     let mut is_connected_sig = is_connected;
                                     let mon_sig = selected_monitor;
                                     let monitors_sig = monitors;
                                     let scale_sig = scale_factor;
                                     move |_| {
                                         show_sig.set(false);
                                         pref_sig.set(CaptureBackendPreference::Gdi);
                                         
                                         // Re-trigger StartCapture
                                         is_connected_sig.set(false);
                                         let hwid = hwid_clone.clone();
                                         spawn(async move {
                                             let api_url = AuthState::api_url();
                                             if let Some(client) = auth.api_client() {
                                                 let _ = client
                                                     .post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid))
                                                     .json(&RemoteDesktopAction::StopCapture)
                                                     .send()
                                                     .await;
                                                 let ns = "rd";
                                                 let _ = document::eval(&format!("if (window['__{}Cleanup']) window['__{}Cleanup']();", ns, ns)).await;
                                                 crate::sleep(std::time::Duration::from_millis(500)).await;
                                                 
                                                 let mut target_w = 0;
                                                 let mut target_h = 0;
                                                 if let Some(m) = monitors_sig().iter().find(|m| m.id == mon_sig()) {
                                                     target_w = (m.width as f32 * scale_sig()) as u16;
                                                     target_h = (m.height as f32 * scale_sig()) as u16;
                                                 }
                                                 
                                                 let action = RemoteDesktopAction::StartCapture {
                                                     fps: target_fps(),
                                                     quality: quality(),
                                                     width: target_w,
                                                     height: target_h,
                                                     monitor_index: mon_sig(),
                                                     preferred_backend: CaptureBackendPreference::Gdi,
                                                 };
                                                 if let Ok(resp) = client.post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid)).json(&action).send().await {
                                                     if resp.status().is_success() {
                                                         is_connected_sig.set(true);
                                                     }
                                                 }
                                             }
                                         });
                                     }
                                 },
                                 div { class: "flex flex-col items-start gap-0.5",
                                     span { class: "font-semibold text-white", "🖥️ Force GDI" }
                                     span { class: "text-[0.7rem] text-[#64748b]", "Double-Buffered CPU Fallback" }
                                 }
                             }
                         }
                     }
                 }

                div { class: "w-[1px] h-3.5 mx-1 bg-[var(--border-subtle)]" }

                // Mouse Control Toggle
                button {
                    class: if mouse_input_enabled() {
                        "flex items-center justify-center w-6 h-6 rounded transition-colors text-[var(--accent)]"
                    } else {
                        "flex items-center justify-center w-6 h-6 rounded transition-colors text-[var(--text-secondary)]"
                    },
                    title: if mouse_input_enabled() { "Disable Mouse Control" } else { "Enable Mouse Control" },
                    onclick: move |_| {
                        mouse_input_enabled.set(!mouse_input_enabled());
                    },
                    MousePointer2 { size: 13 }
                }

                // Keyboard Control Toggle
                button {
                    class: if keyboard_input_enabled() {
                        "flex items-center justify-center w-6 h-6 rounded transition-colors text-[var(--accent)]"
                    } else {
                        "flex items-center justify-center w-6 h-6 rounded transition-colors text-[var(--text-secondary)]"
                    },
                    title: if keyboard_input_enabled() { "Disable Keyboard Control" } else { "Enable Keyboard Control" },
                    onclick: move |_| {
                        keyboard_input_enabled.set(!keyboard_input_enabled());
                    },
                    Keyboard { size: 13 }
                }

                div { class: "w-[1px] h-3.5 mx-1 bg-[var(--border-subtle)]" }

                AudioControls { hwid: hwid.clone() }
            }
        }
    }
}
