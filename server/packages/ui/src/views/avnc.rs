use crate::auth_state::AuthState;
use crate::tab_state::TabState;
use crate::components::{VideoCanvas, Dropdown, DropdownOption};
use dioxus::prelude::*;
use shared::models::remotedesktop::*;
use shared::models::client::ClientInfo;
use lucide_dioxus::{
    Activity, Play, Square, RefreshCcw, Terminal, Keyboard, MousePointer2,
    AppWindow, MessageSquare, Monitor, Zap, ChevronDown, Globe, Shield, FileText,
    Flame, Gamepad2
};

fn get_preset_path(preset: &str) -> &'static str {
    match preset {
        "chrome" => "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe",
        "edge" => "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe",
        "brave" => "C:\\Program Files\\BraveSoftware\\Brave-Browser\\Application\\brave.exe",
        "firefox" => "C:\\Program Files\\Mozilla Firefox\\firefox.exe",
        "discord" => "%LOCALAPPDATA%\\Discord\\Update.exe --processStart Discord.exe",
        "steam" => "C:\\Program Files (x86)\\Steam\\steam.exe",
        "notepad" => "C:\\Windows\\System32\\notepad.exe",
        "cmd" => "C:\\Windows\\System32\\cmd.exe",
        "powershell" => "C:\\Windows\\System32\\WindowsPowerShell\\v1.0\\powershell.exe",
        _ => "",
    }
}

fn is_program_installed(client_info: Option<&ClientInfo>, program_id: &str) -> bool {
    if let Some(info) = client_info {
        if let Some(ref installed) = info.installed_programs {
            return installed.contains(&program_id.to_string());
        }
    }
    true // Fallback to true if client_info or installed_programs is None (e.g. older client, macOS, or not loaded yet)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Preset {
    HighFidelity,
    Balanced,
    HighPerformance,
    Eco,
}

