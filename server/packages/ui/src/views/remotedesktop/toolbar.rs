use super::audio::AudioControls;
use crate::auth_state::AuthState;
use crate::tab_state::TabState;
use crate::components::{Dropdown, DropdownOption};
use dioxus::prelude::*;
use lucide_dioxus::{MousePointer2, Keyboard, Monitor, Zap, Cpu, ChevronDown};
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
        let hwid_clone = hwid.clone();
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

    // Restart capture helper
    let restart_capture = {
        let hwid_clone = hwid.clone();
        let auth = auth.clone();
        let mut is_connected_sig = is_connected;
        let selected_monitor_sig = selected_monitor;
        let monitors_sig = monitors;
        let scale_sig = scale_factor;
        let preferred_backend_sig = preferred_backend;
        let fps_sig = target_fps;
        let quality_sig = quality;

        move || {
            is_connected_sig.set(false);
            let hwid = hwid_clone.clone();
            let auth = auth.clone();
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
                    let mon_idx = selected_monitor_sig();
                    if let Some(m) = monitors_sig().iter().find(|m| m.id == mon_idx) {
                        target_w = (m.width as f32 * scale_sig()) as u16;
                        target_h = (m.height as f32 * scale_sig()) as u16;
                    }
                    
                    let action = RemoteDesktopAction::StartCapture {
                        fps: fps_sig(),
                        quality: quality_sig(),
                        width: target_w,
                        height: target_h,
                        monitor_index: mon_idx,
                        preferred_backend: preferred_backend_sig(),
                    };
                    if let Ok(resp) = client.post(format!("{}/api/clients/{}/remote-desktop", api_url, hwid)).json(&action).send().await {
                        if resp.status().is_success() {
                            is_connected_sig.set(true);
                        }
                    }
                }
            });
        }
    };

    let display_options: Vec<DropdownOption> = if monitors().is_empty() {
        vec![DropdownOption::new("0", "Primary Display")]
    } else {
        monitors().into_iter().enumerate().map(|(i, m)| {
            DropdownOption::new(m.id.to_string(), format!("Display {}", i + 1))
                .with_description(format!("{}x{}", m.width, m.height))
        }).collect()
    };

    let preset_options = vec![
        DropdownOption::new("HighFidelity", "High Fidelity").with_description("100% Quality • 60 FPS • Native"),
        DropdownOption::new("Balanced", "Balanced").with_description("75% Scale • 30 FPS • Clean"),
        DropdownOption::new("HighPerformance", "Performance").with_description("50% Scale • 30 FPS • Fast"),
        DropdownOption::new("Eco", "Low Bandwidth").with_description("50% Scale • 15 FPS • Minimum"),
    ];

    let backend_options = vec![
        DropdownOption::new("Auto", "Auto").with_description("DXGI Preferred • GDI Fallback"),
        DropdownOption::new("Dxgi", "Hardware (DXGI)").with_description("GPU-Accelerated • 60+ FPS"),
        DropdownOption::new("Gdi", "Software (GDI)").with_description("Double-Buffered CPU Fallback"),
    ];

    rsx! {
        div {
            class: "flex items-center justify-between px-3 py-2 bg-[var(--surface-glass)] border-b border-[var(--border-subtle)]",
            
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
                
                // Display Dropdown
                Dropdown {
                    options: display_options,
                    selected_id: selected_monitor().to_string(),
                    button_class: "flex items-center justify-center h-6 px-1.5 rounded transition-colors text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]".to_string(),
                    custom_button_content: rsx! { 
                        div { class: "flex items-center gap-1",
                            Monitor { size: 13 }
                            ChevronDown { size: 12, class: "opacity-60" }
                        }
                    },
                    menu_width: "220px".to_string(),
                    on_select: {
                        let mut selected_monitor_sig = selected_monitor;
                        let mut restart_capture = restart_capture.clone();
                        move |id: String| {
                            let idx = id.parse::<u8>().unwrap_or(0);
                            if selected_monitor_sig() != idx {
                                selected_monitor_sig.set(idx);
                                restart_capture();
                            }
                        }
                    }
                }

                // Preset Dropdown
                Dropdown {
                    options: preset_options,
                    selected_id: format!("{:?}", current_preset),
                    button_class: "flex items-center justify-center h-6 px-1.5 rounded transition-colors text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]".to_string(),
                    custom_button_content: rsx! { 
                        div { class: "flex items-center gap-1",
                            Zap { size: 13 }
                            ChevronDown { size: 12, class: "opacity-60" }
                        }
                    },
                    menu_width: "220px".to_string(),
                    on_select: {
                        let mut change_preset = change_preset.clone();
                        move |id: String| {
                            let preset = match id.as_str() {
                                "HighFidelity" => Preset::HighFidelity,
                                "Balanced" => Preset::Balanced,
                                "HighPerformance" => Preset::HighPerformance,
                                "Eco" => Preset::Eco,
                                _ => Preset::Balanced,
                            };
                            if current_preset != preset {
                                change_preset(preset);
                            }
                        }
                    }
                }

                // Backend Dropdown
                Dropdown {
                    options: backend_options,
                    selected_id: match preferred_backend() {
                        CaptureBackendPreference::Auto => "Auto",
                        CaptureBackendPreference::Dxgi => "Dxgi",
                        CaptureBackendPreference::Gdi => "Gdi",
                    }.to_string(),
                    button_class: "flex items-center justify-center h-6 px-1.5 rounded transition-colors text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]".to_string(),
                    custom_button_content: rsx! { 
                        div { class: "flex items-center gap-1",
                            Cpu { size: 13 }
                            ChevronDown { size: 12, class: "opacity-60" }
                        }
                    },
                    menu_width: "240px".to_string(),
                    on_select: {
                        let mut preferred_backend_sig = preferred_backend;
                        let mut restart_capture = restart_capture.clone();
                        move |id: String| {
                            let backend = match id.as_str() {
                                "Auto" => CaptureBackendPreference::Auto,
                                "Dxgi" => CaptureBackendPreference::Dxgi,
                                "Gdi" => CaptureBackendPreference::Gdi,
                                _ => CaptureBackendPreference::Auto,
                            };
                            if preferred_backend_sig() != backend {
                                preferred_backend_sig.set(backend);
                                restart_capture();
                            }
                        }
                    }
                }

                div { class: "w-[1px] h-3.5 mx-1 bg-[var(--border-subtle)]" }

                // Mouse Control Toggle
                button {
                    class: if mouse_input_enabled() {
                        "flex items-center justify-center w-6 h-6 rounded transition-colors text-[var(--accent)] bg-[var(--surface-hover)]"
                    } else {
                        "flex items-center justify-center w-6 h-6 rounded transition-colors text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--text-primary)]"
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
                        "flex items-center justify-center w-6 h-6 rounded transition-colors text-[var(--accent)] bg-[var(--surface-hover)]"
                    } else {
                        "flex items-center justify-center w-6 h-6 rounded transition-colors text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--text-primary)]"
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
