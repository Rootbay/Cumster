use crate::auth_state::AuthState;
use crate::components::VideoCanvas;
use dioxus::prelude::*;
use shared::models::remotedesktop::*;

#[component]
pub fn RemoteDesktopCanvas(
    hwid: String,
    is_connected: Signal<bool>,
    mut canvas_initialized: Signal<bool>,
    mut frame_count: Signal<u64>,
    mut quality: Signal<u8>,
    mut fps_display: Signal<u32>,
    mouse_input_enabled: Signal<bool>,
    keyboard_input_enabled: Signal<bool>,
    mut active_backend: Signal<String>,
) -> Element {
    let auth = use_context::<AuthState>();

    let mut canvas_rect =
        use_signal(|| (0.0_f32, 0.0_f32, 1.0_f32, 1.0_f32, 1.0_f32, 1.0_f32, false));
    let mut js_error = use_signal(String::new);
    let namespace_controls = "rd".to_string();

    // FPS measurement + adaptive quality feedback (poll JS counters every second)
    let hwid_adaptive = hwid.clone();
    use_future(move || {
        let hwid = hwid_adaptive.clone();
        async move {
            loop {
                crate::sleep(std::time::Duration::from_secs(1)).await;
                if !is_connected() {
                    continue;
                }

                let diag_js = r#"return JSON.stringify({
                    fc: window.__rdFrameCount || 0,
                    mc: window.__rdWS_MsgCount || 0,
                    backend: window.__rdActiveBackend || 'Auto',
                    st: window.__rdDecoder ? window.__rdDecoder.state : 'null',
                    err: window.__rdError || '',
                    fps: window.__rdGetFps ? window.__rdGetFps() : 0,
                    lag: (function(){ let l=window.__rdLagCount||0; window.__rdLagCount=0; return l; })(),
                    drop: (function(){ let d=window.__rdDropCount||0; window.__rdDropCount=0; return d; })(),
                    stable: window.__rdStableSeconds = (window.__rdStableSeconds || 0) + 1,
                    rect: (function() {
                        const c = document.getElementById('rd-canvas');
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
                            let backend_str = parsed.get("backend").and_then(|v| v.as_str()).unwrap_or("Auto");

                            frame_count.set(fc);
                            fps_display.set(fps as u32);
                            active_backend.set(backend_str.to_string());

                            let err_text = if !err.is_empty() {
                                format!(" | Err: {}", err)
                            } else {
                                String::new()
                            };
                            js_error.set(format!("WS msgs: {} | Decoder: {}{}", mc, st, err_text));

                            if let Some(rect) = parsed.get("rect") {
                                let rx =
                                    rect.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                                let ry =
                                    rect.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                                let rw = rect
                                    .get("width")
                                    .and_then(|v| v.as_f64())
                                    .unwrap_or(1.0)
                                    .max(1.0) as f32;
                                let rh = rect
                                    .get("height")
                                    .and_then(|v| v.as_f64())
                                    .unwrap_or(1.0)
                                    .max(1.0) as f32;
                                let vw = rect
                                    .get("vw")
                                    .and_then(|v| v.as_f64())
                                    .unwrap_or(1.0)
                                    .max(1.0) as f32;
                                let vh = rect
                                    .get("vh")
                                    .and_then(|v| v.as_f64())
                                    .unwrap_or(1.0)
                                    .max(1.0) as f32;
                                let is_locked = rect
                                    .get("locked")
                                    .and_then(|v| v.as_bool())
                                    .unwrap_or(false);
                                canvas_rect.set((rx, ry, rw, rh, vw, vh, is_locked));
                            }

                            let lag = parsed.get("lag").and_then(|v| v.as_u64()).unwrap_or(0);
                            let drop = parsed.get("drop").and_then(|v| v.as_u64()).unwrap_or(0);
                            if lag > 0 || drop > 5 {
                                let _ = document::eval("window.__rdStableSeconds = 0").await;
                                let api_url = AuthState::api_url();
                                let hwid_req = hwid.clone();
                                if let Some(client) = auth.api_client() {
                                    let _ = client
                                        .post(format!(
                                            "{}/api/clients/{}/remote-desktop",
                                            api_url, hwid_req
                                        ))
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



    let namespace_controls_2 = namespace_controls.clone();
    use_effect(move || {
        let ns = namespace_controls_2.clone();
        spawn(async move {
            let js = format!(r#"
                window['__{ns}OnPointerLockMove'] = function(dx, dy) {{
                    if (window['__{ns}MouseInputEnabled'] === false) return;
                    
                    let now = Date.now();
                    window['__{ns}AccDx'] = (window['__{ns}AccDx'] || 0) + dx;
                    window['__{ns}AccDy'] = (window['__{ns}AccDy'] || 0) + dy;
                    
                    if (now - (window['__{ns}LastPlMove'] || 0) < 16) {{
                        return;
                    }}
                    let send_dx = window['__{ns}AccDx'];
                    let send_dy = window['__{ns}AccDy'];
                    window['__{ns}AccDx'] = 0;
                    window['__{ns}AccDy'] = 0;
                    window['__{ns}LastPlMove'] = now;
                    
                    let action = {{ MouseInput: {{ x: -1.0, y: -1.0, button: "None", action: {{ RelativeMove: {{ dx: send_dx, dy: send_dy }} }} }} }};
                    if (window['__{ns}SendInput']) {{
                        window['__{ns}SendInput'](JSON.stringify(action));
                    }}
                }};
            "#, ns=ns);
            let _ = document::eval(&js).await;
        });
    });

    let namespace_controls_3 = namespace_controls.clone();
    use_effect(move || {
        let mouse = mouse_input_enabled();
        let keyboard = keyboard_input_enabled();
        let ns = namespace_controls_3.clone();
        spawn(async move {
            let _ = document::eval(&format!(
                "window['__{}MouseInputEnabled'] = {}; \
                 window['__{}KeyboardInputEnabled'] = {};",
                ns, mouse, ns, keyboard
            )).await;
        });
    });

    rsx! {
        div {
            style: "flex: 1; display: flex; align-items: center; justify-content: center; overflow: hidden; background: #050508; position: relative;",
            tabindex: "0",

            VideoCanvas {
                hwid: hwid.clone(),
                is_connected,
                canvas_initialized,
                ws_endpoint: "/remote-desktop/ws".to_string(),
                namespace: "rd".to_string(),
            }

            // Loading overlay when not yet receiving frames
            if !is_connected() {
                div { style: "position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; background: rgba(10, 11, 14, 0.7); backdrop-filter: blur(4px); gap: 12px; pointer-events: none; z-index: 20;",
                    // Outer glowing spinner (24px)
                    div {
                        style: "position: relative; width: 24px; height: 24px; display: flex; align-items: center; justify-content: center;",
                        div {
                            style: "position: absolute; width: 100%; height: 100%; border: 2px solid rgba(255, 123, 36, 0.1); border-top-color: var(--accent); border-radius: 50%; animation: premium-spin 0.8s infinite linear; box-shadow: 0 0 8px rgba(255, 123, 36, 0.12);"
                        }
                    }
                    span {
                        style: "font-size: 11px; font-weight: 700; color: var(--text-primary); letter-spacing: 0.8px; animation: premium-fade 1.5s infinite ease-in-out; text-transform: uppercase; font-family: monospace;",
                        "Waiting for connection..."
                    }
                    style {
                        "
                        @keyframes premium-spin {{
                            0% {{ transform: rotate(0deg); }}
                            100% {{ transform: rotate(360deg); }}
                        }}
                        @keyframes premium-fade {{
                            0%, 100% {{ opacity: 0.4; }}
                            50% {{ opacity: 0.95; }}
                        }}
                        "
                    }
                }
            } else {
                // Diagnostic overlay at top
                div { style: "position: absolute; top: 10px; left: 10px; background: rgba(0,0,0,0.5); padding: 6px; border-radius: 4px; pointer-events: none;",
                    span { style: "color: #fbbf24; font-size: 0.8rem; font-family: monospace;",
                        "{js_error}"
                    }
                }
            }
        }
    }
}

