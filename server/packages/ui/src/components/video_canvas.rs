use crate::auth_state::AuthState;
use dioxus::prelude::*;

#[component]
pub fn VideoCanvas(
    hwid: String,
    is_connected: Signal<bool>,
    mut canvas_initialized: Signal<bool>,
    ws_endpoint: String, // e.g. "/remote-desktop/ws" or "/webcam/ws"
    namespace: String,   // e.g. "rd" or "webcam", used for JS variable prefixing to avoid conflicts
) -> Element {
    let auth = use_context::<AuthState>();

    let namespace_clone = namespace.clone();
    use_effect(move || {
        let ns = namespace_clone.clone();
        spawn(async move {
            let js = format!(
                r#"
                (function() {{
                    const ns = '{ns}';
                    function initVideoDecoder() {{
                        try {{
                            // Prevent double-init
                            if (window['__'+ns+'Decoder']) return;

                            if (typeof VideoDecoder === 'undefined') {{
                                window['__'+ns+'Error'] = 'WebCodecs (VideoDecoder) is not supported in this browser. Please use Chrome/Edge or enable WebCodecs in Firefox.';
                                return;
                            }}

                            const canvas = document.getElementById(ns + '-canvas');
                            if (!canvas) {{
                                setTimeout(initVideoDecoder, 50);
                                return;
                            }}
                            const ctx = canvas.getContext('2d');

                            // Initialize VideoDecoder (WebCodecs API)
                            const decoder = new VideoDecoder({{
                                output: (frame) => {{
                                    if (canvas.width !== frame.displayWidth || canvas.height !== frame.displayHeight) {{
                                        canvas.width = frame.displayWidth;
                                        canvas.height = frame.displayHeight;
                                    }}
                                    ctx.drawImage(frame, 0, 0);
                                    frame.close();
                                }},
                                error: (e) => {{
                                    console.error('['+ns+'] VideoDecoder error:', e);
                                    window['__'+ns+'Error'] = 'Decoder error: ' + e.message;
                                }}
                            }});

                            decoder.configure({{
                                codec: 'avc1.42c028', // Constrained Baseline, Level 4.0 (1080p@30)
                                optimizeForLatency: true,
                                hardwareAcceleration: 'prefer-hardware',
                            }});

                            window['__'+ns+'Decoder'] = decoder;
                            window['__'+ns+'FrameCount'] = 0;
                            window['__'+ns+'FpsFrames'] = 0;
                            window['__'+ns+'LagCount'] = 0;
                            window['__'+ns+'DropCount'] = 0;
                            window['__'+ns+'NeedsKeyframe'] = true;
                            window['__'+ns+'Error'] = null;
                            window['__'+ns+'WS_MsgCount'] = 0;
                            
                            window['__'+ns+'FpsInterval'] = setInterval(() => {{
                                window['__'+ns+'LastFps'] = window['__'+ns+'FpsFrames'];
                                window['__'+ns+'FpsFrames'] = 0;
                            }}, 1000);
                            window['__'+ns+'GetFps'] = () => window['__'+ns+'LastFps'] || 0;

                            // Function to feed a frame to the decoder with backpressure
                            window['__'+ns+'FeedFrameBinary'] = function(bytes, isKeyframe, timestamp) {{
                                try {{
                                    if (window['__'+ns+'NeedsKeyframe']) {{
                                        if (!isKeyframe) {{
                                            window['__'+ns+'DropCount']++;
                                            return false; // Dropping until keyframe
                                        }} else {{
                                            window['__'+ns+'NeedsKeyframe'] = false;
                                        }}
                                    }}

                                    if (!isKeyframe && decoder.decodeQueueSize > 60) {{
                                        window['__'+ns+'NeedsKeyframe'] = true;
                                        window['__'+ns+'DropCount']++;
                                        return false; 
                                    }}

                                    const chunk = new EncodedVideoChunk({{
                                        type: isKeyframe ? 'key' : 'delta',
                                        timestamp: timestamp * 1000, // microseconds
                                        data: bytes,
                                    }});

                                    if (decoder.state === 'configured') {{
                                        decoder.decode(chunk);
                                        window['__'+ns+'FrameCount']++;
                                        window['__'+ns+'FpsFrames']++;
                                    }}
                                    return true;
                                }} catch (e) {{
                                    console.error('['+ns+'] Feed frame error:', e);
                                    window['__'+ns+'Error'] = 'Feed error: ' + e.message;
                                    return false;
                                }}
                            }};

                            // Add Pointer Lock listener
                            const onPointerLockMove = (e) => {{
                                if (document.pointerLockElement === canvas) {{
                                    if (window['__'+ns+'OnPointerLockMove']) {{
                                        window['__'+ns+'OnPointerLockMove'](e.movementX, e.movementY);
                                    }}
                                }}
                            }};
                            document.addEventListener('mousemove', onPointerLockMove);

                            // Direct JS input capturing event listeners to bypass high-latency Dioxus IPC
                            let onMouseDown, onMouseUp, onMouseMove, onContextMenu, onWheel, onKeyDown, onKeyUp;
                            
                            if (ns === 'rd' || ns === 'avnc') {{
                                const jsKeyToVk = (key) => {{
                                    const map = {{
                                        "a": 0x41, "A": 0x41, "b": 0x42, "B": 0x42, "c": 0x43, "C": 0x43, "d": 0x44, "D": 0x44,
                                        "e": 0x45, "E": 0x45, "f": 0x46, "F": 0x46, "g": 0x47, "G": 0x47, "h": 0x48, "H": 0x48,
                                        "i": 0x49, "I": 0x49, "j": 0x4A, "J": 0x4A, "k": 0x4B, "K": 0x4B, "l": 0x4C, "L": 0x4C,
                                        "m": 0x4D, "M": 0x4D, "n": 0x4E, "N": 0x4E, "o": 0x4F, "O": 0x4F, "p": 0x50, "P": 0x50,
                                        "q": 0x51, "Q": 0x51, "r": 0x52, "R": 0x52, "s": 0x53, "S": 0x53, "t": 0x54, "T": 0x54,
                                        "u": 0x55, "U": 0x55, "v": 0x56, "V": 0x56, "w": 0x57, "W": 0x57, "x": 0x58, "X": 0x58,
                                        "y": 0x59, "Y": 0x59, "z": 0x5A, "Z": 0x5A,
                                        "0": 0x30, "1": 0x31, "2": 0x32, "3": 0x33, "4": 0x34, "5": 0x35, "6": 0x36, "7": 0x37, "8": 0x38, "9": 0x39,
                                        "Enter": 0x0D, "Escape": 0x1B, "Backspace": 0x08, "Tab": 0x09, " ": 0x20,
                                        "Shift": 0x10, "Control": 0x11, "Alt": 0x12, "Delete": 0x2E,
                                        "Home": 0x24, "End": 0x23, "PageUp": 0x21, "PageDown": 0x22,
                                        "ArrowUp": 0x26, "ArrowDown": 0x28, "ArrowLeft": 0x25, "ArrowRight": 0x27,
                                        "F1": 0x70, "F2": 0x71, "F3": 0x72, "F4": 0x73, "F5": 0x74, "F6": 0x75, "F7": 0x76, "F8": 0x77, "F9": 0x78, "F10": 0x79, "F11": 0x7A, "F12": 0x7B,
                                        "Insert": 0x2D, "CapsLock": 0x14, "-": 0xBD, "=": 0xBB, "`": 0xC0, "~": 0xC0, "Backquote": 0xC0,
                                        "[": 0xDB, "]": 0xDD, "\\": 0xDC, ";": 0xBA, "'": 0xDE, ",": 0xBC, ".": 0xBE, "/": 0xBF,
                                        "Meta": 0x5B, "OS": 0x5B, "Super": 0x5B, "Windows": 0x5B,
                                        "PrintScreen": 0x2C, "ScrollLock": 0x91, "Pause": 0x13, "NumLock": 0x90,
                                        "MediaTrackNext": 0xB0, "MediaTrackPrevious": 0xB1, "MediaStop": 0xB2, "MediaPlayPause": 0xB3,
                                        "VolumeMute": 0xAD, "VolumeDown": 0xAE, "VolumeUp": 0xAF
                                    }};
                                    return map[key] || 0;
                                }};



                                const sendInput = (actionObj) => {{
                                    const ws = window['__'+ns+'EventSource'];
                                    if (ws && ws.readyState === 1) {{
                                        ws.send(JSON.stringify(actionObj));
                                    }}
                                }};

                                const getRelativeCoords = (e) => {{
                                    const rect = canvas.getBoundingClientRect();
                                    const video_w = canvas.width || 1;
                                    const video_h = canvas.height || 1;
                                    const rect_w = rect.width;
                                    const rect_h = rect.height;

                                    const scale = Math.min(rect_w / video_w, rect_h / video_h);
                                    const actual_w = video_w * scale;
                                    const actual_h = video_h * scale;
                                    const offset_x = (rect_w - actual_w) / 2.0;
                                    const offset_y = (rect_h - actual_h) / 2.0;

                                    let rel_x = (e.clientX - rect.left - offset_x) / actual_w;
                                    let rel_y = (e.clientY - rect.top - offset_y) / actual_h;

                                    rel_x = Math.max(0.0, Math.min(1.0, rel_x));
                                    rel_y = Math.max(0.0, Math.min(1.0, rel_y));
                                    return {{ x: rel_x, y: rel_y }};
                                }};

                                const mapMouseButton = (btn) => {{
                                    if (btn === 0) return "Left";
                                    if (btn === 2) return "Right";
                                    if (btn === 1) return "Middle";
                                    return "None";
                                }};

                                canvas.tabIndex = 0;
                                canvas.style.outline = 'none';

                                onMouseDown = (e) => {{
                                    if (window['__'+ns+'MouseInputEnabled'] === false) return;
                                    e.preventDefault();
                                    canvas.focus();
                                    const coords = getRelativeCoords(e);
                                    sendInput({{
                                        MouseInput: {{
                                            x: coords.x,
                                            y: coords.y,
                                            button: mapMouseButton(e.button),
                                            action: "Down"
                                        }}
                                    }});
                                }};

                                onMouseUp = (e) => {{
                                    if (window['__'+ns+'MouseInputEnabled'] === false) return;
                                    e.preventDefault();
                                    const coords = getRelativeCoords(e);
                                    sendInput({{
                                        MouseInput: {{
                                            x: coords.x,
                                            y: coords.y,
                                            button: mapMouseButton(e.button),
                                            action: "Up"
                                        }}
                                    }});
                                }};

                                let lastMouseMove = 0;
                                onMouseMove = (e) => {{
                                    if (window['__'+ns+'MouseInputEnabled'] === false) return;
                                    const now = performance.now();
                                    if (now - lastMouseMove < 16) return;
                                    lastMouseMove = now;

                                    const coords = getRelativeCoords(e);
                                    sendInput({{
                                        MouseInput: {{
                                            x: coords.x,
                                            y: coords.y,
                                            button: "None",
                                            action: "Move"
                                        }}
                                    }});
                                }};

                                onContextMenu = (e) => {{
                                    e.preventDefault();
                                }};

                                onWheel = (e) => {{
                                    if (window['__'+ns+'MouseInputEnabled'] === false) return;
                                    e.preventDefault();
                                    const coords = getRelativeCoords(e);
                                    const delta = -Math.round(e.deltaY);
                                    sendInput({{
                                        MouseInput: {{
                                            x: coords.x,
                                            y: coords.y,
                                            button: "None",
                                            action: {{ Scroll: {{ delta: delta }} }}
                                        }}
                                    }});
                                }};

                                onKeyDown = (e) => {{
                                    if (window['__'+ns+'KeyboardInputEnabled'] === false) return;
                                    e.preventDefault();
                                    const vk = jsKeyToVk(e.key);
                                    if (vk !== 0) {{
                                        sendInput({{
                                            KeyInput: {{
                                                vk_code: vk,
                                                action: "Down"
                                            }}
                                        }});
                                    }}
                                }};

                                onKeyUp = (e) => {{
                                    if (window['__'+ns+'KeyboardInputEnabled'] === false) return;
                                    e.preventDefault();
                                    const vk = jsKeyToVk(e.key);
                                    if (vk !== 0) {{
                                        sendInput({{
                                            KeyInput: {{
                                                vk_code: vk,
                                                action: "Up"
                                            }}
                                        }});
                                    }}
                                }};

                            // Cleanup previous listeners if they exist
                            if (window['__'+ns+'onMouseUp']) document.removeEventListener('mouseup', window['__'+ns+'onMouseUp']);
                            if (window['__'+ns+'onMouseMove']) document.removeEventListener('mousemove', window['__'+ns+'onMouseMove']);
                            if (window['__'+ns+'onKeyDown']) document.removeEventListener('keydown', window['__'+ns+'onKeyDown']);
                            if (window['__'+ns+'onKeyUp']) document.removeEventListener('keyup', window['__'+ns+'onKeyUp']);
                            if (window['__'+ns+'onPointerLockMove']) document.removeEventListener('mousemove', window['__'+ns+'onPointerLockMove']);

                            window['__'+ns+'onMouseUp'] = onMouseUp;
                            window['__'+ns+'onMouseMove'] = onMouseMove;
                            window['__'+ns+'onKeyDown'] = onKeyDown;
                            window['__'+ns+'onKeyUp'] = onKeyUp;
                            window['__'+ns+'onPointerLockMove'] = onPointerLockMove;

                            // For canvas events, we can safely use properties to prevent duplicates
                            canvas.onmousedown = onMouseDown;
                            canvas.oncontextmenu = onContextMenu;
                            canvas.onwheel = onWheel;

                            document.addEventListener('mouseup', onMouseUp);
                            document.addEventListener('mousemove', onMouseMove);
                            document.addEventListener('keydown', onKeyDown);
                            document.addEventListener('keyup', onKeyUp);
                            document.addEventListener('mousemove', onPointerLockMove);}}

                            // Cleanup function
                            window['__'+ns+'Cleanup'] = function() {{
                                clearInterval(window['__'+ns+'FpsInterval']);
                                if (window['__'+ns+'EventSource']) {{
                                    window['__'+ns+'EventSource'].close();
                                    window['__'+ns+'EventSource'] = null;
                                }}
                                if (decoder.state !== 'closed') {{
                                    decoder.close();
                                }}
                                window['__'+ns+'Decoder'] = null;
                                window['__'+ns+'FeedFrameBinary'] = null;
                                window['__'+ns+'FrameCount'] = 0;
                                document.removeEventListener('mousemove', onPointerLockMove);

                                if (onMouseDown) {{
                                    canvas.removeEventListener('mousedown', onMouseDown);
                                    canvas.removeEventListener('mouseup', onMouseUp);
                                    canvas.removeEventListener('mousemove', onMouseMove);
                                    canvas.removeEventListener('contextmenu', onContextMenu);
                                    canvas.removeEventListener('wheel', onWheel);
                                    canvas.removeEventListener('keydown', onKeyDown);
                                    canvas.removeEventListener('keyup', onKeyUp);
                                }}
                            }};

                            console.log('['+ns+'] WebCodecs VideoDecoder initialized successfully');
                        }} catch (err) {{
                            console.error('['+ns+'] Initialization error:', err);
                            window['__'+ns+'Error'] = 'Init error: ' + err.message;
                        }}
                    }}
                    window['__'+ns+'InitDecoder'] = initVideoDecoder;
                    initVideoDecoder();
                }})();
                "#
            );
            let eval = document::eval(&js);
            let _ = eval.await;
            canvas_initialized.set(true);
        });
    });

    let namespace_drop = namespace.clone();
    use_drop(move || {
        let js = format!(
            "window['__'+'{namespace_drop}'+'ShouldConnect'] = false; \
            if (window['__'+'{namespace_drop}'+'Cleanup']) window['__'+'{namespace_drop}'+'Cleanup']();"
        );
        let _ = document::eval(&js);
    });

    // Connect WebSocket stream for real-time frame delivery
    let hwid_sse = hwid.clone();
    let ws_endpoint_clone = ws_endpoint.clone();
    let namespace_ws = namespace.clone();
    use_effect(move || {
        let is_conn = is_connected();
        let is_init = canvas_initialized();

        let hwid = hwid_sse.clone();
        let ws_end = ws_endpoint_clone.clone();
        let ns = namespace_ws.clone();
        let api_url = AuthState::api_url();
        let token = auth.token.read().clone().unwrap_or_default();

        spawn(async move {
            if is_init && is_conn {
                let es_js = format!(
                    r#"
                (function() {{
                    const ns = '{ns}';
                    if (window['__'+ns+'InitDecoder'] && !window['__'+ns+'Decoder']) {{
                        window['__'+ns+'InitDecoder']();
                    }}
                    
                    window['__'+ns+'ShouldConnect'] = true;

                    function connectWS() {{
                        if (window['__'+ns+'EventSource']) return;
                        if (!window['__'+ns+'ShouldConnect']) return;

                        let protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
                        let base_ws = '{api_url}'.replace(/^http/, 'ws');
                        if (!base_ws.startsWith('ws')) {{
                            base_ws = protocol + '//' + '{api_url}'.replace(/^\/\//, '');
                        }}
                        const url = base_ws + '/api/clients/{hwid}{ws_endpoint}?token={token}';
                        console.log('['+ns+'] Connecting WebSocket to:', url);
                        const ws = new WebSocket(url);
                        ws.binaryType = 'arraybuffer';
                        window['__'+ns+'EventSource'] = ws;

                        ws.onopen = function() {{
                            console.log('['+ns+'] WebSocket connection opened');
                            if (ns === 'rd' || ns === 'avnc') {{
                                ws.send(JSON.stringify("RequestKeyframe"));
                            }}
                        }};
                        
                        window['__'+ns+'SendInput'] = function(json_str) {{
                            if (window['__'+ns+'EventSource'] && window['__'+ns+'EventSource'].readyState === WebSocket.OPEN) {{
                                window['__'+ns+'EventSource'].send(json_str);
                            }}
                        }};

                        ws.onmessage = function(event) {{
                            window['__'+ns+'WS_MsgCount'] = (window['__'+ns+'WS_MsgCount'] || 0) + 1;
                            try {{
                                if (event.data instanceof ArrayBuffer) {{
                                    const view = new DataView(event.data);
                                    const raw_type = view.getUint8(0);
                                    const type = raw_type & 1;
                                    if (type === 1 || type === 0) {{
                                        const isKeyframe = type === 1;
                                        const isGdi = (raw_type & 2) !== 0;
                                        window['__'+ns+'ActiveBackend'] = isGdi ? 'GDI' : 'DXGI';
                                        const timestamp_ms = Number(view.getBigUint64(1, true)); // little endian
                                        const nalData = new Uint8Array(event.data, 9);
                                        if (window['__'+ns+'FeedFrameBinary']) {{
                                            window['__'+ns+'FeedFrameBinary'](nalData, isKeyframe, timestamp_ms);
                                        }}
                                    }} else if (raw_type === 2) {{
                                        const skipped = view.getUint32(1, true);
                                        console.warn('['+ns+'] WS lagged, skipped ' + skipped + ' frames');
                                        window['__'+ns+'LagCount'] += skipped;
                                    }}
                                }}
                            }} catch (e) {{
                                console.error('['+ns+'] WS parse error:', e);
                                window['__'+ns+'Error'] = 'WS parse error: ' + e.message;
                            }}
                        }};

                        ws.onerror = function(e) {{
                            console.error('['+ns+'] WebSocket error:', e);
                            window['__'+ns+'Error'] = 'WebSocket error (check console)';
                        }};

                        ws.onclose = function() {{
                            console.log('['+ns+'] WebSocket connection closed');
                            window['__'+ns+'EventSource'] = null;
                            if (window['__'+ns+'ShouldConnect']) {{
                                setTimeout(connectWS, 2000);
                            }}
                        }};
                    }}
                    
                    connectWS();
                }})();
                "#,
                    ns = ns,
                    api_url = api_url,
                    hwid = hwid,
                    ws_endpoint = ws_end,
                    token = token
                );
                let eval = document::eval(&es_js);
                let _ = eval.await;
            } else if is_init && !is_conn {
                let js = format!(
                    "window['__'+'{ns}'+'ShouldConnect'] = false; \
                    if (window['__'+'{ns}'+'EventSource']) {{ \
                        window['__'+'{ns}'+'EventSource'].close(); \
                        window['__'+'{ns}'+'EventSource'] = null; \
                    }}"
                );
                let _ = document::eval(&js);
            }
        });
    });

    rsx! {
        div { style: "width: 100%; height: 100%; min-height: 0; min-width: 0; display: flex; align-items: center; justify-content: center; overflow: hidden; position: relative;",
            canvas {
                id: "{namespace}-canvas",
                style: "max-width: 100%; max-height: 100%; object-fit: contain; display: block;",
            }
        }
    }
}
