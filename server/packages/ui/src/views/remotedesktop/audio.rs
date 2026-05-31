use crate::auth_state::AuthState;
use crate::components::{Dropdown, DropdownOption};
use dioxus::prelude::*;
use lucide_dioxus::{ChevronDown, Headphones, Mic};
use shared::models::audio::{AudioAction, AudioDevice};

#[component]
pub fn AudioControls(hwid: String) -> Element {
    let auth = use_context::<AuthState>();

    let mut audio_devices = use_signal(Vec::<AudioDevice>::new);
    let mut is_listening_audio = use_signal(|| false);
    let mut active_audio_mode = use_signal(|| None::<bool>);
    let mut selected_audio_input = use_signal(|| None::<String>);
    let mut selected_audio_output = use_signal(|| None::<String>);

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

    let base_btn_style = "flex items-center justify-center h-6 px-2 rounded-l transition-colors";
    let base_drop_style = "flex items-center justify-center h-6 px-1 rounded-r transition-colors";

    let input_btn_style = if audio_input_active {
        format!("{} bg-[rgba(52,211,153,0.2)] border border-[rgba(52,211,153,0.3)] text-[#34d399]", base_btn_style)
    } else {
        format!("{} bg-[rgba(255,255,255,0.05)] border border-[rgba(255,255,255,0.1)] text-[var(--text-secondary)]", base_btn_style)
    };

    let input_drop_style = if audio_input_active {
        format!("{} bg-[rgba(52,211,153,0.15)] border-t border-r border-b border-[rgba(52,211,153,0.3)] text-[#34d399]", base_drop_style)
    } else {
        format!("{} bg-[rgba(255,255,255,0.02)] border-t border-r border-b border-[rgba(255,255,255,0.1)] text-[var(--text-secondary)]", base_drop_style)
    };

    let output_btn_style = if audio_output_active {
        format!("{} bg-[rgba(52,211,153,0.2)] border border-[rgba(52,211,153,0.3)] text-[#34d399]", base_btn_style)
    } else {
        format!("{} bg-[rgba(255,255,255,0.05)] border border-[rgba(255,255,255,0.1)] text-[var(--text-secondary)]", base_btn_style)
    };

    let output_drop_style = if audio_output_active {
        format!("{} bg-[rgba(52,211,153,0.15)] border-t border-r border-b border-[rgba(52,211,153,0.3)] text-[#34d399]", base_drop_style)
    } else {
        format!("{} bg-[rgba(255,255,255,0.02)] border-t border-r border-b border-[rgba(255,255,255,0.1)] text-[var(--text-secondary)]", base_drop_style)
    };

    let input_options = if audio_devices().iter().filter(|d| d.is_input).count() == 0 {
        vec![DropdownOption::new("none", "No inputs found")]
    } else {
        audio_devices().iter().filter(|d| d.is_input).map(|d| DropdownOption::new(d.name.clone(), d.name.clone())).collect()
    };

    let output_options = if audio_devices().iter().filter(|d| !d.is_input).count() == 0 {
        vec![DropdownOption::new("none", "No outputs found")]
    } else {
        audio_devices().iter().filter(|d| !d.is_input).map(|d| DropdownOption::new(d.name.clone(), d.name.clone())).collect()
    };

    rsx! {
        div {
            class: "flex items-center gap-2",
            
            // Input Split Button
            div { class: "flex items-center",
                button {
                    id: "audio-input-btn",
                    class: "{input_btn_style}",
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
                    span { class: "flex items-center justify-center w-3.5 h-3.5",
                        Mic { size: 13 }
                    }
                }
                Dropdown {
                    options: input_options,
                    selected_id: selected_audio_input().unwrap_or_default(),
                    button_class: "{input_drop_style}",
                    custom_button_content: rsx! {
                        div { class: "flex items-center justify-center w-3.5 h-3.5",
                            ChevronDown { size: 12, class: "opacity-60" }
                        }
                    },
                    menu_width: "220px",
                    right_align: true,
                    disabled: audio_devices().iter().filter(|d| d.is_input).count() == 0,
                    on_select: {
                        let mut selected_audio_input = selected_audio_input;
                        move |id: String| {
                            if id != "none" {
                                selected_audio_input.set(Some(id));
                            }
                        }
                    }
                }
            }

            // Output Split Button
            div { class: "flex items-center",
                button {
                    id: "audio-output-btn",
                    class: "{output_btn_style}",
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
                    span { class: "flex items-center justify-center w-3.5 h-3.5",
                        Headphones { size: 13 }
                    }
                }
                Dropdown {
                    options: output_options,
                    selected_id: selected_audio_output().unwrap_or_default(),
                    button_class: "{output_drop_style}",
                    custom_button_content: rsx! {
                        div { class: "flex items-center justify-center w-3.5 h-3.5",
                            ChevronDown { size: 12, class: "opacity-60" }
                        }
                    },
                    menu_width: "220px",
                    right_align: true,
                    disabled: audio_devices().iter().filter(|d| !d.is_input).count() == 0,
                    on_select: {
                        let mut selected_audio_output = selected_audio_output;
                        move |id: String| {
                            if id != "none" {
                                selected_audio_output.set(Some(id));
                            }
                        }
                    }
                }
            }
        }
    }
}