#[component]
pub fn Avnc(hwid: String) -> Element {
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
    let mut canvas_initialized = use_signal(|| false);
    let mut is_loading = use_signal(|| false);
    let mut error_msg = use_signal(|| None::<String>);
    let mut client_info = use_signal(|| None::<ClientInfo>);

    // Configuration states
    let mut app_path = use_signal(|| "".to_string());
    let mut selected_res = use_signal(|| "1280x720".to_string());
    let quality = use_signal(|| 23u8);
    let target_fps = use_signal(|| 30u8);

    // Diagnostics / Live states
    let mut fps_display = use_signal(|| 0u32);
    let mut frame_count = use_signal(|| 0u64);
    let mut mouse_input_enabled = use_signal(|| true);
    let mut keyboard_input_enabled = use_signal(|| true);
    let mut js_error = use_signal(String::new);
    let mut canvas_rect = use_signal(|| (0.0_f32, 0.0_f32, 1.0_f32, 1.0_f32, 1.0_f32, 1.0_f32, false));

    // Persist and load from localStorage
    let hwid_load = hwid.clone();
    use_effect(move || {
        let hwid = hwid_load.clone();
        spawn(async move {
            let key_app = format!("avnc_last_app_{}", hwid);
            let key_res = format!("avnc_last_res_{}", hwid);
            
            let saved_app = if let Ok(val) = document::eval(&format!("return localStorage.getItem('{}') || '';", key_app)).await {
                val.as_str().unwrap_or("").to_string()
            } else {
                "".to_string()
            };
            
            let saved_res = if let Ok(val) = document::eval(&format!("return localStorage.getItem('{}') || '1280x720';", key_res)).await {
                val.as_str().unwrap_or("1280x720").to_string()
            } else {
                "1280x720".to_string()
            };

            if !saved_res.is_empty() {
                selected_res.set(saved_res.clone());
            }

            // Fetch the client default browser first
            let api_url = AuthState::api_url();
            let mut matched_client: Option<ClientInfo> = None;
            if let Some(client) = auth.api_client() {
                if let Ok(resp) = client.get(format!("{}/api/clients", api_url)).send().await {
                    if let Ok(list) = resp.json::<Vec<ClientInfo>>().await {
                        if let Some(c) = list.into_iter().find(|c| c.hwid == hwid) {
                            matched_client = Some(c.clone());
                            client_info.set(Some(c));
                        }
                    }
                }
            }

            if !saved_app.trim().is_empty() {
                app_path.set(saved_app.clone());
            } else {
                // If there's no saved app, use the default browser of the client!
                let mut default_path = "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe".to_string(); // fallback
                if let Some(ref c) = matched_client {
                    if let Some(ref db) = c.default_browser {
                        let path = get_preset_path(db);
                        if !path.is_empty() {
                            default_path = path.to_string();
                        } else {
                            if let Some(ref inst) = c.installed_programs {
                                for &p in &["chrome", "edge", "brave", "firefox"] {
                                    if inst.contains(&p.to_string()) {
                                        default_path = get_preset_path(p).to_string();
                                        break;
                                    }
                                }
                            }
                        }
                    } else {
                        if let Some(ref inst) = c.installed_programs {
                            for &p in &["chrome", "edge", "brave", "firefox"] {
                                if inst.contains(&p.to_string()) {
                                    default_path = get_preset_path(p).to_string();
                                    break;
                                }
                            }
                        }
                    }
                }
                app_path.set(default_path);
            }
        });
    });

    // Synchronize mouse/keyboard signals with javascript globals in video_canvas.rs
    let _ = use_effect(move || {
        let m = mouse_input_enabled();
        let k = keyboard_input_enabled();
        spawn(async move {
            let _ = document::eval(&format!(
                "window.__avncMouseInputEnabled = {}; \
                 window.__avncKeyboardInputEnabled = {};",
                m, k
            )).await;
        });
    });

    // Diagnostics polling loop while connected
    let hwid_diag = hwid.clone();
    let auth_diag = auth.clone();
    use_future(move || {
        let hwid = hwid_diag.clone();
        let auth = auth_diag.clone();
        async move {
            loop {
                crate::sleep(std::time::Duration::from_secs(1)).await;
                if !is_connected() {
                    continue;
                }

                let diag_js = r#"return JSON.stringify({
                    fc: window.__avncFrameCount || 0,
                    mc: window.__avncWS_MsgCount || 0,
                    st: window.__avncDecoder ? window.__avncDecoder.state : 'null',
                    err: window.__avncError || '',
                    fps: window.__avncGetFps ? window.__avncGetFps() : 0,
                    lag: (function(){ let l=window.__avncLagCount||0; window.__avncLagCount=0; return l; })(),
                    drop: (function(){ let d=window.__avncDropCount||0; window.__avncDropCount=0; return d; })(),
                    stable: window.__avncStableSeconds = (window.__avncStableSeconds || 0) + 1,
                    rect: (function() {
                        const c = document.getElementById('avnc-canvas');
                        if (!c) return null;
                        const r = c.getBoundingClientRect();
                        return {x: r.x + window.scrollX, y: r.y + window.scrollY, width: r.width, height: r.height, vw: c.width || 1, vh: c.height || 1, locked: document.pointerLockElement === c};
                    })()
                });"#;

                if let Ok(val) = document::eval(diag_js).await {
                    if let Some(json_str) = val.as_str() {
                        if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(json_str) {
                            let fc = parsed.get("fc").and_then(|v| v.as_u64()).unwrap_or(0);
                            let mc = parsed.get("mc").and_then(|v| v.as_u64()).unwrap_or(0);
                            let st = parsed.get("st").and_then(|v| v.as_str()).unwrap_or("null");
                            let err = parsed.get("err").and_then(|v| v.as_str()).unwrap_or("");
                            let fps = parsed.get("fps").and_then(|v| v.as_u64()).unwrap_or(0);

                            frame_count.set(fc);
                            fps_display.set(fps as u32);

                            let err_text = if !err.is_empty() {
                                format!(" | Err: {}", err)
                            } else {
                                String::new()
                            };
                            js_error.set(format!("WS msgs: {} | Decoder: {}{}", mc, st, err_text));

                            if let Some(rect) = parsed.get("rect") {
                                let rx = rect.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                                let ry = rect.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                                let rw = rect.get("width").and_then(|v| v.as_f64()).unwrap_or(1.0).max(1.0) as f32;
                                let rh = rect.get("height").and_then(|v| v.as_f64()).unwrap_or(1.0).max(1.0) as f32;
                                let vw = rect.get("vw").and_then(|v| v.as_f64()).unwrap_or(1.0).max(1.0) as f32;
                                let vh = rect.get("vh").and_then(|v| v.as_f64()).unwrap_or(1.0).max(1.0) as f32;
                                let is_locked = rect.get("locked").and_then(|v| v.as_bool()).unwrap_or(false);
                                canvas_rect.set((rx, ry, rw, rh, vw, vh, is_locked));
                            }

                            let lag = parsed.get("lag").and_then(|v| v.as_u64()).unwrap_or(0);
                            let drop = parsed.get("drop").and_then(|v| v.as_u64()).unwrap_or(0);
                            if lag > 0 || drop > 5 {
                                let _ = document::eval("window.__avncStableSeconds = 0").await;
                                let api_url = AuthState::api_url();
                                let hwid_req = hwid.clone();
                                if let Some(client) = auth.api_client() {
                                    let _ = client
                                        .post(format!("{}/api/clients/{}/avnc", api_url, hwid_req))
                                        .json(&RemoteDesktopAction::RequestKeyframe)
                                        .send()
                                        .await;
                                }
                            }
                        }
                    }
                }
            }
        }
    });

    let start_avnc = {
        let hwid = hwid.clone();
        let auth = auth.clone();
        move |_| {
            let hwid = hwid.clone();
            let auth = auth.clone();
            is_loading.set(true);
            error_msg.set(None);
            spawn(async move {
                let api_url = AuthState::api_url();
                
                let res_str = selected_res();
                let mut w = 1280;
                let mut h = 720;
                if let Some((w_s, h_s)) = res_str.split_once('x') {
                    if let (Ok(parsed_w), Ok(parsed_h)) = (w_s.parse::<u16>(), h_s.parse::<u16>()) {
                        w = parsed_w;
                        h = parsed_h;
                    }
                }

                if let Some(client) = auth.api_client() {
                    let action = RemoteDesktopAction::StartAvnc {
                        fps: target_fps(),
                        quality: quality(),
                        width: w,
                        height: h,
                        app_path: app_path(),
                        window_title: String::new(),
                    };

                    match client
                        .post(format!("{}/api/clients/{}/avnc", api_url, hwid))
                        .json(&action)
                        .send()
                        .await
                    {
                        Ok(resp) if resp.status().is_success() => {
                            // Persist choice to localStorage
                            let key_app = format!("avnc_last_app_{}", hwid);
                            let key_res = format!("avnc_last_res_{}", hwid);
                            let _ = document::eval(&format!("localStorage.setItem('{}', '{}');", key_app, app_path().replace("\\", "\\\\"))).await;
                            let _ = document::eval(&format!("localStorage.setItem('{}', '{}');", key_res, selected_res())).await;

                            crate::sleep(std::time::Duration::from_millis(500)).await;
                            is_connected.set(true);
                            is_loading.set(false);
                        }
                        Ok(resp) => {
                            error_msg.set(Some(format!("Launch failed: HTTP {}", resp.status())));
                            is_loading.set(false);
                        }
                        Err(e) => {
                            error_msg.set(Some(format!("Network error: {}", e)));
                            is_loading.set(false);
                        }
                    }
                } else {
                    is_loading.set(false);
                }
            });
        }
    };

    let stop_avnc = {
        let hwid = hwid.clone();
        let auth = auth.clone();
        move |_| {
            let hwid = hwid.clone();
            let auth = auth.clone();
            spawn(async move {
                let api_url = AuthState::api_url();
                if let Some(client) = auth.api_client() {
                    let _ = client
                        .post(format!("{}/api/clients/{}/avnc", api_url, hwid))
                        .json(&RemoteDesktopAction::StopCapture)
                        .send()
                        .await;
                }
                is_connected.set(false);
                canvas_initialized.set(false);
            });
        }
    };

    let request_keyframe = {
        let hwid = hwid.clone();
        let auth = auth.clone();
        move |_| {
            let hwid = hwid.clone();
            let auth = auth.clone();
            spawn(async move {
                let api_url = AuthState::api_url();
                if let Some(client) = auth.api_client() {
                    let _ = client
                        .post(format!("{}/api/clients/{}/avnc", api_url, hwid))
                        .json(&RemoteDesktopAction::RequestKeyframe)
                        .send()
                        .await;
                }
            });
        }
    };

    // Encoding Presets mapping to Quality and FPS
    let current_preset = {
        let q = quality();
        let f = target_fps();
        if q == 10 && f == 60 {
            Preset::HighFidelity
        } else if q == 23 && f == 30 {
            Preset::Balanced
        } else if q == 35 && f == 30 {
            Preset::HighPerformance
        } else if q == 51 && f == 15 {
            Preset::Eco
        } else {
            Preset::Balanced
        }
    };

    let change_preset = {
        let hwid_clone = hwid.clone();
        let auth = auth.clone();
        let mut quality_sig = quality;
        let mut fps_sig = target_fps;
        
        move |new_preset: Preset| {
            let (new_quality, new_fps) = match new_preset {
                Preset::HighFidelity => (10, 60),
                Preset::Balanced => (23, 30),
                Preset::HighPerformance => (35, 30),
                Preset::Eco => (51, 15),
            };

            quality_sig.set(new_quality);
            fps_sig.set(new_fps);

            if is_connected() {
                let hwid = hwid_clone.clone();
                let auth = auth.clone();
                spawn(async move {
                    let api_url = AuthState::api_url();
                    if let Some(client) = auth.api_client() {
                        let action = RemoteDesktopAction::SetParams {
                            fps: Some(new_fps),
                            quality: Some(new_quality),
                        };
                        let _ = client
                            .post(format!("{}/api/clients/{}/avnc", api_url, hwid))
                            .json(&action)
                            .send()
                            .await;
                    }
                });
            }
        }
    };

    // Resolution switching logic with automated capture restart if connected
    let change_resolution = {
        let hwid_clone = hwid.clone();
        let auth = auth.clone();
        let mut selected_res_sig = selected_res;
        let mut is_connected_sig = is_connected;
        let mut canvas_initialized_sig = canvas_initialized;
        
        move |new_res: String| {
            selected_res_sig.set(new_res.clone());
            if is_connected() {
                let hwid = hwid_clone.clone();
                let auth = auth.clone();
                let res_val = new_res.clone();
                spawn(async move {
                    let api_url = AuthState::api_url();
                    if let Some(client) = auth.api_client() {
                        let _ = client
                            .post(format!("{}/api/clients/{}/avnc", api_url, hwid))
                            .json(&RemoteDesktopAction::StopCapture)
                            .send()
                            .await;
                    }
                    is_connected_sig.set(false);
                    canvas_initialized_sig.set(false);
                    
                    crate::sleep(std::time::Duration::from_millis(500)).await;
                    
                    let mut w = 1280;
                    let mut h = 720;
                    if let Some((w_s, h_s)) = res_val.split_once('x') {
                        if let (Ok(parsed_w), Ok(parsed_h)) = (w_s.parse::<u16>(), h_s.parse::<u16>()) {
                            w = parsed_w;
                            h = parsed_h;
                        }
                    }
                    if let Some(client) = auth.api_client() {
                        let action = RemoteDesktopAction::StartAvnc {
                            fps: target_fps(),
                            quality: quality(),
                            width: w,
                            height: h,
                            app_path: app_path(),
                            window_title: String::new(),
                        };
                        if let Ok(resp) = client
                            .post(format!("{}/api/clients/{}/avnc", api_url, hwid))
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
    };

    // Preset application matching the premium grid cards
    let mut apply_preset = move |preset: &str| {
        let path = get_preset_path(preset);
        if !path.is_empty() {
            app_path.set(path.to_string());
        }
    };

    let resolution_options = vec![
        DropdownOption::new("1280x720", "1280 × 720 (HD)").with_description("Recommended for smooth performance"),
        DropdownOption::new("1920x1080", "1920 × 1080 (FHD)").with_description("Extremely crisp details"),
        DropdownOption::new("1024x768", "1024 × 768 (XGA)").with_description("Legacy 4:3 • Lightweight"),
        DropdownOption::new("1600x900", "1600 × 900 (HD+)").with_description("Balanced widescreen ratio"),
    ];

    let preset_options = vec![
        DropdownOption::new("HighFidelity", "High Fidelity").with_description("100% Quality • 60 FPS • Native"),
        DropdownOption::new("Balanced", "Balanced").with_description("75% Scale • 30 FPS • Clean"),
        DropdownOption::new("HighPerformance", "Performance").with_description("50% Scale • 30 FPS • Fast"),
        DropdownOption::new("Eco", "Low Bandwidth").with_description("50% Scale • 15 FPS • Minimum"),
    ];

    rsx! {
        div {
            id: "remote-desktop-container",
            style: "position: absolute; inset: 0; display: flex; flex-direction: column; overflow: hidden; background: #0a0a0f;",
            
            // EXACT RDP-IDENTICAL TOOLBAR
            div {
                class: "flex items-center justify-between px-3 py-2 bg-[var(--surface-glass)] border-b border-[var(--border-subtle)]",
                
                // Left Side (Client & Host information matching RDP)
                div {
                    class: "flex items-center gap-3",
                    Monitor { size: 13, style: "color: var(--accent);" }
                    span { class: "text-xs font-medium text-[var(--text-primary)]", "{display_name}" }
                }

                // Right Side (EXACT RDP controls)
                div {
                    class: "flex items-center gap-2",
                    
                    // Display / Resolution Dropdown (styled identically to RDP)
                    Dropdown {
                        options: resolution_options,
                        selected_id: selected_res(),
                        button_class: "flex items-center justify-center h-6 px-1.5 rounded transition-colors text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]".to_string(),
                        custom_button_content: rsx! { 
                            div { class: "flex items-center gap-1",
                                Monitor { size: 13 }
                                ChevronDown { size: 12, class: "opacity-60" }
                            }
                        },
                        menu_width: "220px".to_string(),
                        on_select: {
                            let mut change_res = change_resolution.clone();
                            move |id: String| {
                                change_res(id);
                            }
                        }
                    }

                    // Preset Dropdown (styled identically to RDP)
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
                            let mut change_pr = change_preset.clone();
                            move |id: String| {
                                let preset = match id.as_str() {
                                    "HighFidelity" => Preset::HighFidelity,
                                    "Balanced" => Preset::Balanced,
                                    "HighPerformance" => Preset::HighPerformance,
                                    "Eco" => Preset::Eco,
                                    _ => Preset::Balanced,
                                };
                                change_pr(preset);
                            }
                        }
                    }

                    div { class: "w-[1px] h-3.5 mx-1 bg-[var(--border-subtle)]" }

                    // Mouse Control Switcher (EXACT RDP styling)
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

                    // Keyboard Control Switcher (EXACT RDP styling)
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

                    // Keyframe Recovery Button (styled identically to RDP)
                    if is_connected() {
                        button {
                            class: "flex items-center justify-center w-6 h-6 rounded transition-colors text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--text-primary)]",
                            title: "Request Keyframe",
                            onclick: request_keyframe,
                            RefreshCcw { size: 13 }
                        }
                    }

                    // Clean Stop Action Button (styled identically to RDP)
                    if is_connected() {
                        button {
                            class: "flex items-center justify-center w-6 h-6 rounded border border-red-500/30 bg-red-500/10 text-red-500 shadow-[0_0_8px_rgba(239,68,68,0.15)] transition-all duration-200 hover:scale-105 hover:bg-red-500/20 active:scale-95",
                            title: "Stop Session",
                            onclick: stop_avnc,
                            Square { size: 12 }
                        }
                    }
                }
            }

            // Central Area
            div {
                class: "flex-1 flex overflow-hidden relative items-center justify-center",
                style: "min-height: 0; min-width: 0;",
                
                if !is_connected() {
                    // Refined Sleek, Minimalistic and Professional Application Launcher Modal
                    div {
                        class: "w-full max-w-[500px] mx-auto p-7 rounded-xl border border-[var(--border-subtle)] shadow-[0_20px_50px_rgba(0,0,0,0.55)] flex flex-col gap-5",
                        style: "background: var(--surface-glass); backdrop-filter: blur(16px); -webkit-backdrop-filter: blur(16px);",
                        
                        // Header area
                        div {
                            class: "flex flex-col gap-1 border-b border-[rgba(255,255,255,0.04)] pb-3",
                            h2 {
                                class: "m-0 text-sm font-bold tracking-wide text-[var(--text-primary)] uppercase",
                                "Isolated App Launcher"
                            }
                            p {
                                class: "m-0 text-[11px] text-[var(--text-secondary)]",
                                "Select a preset or execute a custom program in an isolated background sandbox."
                            }
                        }

                        // Monochromatic App Presets Grid
                        div {
                            class: "flex flex-col gap-2",
                            span {
                                class: "text-[10px] font-bold text-[var(--text-secondary)] uppercase tracking-wider",
                                "Application Presets"
                            }
                            div {
                                class: "grid grid-cols-2 gap-2",
                                
                                // Chrome Preset Card
                                if is_program_installed(client_info.read().as_ref(), "chrome") {
                                    button {
                                        class: format!("preset-sleek-btn {}", if app_path() == get_preset_path("chrome") { "active" } else { "" }),
                                        onclick: move |_| apply_preset("chrome"),
                                        Globe { size: 13, class: "opacity-80" }
                                        span { "Google Chrome" }
                                    }
                                }
                                
                                // Edge Preset Card
                                if is_program_installed(client_info.read().as_ref(), "edge") {
                                    button {
                                        class: format!("preset-sleek-btn {}", if app_path() == get_preset_path("edge") { "active" } else { "" }),
                                        onclick: move |_| apply_preset("edge"),
                                        AppWindow { size: 13, class: "opacity-80" }
                                        span { "Microsoft Edge" }
                                    }
                                }
                                
                                // Brave Preset Card
                                if is_program_installed(client_info.read().as_ref(), "brave") {
                                    button {
                                        class: format!("preset-sleek-btn {}", if app_path() == get_preset_path("brave") { "active" } else { "" }),
                                        onclick: move |_| apply_preset("brave"),
                                        Shield { size: 13, class: "opacity-80" }
                                        span { "Brave Browser" }
                                    }
                                }

                                // Firefox Preset Card
                                if is_program_installed(client_info.read().as_ref(), "firefox") {
                                    button {
                                        class: format!("preset-sleek-btn {}", if app_path() == get_preset_path("firefox") { "active" } else { "" }),
                                        onclick: move |_| apply_preset("firefox"),
                                        Flame { size: 13, class: "opacity-80" }
                                        span { "Mozilla Firefox" }
                                    }
                                }
                                
                                // Discord Preset Card
                                if is_program_installed(client_info.read().as_ref(), "discord") {
                                    button {
                                        class: format!("preset-sleek-btn {}", if app_path() == get_preset_path("discord") { "active" } else { "" }),
                                        onclick: move |_| apply_preset("discord"),
                                        MessageSquare { size: 13, class: "opacity-80" }
                                        span { "Discord" }
                                    }
                                }

                                // Steam Preset Card
                                if is_program_installed(client_info.read().as_ref(), "steam") {
                                    button {
                                        class: format!("preset-sleek-btn {}", if app_path() == get_preset_path("steam") { "active" } else { "" }),
                                        onclick: move |_| apply_preset("steam"),
                                        Gamepad2 { size: 13, class: "opacity-80" }
                                        span { "Steam" }
                                    }
                                }

                                // Notepad Preset Card
                                button {
                                    class: format!("preset-sleek-btn {}", if app_path() == get_preset_path("notepad") { "active" } else { "" }),
                                    onclick: move |_| apply_preset("notepad"),
                                    FileText { size: 13, class: "opacity-80" }
                                    span { "Notepad" }
                                }

                                // CMD Preset Card
                                button {
                                    class: format!("preset-sleek-btn {}", if app_path() == get_preset_path("cmd") { "active" } else { "" }),
                                    onclick: move |_| apply_preset("cmd"),
                                    Terminal { size: 13, class: "opacity-80" }
                                    span { "Command Prompt" }
                                }

                                // PowerShell Preset Card
                                button {
                                    class: format!("preset-sleek-btn {}", if app_path() == get_preset_path("powershell") { "active" } else { "" }),
                                    onclick: move |_| apply_preset("powershell"),
                                    Terminal { size: 13, class: "opacity-80" }
                                    span { "Windows PowerShell" }
                                }
                            }
                        }

                        // Executable Custom Path Input
                        div {
                            class: "flex flex-col gap-1.5",
                            span {
                                class: "text-[10px] font-bold text-[var(--text-secondary)] uppercase tracking-wider",
                                "Executable Path / Command Arguments"
                            }
                            div {
                                class: "relative flex items-center w-full",
                                div {
                                    class: "absolute left-3 text-[var(--text-secondary)] opacity-60 pointer-events-none flex items-center",
                                    Terminal { size: 13 }
                                }
                                input {
                                    class: "sleek-custom-input w-full rounded-md pl-9 pr-3 py-2 text-xs font-mono text-[var(--text-primary)] border border-[var(--border-subtle)] bg-[rgba(10,10,15,0.4)] focus:border-[var(--accent)] transition-all duration-200",
                                    r#type: "text",
                                    placeholder: "e.g. C:\\Windows\\System32\\notepad.exe",
                                    value: "{app_path}",
                                    oninput: move |evt| app_path.set(evt.value())
                                }
                            }
                        }

                        // Error Banner if present
                        if let Some(err) = error_msg() {
                            div {
                                class: "flex items-center gap-2 px-3 py-2 rounded-md bg-red-500/5 border border-red-500/10 text-red-400 text-xs",
                                div { class: "w-1 h-1 rounded-full bg-red-500 animate-pulse" }
                                span { "Launch failed: {err}" }
                            }
                        }

                        // Minimalist standard action button
                        button {
                            class: "premium-btn active flex items-center justify-center gap-2 w-full py-2.5 rounded-md text-xs font-semibold tracking-wide cursor-pointer transition-all duration-200 hover:scale-[1.01] active:scale-95",
                            disabled: is_loading(),
                            onclick: start_avnc,
                            style: "background: var(--accent); color: white; border: none; font-size: 11px;",
                            if is_loading() {
                                div {
                                    class: "relative w-3.5 h-3.5 display-inline-block",
                                    div {
                                        class: "absolute w-full h-full border-[1.5px] border-white/20 border-top-white rounded-full animate-spin"
                                    }
                                }
                                span { "Launching..." }
                            } else {
                                Play { size: 13 }
                                span { "LAUNCH SANDBOX SESSION" }
                            }
                        }
                    }
                } else {
                    // Active Video Viewport
                    div {
                        style: "position: absolute; inset: 0; display: flex; align-items: center; justify-content: center; overflow: hidden; background: #050508;",
                        tabindex: "0",

                        VideoCanvas {
                            hwid: hwid.clone(),
                            is_connected,
                            canvas_initialized,
                            ws_endpoint: "/avnc/ws".to_string(),
                            namespace: "avnc".to_string(),
                        }

                        // Floating diagnostic overlay
                        if !js_error.read().is_empty() {
                            div {
                                class: "absolute top-4 left-4 bg-[rgba(15,23,42,0.7)] backdrop-blur-md border border-[rgba(255,255,255,0.05)] px-3 py-1.5 rounded-lg pointer-events-none flex items-center gap-2 font-mono text-[10px] text-amber-400",
                                Activity { size: 13 }
                                span { "{js_error}" }
                            }
                        }
                    }
                }
            }

            // EXACT RDP-IDENTICAL BOTTOM STATUS BAR
            div {
                class: "flex items-center justify-between px-3 py-1.5 bg-[var(--surface-glass)] border-t border-[var(--border-subtle)]",
                div { class: "flex items-center gap-3",
                    span { class: "font-mono text-[10px]", style: "color: var(--status-online);",
                        if is_connected() { "● Connected" } else { "○ Disconnected" }
                    }
                    if is_connected() {
                        span {
                            class: "font-mono text-[9px] px-1 rounded font-bold uppercase",
                            style: "background: rgba(34, 197, 94, 0.1); color: #22c55e; border: 1px solid rgba(34, 197, 94, 0.2);",
                            "DXGI"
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
        
        style {
            "
            /* Refined, clean developer-tool style presets and inputs */
            .preset-sleek-btn {{
                background: rgba(255, 255, 255, 0.01);
                border: 1px solid var(--border-subtle);
                border-radius: 6px;
                padding: 10px 12px;
                display: flex;
                align-items: center;
                gap: 8px;
                color: var(--text-secondary);
                font-size: 11px;
                font-weight: 500;
                cursor: pointer;
                transition: all 0.15s ease;
                text-align: left;
            }}
            
            .preset-sleek-btn:hover {{
                background: var(--surface-hover);
                color: var(--text-primary);
                border-color: rgba(255, 255, 255, 0.15);
            }}
            
            .preset-sleek-btn.active {{
                background: var(--accent-dim) !important;
                border-color: var(--accent) !important;
                color: var(--accent) !important;
            }}
            
            .sleek-custom-input:focus {{
                border-color: var(--accent) !important;
                background: rgba(10, 10, 15, 0.6);
            }}
            
            @keyframes spin {{
                to {{ transform: rotate(360deg); }}
            }}
            .animate-spin {{
                animation: spin 0.8s infinite linear;
            }}
            "
        }
    }
}
