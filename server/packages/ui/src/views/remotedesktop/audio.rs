use crate::auth_state::AuthState;
use dioxus::prelude::*;
use lucide_dioxus::{Check, ChevronDown, Headphones, Mic};
use shared::models::audio::{AudioAction, AudioDevice};
use super::toolbar::ToolbarPosition;

#[component]
pub fn AudioControls(hwid: String, position: ToolbarPosition) -> Element {
    let auth = use_context::<AuthState>();

    let mut audio_devices = use_signal(Vec::<AudioDevice>::new);
    let mut is_listening_audio = use_signal(|| false);
    let mut active_audio_mode = use_signal(|| None::<bool>);
    let mut selected_audio_input = use_signal(|| None::<String>);
    let mut selected_audio_output = use_signal(|| None::<String>);
    let mut show_audio_input_dropdown = use_signal(|| false);
    let mut show_audio_output_dropdown = use_signal(|| false);

    let fetch_audio_devices = {
        let hwid = hwid.clone();
        move || {
            let hwid = hwid.clone();
            spawn(async move {
                let api_url = AuthState::api_url();
                if let Some(client) = auth.api_client() {
                    let action = AudioAction::EnumerateDevices;
                    let _ = client
                        .post(format!("{}/api/clients/{}/audio", api_url, hwid))
                        .json(&action)
                        .send()
                        .await;

                    for _ in 0..15 {
                        crate::sleep(std::time::Duration::from_secs(1)).await;
                        if let Ok(resp) = client.get(format!("{}/api/clients/{}/results?plugin_id=6", api_url, hwid)).send().await {
                            if let Ok(results) = resp.json::<Vec<serde_json::Value>>().await {
                                for r in results.into_iter().rev() {
                                    if let Some(data) = r.get("data") {
                                        if let Some(dev_list) = data.get("DeviceList") {
                                            if let Some(devs) = dev_list.get("devices").and_then(|d| d.as_array()) {
                                                if let Ok(m_list) = serde_json::from_value::<Vec<AudioDevice>>(serde_json::Value::Array(devs.clone())) {
                                                    audio_devices.set(m_list);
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
        }
    };

    use_effect({
        let fetch_fn = fetch_audio_devices.clone();
        move || { fetch_fn(); }
    });

    use_effect(move || {
        let js = r#"
            (function() {
                setTimeout(() => {
                    let listener = function(e) {
                        let inputBtn = document.getElementById("audio-input-drop-btn");
                        let inputBtn2 = document.getElementById("audio-input-btn");
                        let inputMenu = document.getElementById("audio-input-menu");
                        let outputBtn = document.getElementById("audio-output-drop-btn");
                        let outputBtn2 = document.getElementById("audio-output-btn");
                        let outputMenu = document.getElementById("audio-output-menu");

                        let insideInput = (inputBtn && inputBtn.contains(e.target)) || 
                                          (inputBtn2 && inputBtn2.contains(e.target)) || 
                                          (inputMenu && inputMenu.contains(e.target));
                        let insideOutput = (outputBtn && outputBtn.contains(e.target)) || 
                                           (outputBtn2 && outputBtn2.contains(e.target)) || 
                                           (outputMenu && outputMenu.contains(e.target));

                        if (!insideInput && !insideOutput) {
                            dioxus.send("close_audio_dropdowns");
                        }
                    };
                    window.addEventListener("mousedown", listener);
                    window.__audioMenuListener = listener;
                }, 100);
            })();
        "#;
        let mut ev = document::eval(js);
        spawn(async move {
            while let Ok(msg_val) = ev.recv::<serde_json::Value>().await {
                if let Some(msg_str) = msg_val.as_str() {
                    if msg_str == "close_audio_dropdowns" {
                        show_audio_input_dropdown.set(false);
                        show_audio_output_dropdown.set(false);
                    }
                }
            }
        });
    });

    use_drop(move || {
        spawn(async move {
            let _ = document::eval("if (window.__audioMenuListener) { window.removeEventListener('mousedown', window.__audioMenuListener); window.__audioMenuListener = null; }").await;
        });
    });

    let start_audio_stream = {
        let hwid = hwid.clone();
        move |device_name: String, is_input: bool| {
            let hwid = hwid.clone();
            spawn(async move {
                let api_url = AuthState::api_url();
                let token = auth.token.read().clone().unwrap_or_default();
                if let Some(client) = auth.api_client() {
                    let action = AudioAction::StartStream { device_name, is_input };
                    if let Ok(resp) = client.post(format!("{}/api/clients/{}/audio", api_url, hwid)).json(&action).send().await {
                        if resp.status().is_success() {
                            is_listening_audio.set(true);
                            active_audio_mode.set(Some(is_input));

                            for _ in 0..15 {
                                crate::sleep(std::time::Duration::from_secs(1)).await;
                                if !is_listening_audio() { break; }
                                if let Ok(resp) = client.get(format!("{}/api/clients/{}/results?plugin_id=6", api_url, hwid)).send().await {
                                    if let Ok(results) = resp.json::<Vec<serde_json::Value>>().await {
                                        if let Some(r) = results.last() {
                                            if let Some(data) = r.get("data") {
                                                if let Some(stream_started) = data.get("StreamStarted") {
                                                    let sample_rate = stream_started.get("sample_rate").and_then(|v| v.as_u64()).unwrap_or(48000);
                                                    let channels = stream_started.get("channels").and_then(|v| v.as_u64()).unwrap_or(2);
                                                    let is_f32 = stream_started.get("is_f32").and_then(|v| v.as_bool()).unwrap_or(true);
                                                    
                                                    let ws_url = api_url.replace("http://", "ws://").replace("https://", "wss://");
                                                    let js = format!(r#"
if (window.__audioCleanup) window.__audioCleanup();
let audioCtx = new (window.AudioContext || window.webkitAudioContext)({{ sampleRate: {} }});
let ws = new WebSocket("{}/api/clients/{}/audio/ws?token={}");
ws.binaryType = "arraybuffer";

let nextStartTime = 0;

ws.onmessage = async (event) => {{
    let compressed = event.data;
    let ds = new DecompressionStream('deflate');
    let writer = ds.writable.getWriter();
    writer.write(compressed);
    writer.close();
    let decompressedRes = new Response(ds.readable);
    let raw = await decompressedRes.arrayBuffer();

    let is_f32 = {};
    let channels = {};
    let sampleRate = {};
    let floats = is_f32 ? new Float32Array(raw) : new Int16Array(raw);
    
    let numSamples = floats.length / channels;
    if (numSamples === 0) return;
    let audioBuffer = audioCtx.createBuffer(channels, numSamples, sampleRate);
    
    for (let c = 0; c < channels; c++) {{
        let channelData = audioBuffer.getChannelData(c);
        for (let i = 0; i < numSamples; i++) {{
            let val = floats[i * channels + c];
            if (!is_f32) val = val / 32768.0;
            channelData[i] = val;
        }}
    }}
    
    let source = audioCtx.createBufferSource();
    source.buffer = audioBuffer;
    source.connect(audioCtx.destination);
    
    const jitterCushion = 0.12; // 120ms dynamic jitter buffer to absorb packet arrival jitter
    const maxDrift = 0.40;      // 400ms max latency threshold before force-resyncing
    
    if (nextStartTime < audioCtx.currentTime || nextStartTime > audioCtx.currentTime + maxDrift) {{
        nextStartTime = audioCtx.currentTime + jitterCushion;
    }}
    source.start(nextStartTime);
    nextStartTime += audioBuffer.duration;
}};

window.__audioCleanup = () => {{
    ws.close();
    if (typeof audioCtx !== 'undefined' && audioCtx.state !== 'closed') audioCtx.close();
    window.__audioCleanup = null;
}};
"#, sample_rate, ws_url, hwid, token, is_f32, channels, sample_rate);
                                                    let _ = dioxus::prelude::document::eval(&js).await;
                                                    break;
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
        }
    };

    let stop_audio_stream = {
        let hwid = hwid.clone();
        move || {
            is_listening_audio.set(false);
            active_audio_mode.set(None);
            let hwid = hwid.clone();
            spawn(async move {
                let _ = dioxus::prelude::document::eval("if (window.__audioCleanup) window.__audioCleanup();").await;
                let api_url = AuthState::api_url();
                if let Some(client) = auth.api_client() {
                    let _ = client
                        .post(format!("{}/api/clients/{}/audio", api_url, hwid))
                        .json(&AudioAction::StopStream)
                        .send()
                        .await;
                }
            });
        }
    };

    let audio_input_active = is_listening_audio() && active_audio_mode() == Some(true);
    let audio_output_active = is_listening_audio() && active_audio_mode() == Some(false);

    let base_btn_style = "padding: 4px 12px; border-radius: 6px 0 0 6px; cursor: pointer; transition: background 0.2s; height: 28px; display: flex; align-items: center; justify-content: center;";
    let base_drop_style = "padding: 4px 6px; border-left: none; border-radius: 0 6px 6px 0; cursor: pointer; height: 28px; display: flex; align-items: center; justify-content: center;";

    let input_btn_style = if audio_input_active {
        format!("{} background: rgba(52,211,153,0.2); border: 1px solid rgba(52,211,153,0.3); color: #34d399;", base_btn_style)
    } else {
        format!("{} background: rgba(217,119,6,0.16); border: 1px solid rgba(217,119,6,0.25); color: #d97706;", base_btn_style)
    };

    let input_drop_style = if audio_input_active {
        format!("{} background: rgba(52,211,153,0.15); border: 1px solid rgba(52,211,153,0.3); color: #34d399;", base_drop_style)
    } else {
        format!("{} background: rgba(217,119,6,0.12); border: 1px solid rgba(217,119,6,0.25); color: #d97706;", base_drop_style)
    };

    let output_btn_style = if audio_output_active {
        format!("{} background: rgba(52,211,153,0.2); border: 1px solid rgba(52,211,153,0.3); color: #34d399;", base_btn_style)
    } else {
        format!("{} background: rgba(217,119,6,0.16); border: 1px solid rgba(217,119,6,0.25); color: #d97706;", base_btn_style)
    };

    let output_drop_style = if audio_output_active {
        format!("{} background: rgba(52,211,153,0.15); border: 1px solid rgba(52,211,153,0.3); color: #34d399;", base_drop_style)
    } else {
        format!("{} background: rgba(217,119,6,0.12); border: 1px solid rgba(217,119,6,0.25); color: #d97706;", base_drop_style)
    };

    let dropdown_style = match position {
        ToolbarPosition::Top => "position: absolute; top: 32px; right: 0; background: #1e293b; border: 1px solid rgba(255,255,255,0.1); border-radius: 6px; padding: 4px; display: flex; flex-direction: column; min-width: 200px; max-height: 200px; overflow-y: auto; z-index: 100;",
        ToolbarPosition::Bottom => "position: absolute; bottom: 32px; right: 0; background: #1e293b; border: 1px solid rgba(255,255,255,0.1); border-radius: 6px; padding: 4px; display: flex; flex-direction: column; min-width: 200px; max-height: 200px; overflow-y: auto; z-index: 100;",
        ToolbarPosition::Left => "position: absolute; left: 32px; bottom: 0; background: #1e293b; border: 1px solid rgba(255,255,255,0.1); border-radius: 6px; padding: 4px; display: flex; flex-direction: column; min-width: 200px; max-height: 200px; overflow-y: auto; z-index: 100;",
        ToolbarPosition::Right => "position: absolute; right: 32px; bottom: 0; background: #1e293b; border: 1px solid rgba(255,255,255,0.1); border-radius: 6px; padding: 4px; display: flex; flex-direction: column; min-width: 200px; max-height: 200px; overflow-y: auto; z-index: 100;",
    };

    rsx! {
        div {
            style: match position {
                ToolbarPosition::Top | ToolbarPosition::Bottom => "display: flex; flex-direction: row; align-items: center; gap: 8px; flex-shrink: 0; width: auto; height: auto;",
                ToolbarPosition::Left | ToolbarPosition::Right => "display: flex; flex-direction: column; align-items: center; gap: 8px; flex-shrink: 0; width: 100%; height: auto;",
            },
            // Input Split Button
            div { style: "position: relative; display: flex;",
                button {
                    id: "audio-input-btn",
                    style: "{input_btn_style}",
                    onclick: {
                        let start_stream_input = start_audio_stream.clone();
                        let mut stop_stream_fn = stop_audio_stream.clone();
                        move |_| {
                            if audio_input_active {
                                stop_stream_fn();
                            } else {
                                if let Some(dev) = selected_audio_input() {
                                    start_stream_input(dev, true);
                                }
                            }
                        }
                    },
                    span { style: "display: flex; align-items: center; justify-content: center; width: 14px; height: 14px;",
                        Mic {}
                    }
                }
                button {
                    id: "audio-input-drop-btn",
                    style: "{input_drop_style}",
                    onclick: {
                        let fetch_devices_fn = fetch_audio_devices.clone();
                        move |_| {
                            show_audio_input_dropdown.set(!show_audio_input_dropdown());
                            show_audio_output_dropdown.set(false);
                            fetch_devices_fn();
                        }
                    },
                    span { style: "display: flex; align-items: center; justify-content: center; width: 14px; height: 14px;",
                        ChevronDown {}
                    }
                }
                if show_audio_input_dropdown() {
                    div {
                        id: "audio-input-menu",
                        style: "{dropdown_style}",
                        for dev in audio_devices().iter().filter(|d| d.is_input) {
                            button {
                                style: "padding: 8px 12px; background: transparent; border: none; color: #cbd5e1; text-align: left; cursor: pointer; border-radius: 4px; hover:background: rgba(255,255,255,0.05);",
                                onclick: {
                                    let name = dev.name.clone();
                                    move |_| {
                                        selected_audio_input.set(Some(name.clone()));
                                        show_audio_input_dropdown.set(false);
                                    }
                                },
                                "{dev.name}"
                                if Some(dev.name.clone()) == selected_audio_input() {
                                    span { style: "float: right; color: #34d399; display: flex; align-items: center; justify-content: center; width: 16px; height: 16px;",
                                        Check {}
                                    }
                                }
                            }
                        }
                        if audio_devices().iter().filter(|d| d.is_input).count() == 0 {
                            span { style: "padding: 8px; color: #64748b; font-size: 0.85rem;",
                                "No inputs found"
                            }
                        }
                    }
                }
            }

            // Output Split Button
            div { style: "position: relative; display: flex;",
                button {
                    id: "audio-output-btn",
                    style: "{output_btn_style}",
                    onclick: {
                        let start_stream_output = start_audio_stream.clone();
                        let mut stop_stream_fn = stop_audio_stream.clone();
                        move |_| {
                            if audio_output_active {
                                stop_stream_fn();
                            } else {
                                if let Some(dev) = selected_audio_output() {
                                    start_stream_output(dev, false);
                                }
                            }
                        }
                    },
                    span { style: "display: flex; align-items: center; justify-content: center; width: 14px; height: 14px;",
                        Headphones {}
                    }
                }
                button {
                    id: "audio-output-drop-btn",
                    style: "{output_drop_style}",
                    onclick: {
                        let fetch_devices_fn = fetch_audio_devices.clone();
                        move |_| {
                            show_audio_output_dropdown.set(!show_audio_output_dropdown());
                            show_audio_input_dropdown.set(false);
                            fetch_devices_fn();
                        }
                    },
                    span { style: "display: flex; align-items: center; justify-content: center; width: 14px; height: 14px;",
                        ChevronDown {}
                    }
                }
                if show_audio_output_dropdown() {
                    div {
                        id: "audio-output-menu",
                        style: "{dropdown_style}",
                        for dev in audio_devices().iter().filter(|d| !d.is_input) {
                            button {
                                style: "padding: 8px 12px; background: transparent; border: none; color: #cbd5e1; text-align: left; cursor: pointer; border-radius: 4px; hover:background: rgba(255,255,255,0.05);",
                                onclick: {
                                    let name = dev.name.clone();
                                    move |_| {
                                        selected_audio_output.set(Some(name.clone()));
                                        show_audio_output_dropdown.set(false);
                                    }
                                },
                                "{dev.name}"
                                if Some(dev.name.clone()) == selected_audio_output() {
                                    span { style: "float: right; color: #34d399; display: flex; align-items: center; justify-content: center; width: 16px; height: 16px;",
                                        Check {}
                                    }
                                }
                            }
                        }
                        if audio_devices().iter().filter(|d| !d.is_input).count() == 0 {
                            span { style: "padding: 8px; color: #64748b; font-size: 0.85rem;",
                                "No outputs found"
                            }
                        }
                    }
                }
            }
        }
    }
}
