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
) -> Element {
    let auth = use_context::<AuthState>();

    let mut canvas_rect =
        use_signal(|| (0.0_f32, 0.0_f32, 1.0_f32, 1.0_f32, 1.0_f32, 1.0_f32, false));
    let mut js_error = use_signal(String::new);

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

                            frame_count.set(fc);
                            fps_display.set(fps as u32);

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

    // Mouse event handler — uses cached canvas dimensions (no per-event JS eval)
    // Throttles mousemove events to ~30Hz to avoid flooding the API.
    let mut last_mouse_send = use_signal(std::time::Instant::now);
    let on_mouse_event = move |evt: MouseEvent, action: &str| {
        if !(*mouse_input_enabled.read()) {
            return;
        }

        let action = action.to_string();

        // Fast Rust-native mousemove throttling (no JS eval overhead)
        if action == "mousemove" {
            let now = std::time::Instant::now();
            if now.duration_since(*last_mouse_send.read()).as_millis() < 16 {
                return;
            }
            last_mouse_send.set(now);
        }

        let coords = evt.page_coordinates();
        let (rect_x, rect_y, rect_w, rect_h, video_w, video_h, is_locked) = *canvas_rect.read();

        // Calculate actual video bounds to ignore letterboxing
        let scale = (rect_w / video_w).min(rect_h / video_h);
        let actual_w = video_w * scale;
        let actual_h = video_h * scale;
        let offset_x = (rect_w - actual_w) / 2.0;
        let offset_y = (rect_h - actual_h) / 2.0;

        let mut rel_x = ((coords.x as f32 - rect_x - offset_x) / actual_w).clamp(0.0, 1.0);
        let mut rel_y = ((coords.y as f32 - rect_y - offset_y) / actual_h).clamp(0.0, 1.0);

        if is_locked {
            // Pointer is locked, do not move the mouse when clicking
            rel_x = -1.0;
            rel_y = -1.0;

            // If action is mousemove, we already handle it in JS listener, ignore here.
            if action == "mousemove" {
                return;
            }
        }

        let (button, mouse_action) = match action.as_str() {
            "mousedown" => {
                let btn = match evt.data().trigger_button() {
                    Some(dioxus::html::input_data::MouseButton::Secondary) => MouseButton::Right,
                    Some(dioxus::html::input_data::MouseButton::Auxiliary) => MouseButton::Middle,
                    _ => MouseButton::Left,
                };
                (btn, MouseAction::Down)
            }
            "mouseup" => {
                let btn = match evt.data().trigger_button() {
                    Some(dioxus::html::input_data::MouseButton::Secondary) => MouseButton::Right,
                    Some(dioxus::html::input_data::MouseButton::Auxiliary) => MouseButton::Middle,
                    _ => MouseButton::Left,
                };
                (btn, MouseAction::Up)
            }
            "mousemove" => (MouseButton::None, MouseAction::Move),
            "contextmenu" => (MouseButton::Right, MouseAction::Down),
            _ => return,
        };

        spawn(async move {
            let rd_action = RemoteDesktopAction::MouseInput {
                x: rel_x,
                y: rel_y,
                button: button.clone(),
                action: mouse_action,
            };
            if let Ok(json) = serde_json::to_string(&rd_action) {
                let _ = document::eval(&format!("window.__rdSendInput('{}');", json)).await;
            }

            if action == "contextmenu" {
                crate::sleep(std::time::Duration::from_millis(50)).await;
                let up_action = RemoteDesktopAction::MouseInput {
                    x: rel_x,
                    y: rel_y,
                    button,
                    action: MouseAction::Up,
                };
                if let Ok(json) = serde_json::to_string(&up_action) {
                    let _ = document::eval(&format!("window.__rdSendInput('{}');", json)).await;
                }
            }
        });
    };

    // Keyboard event handler
    let on_key_event = move |evt: KeyboardEvent, action: KeyAction| {
        if !(*keyboard_input_enabled.read()) {
            return;
        }

        spawn(async move {
            let vk_code = js_key_to_vk(&evt.key().to_string());
            if vk_code == 0 {
                return;
            }

            let rd_action = RemoteDesktopAction::KeyInput { vk_code, action };
            if let Ok(json) = serde_json::to_string(&rd_action) {
                let _ = document::eval(&format!("window.__rdSendInput('{}');", json)).await;
            }
        });
    };

    use_effect(move || {
        spawn(async move {
            let js = r#"
                window['__rdOnPointerLockMove'] = function(dx, dy) {
                    let now = Date.now();
                    window['__rdAccDx'] = (window['__rdAccDx'] || 0) + dx;
                    window['__rdAccDy'] = (window['__rdAccDy'] || 0) + dy;
                    
                    if (now - (window['__rdLastPlMove'] || 0) < 16) {
                        return;
                    }
                    let send_dx = window['__rdAccDx'];
                    let send_dy = window['__rdAccDy'];
                    window['__rdAccDx'] = 0;
                    window['__rdAccDy'] = 0;
                    window['__rdLastPlMove'] = now;
                    
                    let action = { MouseInput: { x: -1.0, y: -1.0, button: "None", action: { RelativeMove: { dx: send_dx, dy: send_dy } } } };
                    if (window['__rdSendInput']) {
                        window['__rdSendInput'](JSON.stringify(action));
                    }
                };
            "#;
            let _ = document::eval(js).await;
        });
    });

    use_effect(move || {
        let mouse = mouse_input_enabled();
        let keyboard = keyboard_input_enabled();
        spawn(async move {
            let _ = document::eval(&format!(
                "window.__rdMouseInputEnabled = {}; window.__rdKeyboardInputEnabled = {};",
                mouse, keyboard
            )).await;
        });
    });

    rsx! {
        div {
            style: "flex: 1; display: flex; align-items: center; justify-content: center; overflow: hidden; background: #050508; position: relative;",
            tabindex: "0",

            onmousedown: {
                let mut on_mouse = on_mouse_event;
                move |evt: MouseEvent| {
                    on_mouse(evt, "mousedown");
                }
            },
            onmouseup: {
                let mut on_mouse = on_mouse_event;
                move |evt: MouseEvent| {
                    on_mouse(evt, "mouseup");
                }
            },
            onmousemove: {
                let mut on_mouse = on_mouse_event;
                move |evt: MouseEvent| {
                    on_mouse(evt, "mousemove");
                }
            },
            oncontextmenu: {
                let mut on_mouse = on_mouse_event;
                move |evt: MouseEvent| {
                    evt.prevent_default();
                    on_mouse(evt, "contextmenu");
                }
            },
            onkeydown: {
                let on_key = on_key_event;
                move |evt: KeyboardEvent| {
                    if *keyboard_input_enabled.read() {
                        evt.prevent_default();
                    }
                    on_key(evt, KeyAction::Down);
                }
            },
            onkeyup: {
                let on_key = on_key_event;
                move |evt: KeyboardEvent| {
                    if *keyboard_input_enabled.read() {
                        evt.prevent_default();
                    }
                    on_key(evt, KeyAction::Up);
                }
            },
            onwheel: {
                let hwid_wheel = hwid.clone();
                move |evt: WheelEvent| {
                    // Prevent the browser page from scrolling when zooming/scrolling over the canvas
                    evt.prevent_default();
                    if !(*mouse_input_enabled.read()) {
                        return;
                    }
                    let _hwid = hwid_wheel.clone();
                    let delta = -(evt.delta().strip_units().y as i16); // Invert JS delta to match Windows MOUSEEVENTF_WHEEL standard

                    let coords = evt.page_coordinates();
                    let (rect_x, rect_y, rect_w, rect_h, video_w, video_h, is_locked) = *canvas_rect

                        .read();
                    if is_locked {
                        return;
                    }
                    let scale = (rect_w / video_w).min(rect_h / video_h);
                    let actual_w = video_w * scale;
                    let actual_h = video_h * scale;
                    let offset_x = (rect_w - actual_w) / 2.0;
                    let offset_y = (rect_h - actual_h) / 2.0;
                    let rel_x = ((coords.x as f32 - rect_x - offset_x) / actual_w)
                        .clamp(0.0, 1.0);
                    let rel_y = ((coords.y as f32 - rect_y - offset_y) / actual_h)
                        .clamp(0.0, 1.0);
                    spawn(async move {
                        let rd_action = RemoteDesktopAction::MouseInput {
                            x: rel_x,
                            y: rel_y,
                            button: MouseButton::None,
                            action: MouseAction::Scroll { delta },
                        };
                        if let Ok(json) = serde_json::to_string(&rd_action) {
                            let _ = document::eval(&format!("window.__rdSendInput('{}');", json))
                                .await;
                        }
                    });
                }
            },

            VideoCanvas {
                hwid: hwid.clone(),
                is_connected,
                canvas_initialized,
                ws_endpoint: "/remote-desktop/ws".to_string(),
                namespace: "rd".to_string(),
            }

            // Loading overlay when not yet receiving frames
            if !is_connected() {
                div { style: "position: absolute; inset: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; background: rgba(0,0,0,0.7); gap: 12px; pointer-events: none;",
                    div { style: "width: 32px; height: 32px; border: 3px solid rgba(217,119,6,0.25); border-top-color: #d97706; border-radius: 50%; animation: spin 1s linear infinite;" }
                    span { style: "color: #94a3b8; font-size: 0.9rem;", "Waiting for connection..." }
                    style {
                        "
                        @keyframes spin {{
                            to {{ transform: rotate(360deg); }}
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

/// Maps common JavaScript key names to Windows Virtual Key codes.
fn js_key_to_vk(key: &str) -> u16 {
    match key {
        "a" | "A" => 0x41,
        "b" | "B" => 0x42,
        "c" | "C" => 0x43,
        "d" | "D" => 0x44,
        "e" | "E" => 0x45,
        "f" | "F" => 0x46,
        "g" | "G" => 0x47,
        "h" | "H" => 0x48,
        "i" | "I" => 0x49,
        "j" | "J" => 0x4A,
        "k" | "K" => 0x4B,
        "l" | "L" => 0x4C,
        "m" | "M" => 0x4D,
        "n" | "N" => 0x4E,
        "o" | "O" => 0x4F,
        "p" | "P" => 0x50,
        "q" | "Q" => 0x51,
        "r" | "R" => 0x52,
        "s" | "S" => 0x53,
        "t" | "T" => 0x54,
        "u" | "U" => 0x55,
        "v" | "V" => 0x56,
        "w" | "W" => 0x57,
        "x" | "X" => 0x58,
        "y" | "Y" => 0x59,
        "z" | "Z" => 0x5A,
        "0" => 0x30,
        "1" => 0x31,
        "2" => 0x32,
        "3" => 0x33,
        "4" => 0x34,
        "5" => 0x35,
        "6" => 0x36,
        "7" => 0x37,
        "8" => 0x38,
        "9" => 0x39,
        "Enter" => 0x0D,
        "Escape" => 0x1B,
        "Backspace" => 0x08,
        "Tab" => 0x09,
        " " => 0x20,
        "Shift" => 0x10,
        "Control" => 0x11,
        "Alt" => 0x12,
        "Delete" => 0x2E,
        "Home" => 0x24,
        "End" => 0x23,
        "PageUp" => 0x21,
        "PageDown" => 0x22,
        "ArrowUp" => 0x26,
        "ArrowDown" => 0x28,
        "ArrowLeft" => 0x25,
        "ArrowRight" => 0x27,
        "F1" => 0x70,
        "F2" => 0x71,
        "F3" => 0x72,
        "F4" => 0x73,
        "F5" => 0x74,
        "F6" => 0x75,
        "F7" => 0x76,
        "F8" => 0x77,
        "F9" => 0x78,
        "F10" => 0x79,
        "F11" => 0x7A,
        "F12" => 0x7B,
        "Insert" => 0x2D,
        "CapsLock" => 0x14,
        "-" => 0xBD,
        "=" => 0xBB,
        "[" => 0xDB,
        "]" => 0xDD,
        "\\" => 0xDC,
        ";" => 0xBA,
        "'" => 0xDE,
        "," => 0xBC,
        "." => 0xBE,
        "/" => 0xBF,
        "Meta" | "OS" | "Super" | "Windows" => 0x5B,
        "PrintScreen" => 0x2C,
        "ScrollLock" => 0x91,
        "Pause" => 0x13,
        "NumLock" => 0x90,
        "MediaTrackNext" => 0xB0,
        "MediaTrackPrevious" => 0xB1,
        "MediaStop" => 0xB2,
        "MediaPlayPause" => 0xB3,
        "VolumeMute" => 0xAD,
        "VolumeDown" => 0xAE,
        "VolumeUp" => 0xAF,
        _ => 0,
    }
}
