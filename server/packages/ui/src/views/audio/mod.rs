use crate::auth_state::AuthState;
use crate::tab_state::TabState;
use dioxus::prelude::*;
use lucide_dioxus::{Mic, MicOff, Square};
use shared::models::audio::{AudioAction, AudioDevice, AudioResponse};



#[component]
pub fn AudioManager(hwid: String) -> Element {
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

    let mut audio_devices = use_signal(Vec::<AudioDevice>::new);
    let mut is_listening = use_signal(|| false);
    let mut selected_input = use_signal(|| None::<String>);
    let mut selected_output = use_signal(|| None::<String>);
    let mut stream_input_selected = use_signal(|| true);
    let mut loading_devices = use_signal(|| false);
    let mut status_msg = use_signal(|| None::<String>);
    let mut is_error = use_signal(|| false);

    // Fetch remote audio devices
    let fetch_devices = {
        let hwid = hwid.clone();
        move || {
            let hwid = hwid.clone();
            spawn(async move {
                loading_devices.set(true);
                status_msg.set(Some("Querying remote audio hardware...".to_string()));
                is_error.set(false);
                let api_url = AuthState::api_url();
                
                if let Some(client) = auth.api_client() {
                    let action = AudioAction::EnumerateDevices;
                    let _ = client
                        .post(format!("{}/api/clients/{}/audio", api_url, hwid))
                        .json(&action)
                        .send()
                        .await;

                    // Poll for EnumerateDevices result (plugin id 6)
                    let mut found = false;
                    for i in 0..30 {
                        crate::sleep(std::time::Duration::from_millis(1000)).await;
                        tracing::info!("[UI Audio] Polling iteration {} for EnumerateDevices", i);
                        match client
                            .get(format!("{}/api/clients/{}/results?plugin_id=6&desc=true", api_url, hwid))
                            .send()
                            .await
                        {
                            Ok(resp) => {
                                let status = resp.status();
                                tracing::info!("[UI Audio] GET results status: {}", status);
                                match resp.text().await {
                                    Ok(text) => {
                                        tracing::debug!("[UI Audio] Raw results body: {}", text);
                                        match serde_json::from_str::<Vec<serde_json::Value>>(&text) {
                                            Ok(results) => {
                                                tracing::info!("[UI Audio] Parsed {} results", results.len());
                                                for r in results.into_iter() {
                                                    if let Some(data) = r.get("data") {
                                                        tracing::info!("[UI Audio] Found data: {:?}", data);
                                                        if let Ok(AudioResponse::DeviceList { devices }) = serde_json::from_value::<AudioResponse>(data.clone()) {
                                                            tracing::info!("[UI Audio] Successfully parsed devices: {:?}", devices);
                                                            audio_devices.set(devices.clone());
                                                            
                                                            if selected_input().is_none() {
                                                                if let Some(first_in) = devices.iter().find(|d| d.is_input) {
                                                                    selected_input.set(Some(first_in.name.clone()));
                                                                }
                                                            }
                                                            if selected_output().is_none() {
                                                                if let Some(first_out) = devices.iter().find(|d| !d.is_input) {
                                                                    selected_output.set(Some(first_out.name.clone()));
                                                                }
                                                            }
                                                            found = true;
                                                            break;
                                                        }
                                                    }
                                                }
                                            }
                                            Err(e) => {
                                                tracing::error!("[UI Audio] Failed to parse JSON results list: {:?}", e);
                                            }
                                        }
                                    }
                                    Err(e) => {
                                        tracing::error!("[UI Audio] Failed to get response text: {:?}", e);
                                    }
                                }
                            }
                            Err(e) => {
                                tracing::error!("[UI Audio] GET results request failed: {:?}", e);
                            }
                        }
                        if found {
                            break;
                        }
                    }
                    
                    if found {
                        status_msg.set(None);
                    } else {
                        is_error.set(true);
                        status_msg.set(Some("Device enumeration timed out. Is the client running?".to_string()));
                    }
                }
                loading_devices.set(false);
            });
        }
    };

    // Load devices on mount
    let fetch_init = fetch_devices.clone();
    use_effect(move || {
        fetch_init();
    });

    // Start streaming audio
    let start_audio = {
        let hwid = hwid.clone();
        move |dev_name: String, is_input: bool| {
            let hwid = hwid.clone();

            spawn(async move {
                status_msg.set(Some("Initializing audio stream channel...".to_string()));
                is_error.set(false);
                let api_url = AuthState::api_url();
                let token = auth.token.read().clone().unwrap_or_default();

                if let Some(client) = auth.api_client() {
                    let action = AudioAction::StartStream {
                        device_name: dev_name.clone(),
                        is_input,
                    };

                    if let Ok(resp) = client
                        .post(format!("{}/api/clients/{}/audio", api_url, hwid))
                        .json(&action)
                        .send()
                        .await
                    {
                        if resp.status().is_success() {
                            is_listening.set(true);

                            // Poll for StreamStarted confirmation
                            let mut active = false;
                            for _ in 0..30 {
                                crate::sleep(std::time::Duration::from_millis(1000)).await;
                                if !is_listening() {
                                    break;
                                }

                                if let Ok(resp) = client
                                    .get(format!("{}/api/clients/{}/results?plugin_id=6&desc=true", api_url, hwid))
                                    .send()
                                    .await
                                {
                                    if let Ok(results) = resp.json::<Vec<serde_json::Value>>().await {
                                        if let Some(r) = results.first() {
                                            if let Some(data) = r.get("data") {
                                                if let Ok(AudioResponse::StreamStarted { sample_rate, channels, is_f32 }) = serde_json::from_value::<AudioResponse>(data.clone()) {
                                                    
                                                    let ws_url = api_url.replace("http://", "ws://").replace("https://", "wss://");
                                                    
                                                    // Clean previous & setup HTML5 Web Audio WS receiver + live visualizer
                                                    let js = format!(
                                                        r#"
                                                        if (window.__standaloneAudioCleanup) window.__standaloneAudioCleanup();
                                                        
                                                        console.log("[Audio] Starting stream client with SampleRate:", {sample_rate}, "Channels:", {channels}, "is_f32:", {is_f32});
                                                        
                                                        const audioCtx = new (window.AudioContext || window.webkitAudioContext)({{ sampleRate: {sample_rate} }});
                                                        const ws = new WebSocket("{ws_url}/api/clients/{hwid}/audio/ws?token={token}");
                                                        ws.binaryType = "arraybuffer";
                                                        
                                                        let nextStartTime = 0;
                                                        
                                                        ws.onmessage = async (event) => {{
                                                             try {{
                                                                 const compressed = event.data;
                                                                 const ds = new DecompressionStream('deflate');
                                                                 const writer = ds.writable.getWriter();
                                                                 writer.write(compressed);
                                                                 writer.close();
                                                                 const decompressedRes = new Response(ds.readable);
                                                                 const raw = await decompressedRes.arrayBuffer();

                                                                 const is_f32 = {is_f32};
                                                                 const channels = {channels};
                                                                 const sampleRate = {sample_rate};
                                                                 
                                                                 const floats = is_f32 ? new Float32Array(raw) : new Int16Array(raw);
                                                                 const numSamples = floats.length / channels;
                                                                 if (numSamples === 0) return;
                                                                 
                                                                 const audioBuffer = audioCtx.createBuffer(channels, numSamples, sampleRate);
                                                                 
                                                                 // Calculate audio amplitude (RMS) for the VU meter
                                                                 let sumSquare = 0;
                                                                 if (channels === 1 && !is_f32) {{
                                                                     const channelData = audioBuffer.getChannelData(0);
                                                                     const len = floats.length;
                                                                     for (let i = 0; i < len; i++) {{
                                                                         const val = floats[i] / 32768.0; // Normalize Int16 to Float32 [-1.0, 1.0]
                                                                         channelData[i] = val;
                                                                         sumSquare += val * val;
                                                                     }}
                                                                 }} else {{
                                                                     for (let c = 0; c < channels; c++) {{
                                                                         const channelData = audioBuffer.getChannelData(c);
                                                                         for (let i = 0; i < numSamples; i++) {{
                                                                             let val = floats[i * channels + c];
                                                                             if (!is_f32) {{
                                                                                 val = val / 32768.0;
                                                                             }}
                                                                             channelData[i] = val;
                                                                             sumSquare += val * val;
                                                                         }}
                                                                     }}
                                                                 }}
                                                                 
                                                                 // Calculate volume levels (RMS)
                                                                 const rms = Math.sqrt(sumSquare / floats.length) || 0;
                                                                 // Boost and clamp visual level
                                                                 const volumeLevel = Math.min(100, Math.round(rms * 450));
                                                                 
                                                                 // Direct DOM updates for butter-smooth visual latency
                                                                 const meterBar = document.getElementById("standalone-vu-fill");
                                                                 const meterValue = document.getElementById("standalone-vu-value");
                                                                 const audioPulse = document.getElementById("audio-pulse-ring");
                                                                 
                                                                 if (meterBar) {{
                                                                     meterBar.style.width = volumeLevel + "%";
                                                                     // Dynamic coloring based on volume: green -> yellow -> red
                                                                     if (volumeLevel < 50) {{
                                                                         meterBar.style.background = "linear-gradient(90deg, #10b981 0%, #34d399 100%)";
                                                                     }} else if (volumeLevel < 80) {{
                                                                         meterBar.style.background = "linear-gradient(90deg, #34d399 0%, #f59e0b 100%)";
                                                                     }} else {{
                                                                         meterBar.style.background = "linear-gradient(90deg, #f59e0b 0%, #ef4444 100%)";
                                                                     }}
                                                                 }}
                                                                 if (meterValue) {{
                                                                     meterValue.textContent = volumeLevel + "%";
                                                                 }}
                                                                 if (audioPulse) {{
                                                                     // Pulsing scale animation based on input volume
                                                                     const scale = 1.0 + (rms * 0.8);
                                                                     audioPulse.style.transform = "scale(" + scale + ")";
                                                                     audioPulse.style.opacity = Math.min(0.8, 0.15 + (rms * 2)).toString();
                                                                 }}
                                                                 
                                                                 const source = audioCtx.createBufferSource();
                                                                 source.buffer = audioBuffer;
                                                                 source.connect(audioCtx.destination);
                                                                 
                                                                 // Explicitly disconnect the source node when finished playing to reduce memory leaks and GC pressure
                                                                 source.onended = () => {{
                                                                     source.disconnect();
                                                                 }};
                                                                 
                                                                 const jitterCushion = 0.12; // 120ms dynamic jitter buffer to absorb packet arrival jitter
                                                                 const maxDrift = 0.40;      // 400ms max latency threshold before force-resyncing
                                                                 
                                                                 if (nextStartTime < audioCtx.currentTime || nextStartTime > audioCtx.currentTime + maxDrift) {{
                                                                     nextStartTime = audioCtx.currentTime + jitterCushion;
                                                                 }}
                                                                 source.start(nextStartTime);
                                                                 nextStartTime += audioBuffer.duration;
                                                             }} catch (e) {{
                                                                 console.error("[Audio] WS playback error:", e);
                                                             }}
                                                        }};
                                                        
                                                        ws.onclose = () => {{
                                                             console.log("[Audio] Stream WebSocket disconnected");
                                                        }};
                                                        
                                                        window.__standaloneAudioCleanup = () => {{
                                                             try {{
                                                                 ws.close();
                                                                 if (audioCtx && audioCtx.state !== 'closed') {{
                                                                     audioCtx.close();
                                                                 }}
                                                             }} catch (e) {{}}
                                                             window.__standaloneAudioCleanup = null;
                                                             
                                                             // Reset VU meter DOM
                                                             const meterBar = document.getElementById("standalone-vu-fill");
                                                             const meterValue = document.getElementById("standalone-vu-value");
                                                             const audioPulse = document.getElementById("audio-pulse-ring");
                                                             if (meterBar) meterBar.style.width = "0%";
                                                             if (meterValue) meterValue.textContent = "0%";
                                                             if (audioPulse) {{
                                                                 audioPulse.style.transform = "scale(1)";
                                                                 audioPulse.style.opacity = "0";
                                                             }}
                                                        }};
                                                        "#,
                                                        sample_rate = sample_rate,
                                                        channels = channels,
                                                        is_f32 = is_f32,
                                                        ws_url = ws_url,
                                                        hwid = hwid,
                                                        token = token
                                                    );
                                                    
                                                    let _ = dioxus::prelude::document::eval(&js).await;
                                                    active = true;
                                                    break;
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            if active {
                                status_msg.set(Some("Streaming live audio from target".to_string()));
                            } else {
                                is_listening.set(false);
                                is_error.set(true);
                                status_msg.set(Some("Audio stream started on target, but channel negotiation timed out.".to_string()));
                            }
                        } else {
                            is_error.set(true);
                            status_msg.set(Some(format!("Failed to queue stream: HTTP {}", resp.status())));
                        }
                    }
                }
            });
        }
    };

    // Stop streaming audio
    let mut stop_audio = {
        let hwid = hwid.clone();
        move || {
            is_listening.set(false);
            status_msg.set(Some("Stopping stream session...".to_string()));
            let hwid = hwid.clone();
            
            spawn(async move {
                // Clear JavaScript elements
                let _ = dioxus::prelude::document::eval("if (window.__standaloneAudioCleanup) window.__standaloneAudioCleanup();").await;
                
                let api_url = AuthState::api_url();
                if let Some(client) = auth.api_client() {
                    let action = AudioAction::StopStream;
                    if let Ok(resp) = client
                        .post(format!("{}/api/clients/{}/audio", api_url, hwid))
                        .json(&action)
                        .send()
                        .await
                    {
                        if resp.status().is_success() {
                            status_msg.set(Some("Stream session closed".to_string()));
                        } else {
                            status_msg.set(Some("Stream stopped locally, failed to notify target".to_string()));
                        }
                    }
                }
            });
        }
    };

    // Clean up WS audio on page change/drop
    use_drop(move || {
        let js = "if (window.__standaloneAudioCleanup) window.__standaloneAudioCleanup();";
        let _ = dioxus::prelude::document::eval(js);
    });

    let start_audio_btn = start_audio.clone();

    rsx! {
        div {
            class: "h-full flex flex-col font-['Inter'] text-[var(--text-primary)] bg-transparent",
            
            // Toolbar
            div {
                class: "flex items-center justify-between px-3 py-2 bg-[var(--surface-glass)] border-b border-[var(--border-subtle)]",
                
                // Left Side (Icon + Name)
                div {
                    class: "flex items-center gap-2",
                    Mic { size: 13, style: "color: var(--accent);" }
                    span {
                        class: "text-xs font-medium text-[var(--text-primary)]",
                        "{display_name}"
                    }
                }
                
                // Right Side (Controls)
                div {
                    class: "flex items-center gap-2",
                    
                    if !is_listening() {
                        select {
                            class: "bg-transparent text-[10px] px-2 py-1 rounded border border-[var(--border-subtle)] text-[var(--text-primary)] outline-none focus:border-[var(--accent)]",
                            onchange: move |evt| {
                                let val = evt.value();
                                if val == "input" {
                                    stream_input_selected.set(true);
                                } else {
                                    stream_input_selected.set(false);
                                }
                            },
                            option { value: "input", "Microphone" }
                            option { value: "output", "System Audio" }
                        }
                        
                        select {
                            class: "bg-transparent text-[10px] px-2 py-1 rounded border border-[var(--border-subtle)] text-[var(--text-primary)] outline-none focus:border-[var(--accent)] w-[150px] truncate",
                            disabled: audio_devices.read().is_empty(),
                            onchange: move |evt| {
                                if stream_input_selected() {
                                    selected_input.set(Some(evt.value()));
                                } else {
                                    selected_output.set(Some(evt.value()));
                                }
                            },
                            if audio_devices.read().is_empty() {
                                option { value: "", "Loading devices..." }
                            } else {
                                if stream_input_selected() {
                                    for dev in audio_devices.read().iter().filter(|d| d.is_input) {
                                        option {
                                            value: "{dev.name}",
                                            selected: selected_input.read().as_deref() == Some(dev.name.as_str()),
                                            "{dev.name}"
                                        }
                                    }
                                } else {
                                    for dev in audio_devices.read().iter().filter(|d| !d.is_input) {
                                        option {
                                            value: "{dev.name}",
                                            selected: selected_output.read().as_deref() == Some(dev.name.as_str()),
                                            "{dev.name}"
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        span {
                            class: "text-[10px] text-[var(--text-secondary)] flex items-center gap-1.5",
                            div { class: "w-1.5 h-1.5 rounded-full bg-[var(--severity-high)] animate-pulse" }
                            "Streaming "
                            if stream_input_selected() { "Microphone" } else { "System Audio" }
                        }
                    }
                    
                    button {
                        class: "flex items-center gap-1.5 px-3 py-1 rounded text-[10px] font-medium transition-colors border-none outline-none cursor-pointer",
                        style: if is_listening() {
                            "background: rgba(255, 51, 51, 0.15); color: var(--severity-high);"
                        } else {
                            "background: var(--accent-dim); color: var(--accent);"
                        },
                        disabled: audio_devices.read().is_empty() && !is_listening(),
                        onclick: move |_| {
                            if is_listening() {
                                stop_audio();
                            } else {
                                if stream_input_selected() {
                                    if let Some(name) = selected_input.read().clone() {
                                        start_audio_btn(name, true);
                                    }
                                } else {
                                    if let Some(name) = selected_output.read().clone() {
                                        start_audio_btn(name, false);
                                    }
                                }
                            }
                        },
                        if is_listening() {
                            Square { size: 12 }
                            "Stop"
                        } else {
                            Mic { size: 12 }
                            "Listen"
                        }
                    }
                }
            }

            if let Some(msg) = status_msg() {
                div {
                    class: if is_error() {
                        "px-4 py-2 bg-[rgba(239,68,68,0.1)] border-b border-[rgba(239,68,68,0.2)] text-[#ef4444] text-[13px]"
                    } else {
                        "px-4 py-2 bg-[rgba(217,119,6,0.1)] border-b border-[rgba(217,119,6,0.2)] text-[#d97706] text-[13px]"
                    },
                    "{msg}"
                }
            }

            // Stream Visualizer
            div {
                class: "flex-1 flex flex-col items-center justify-center p-4 bg-[#0a0a0f]",
                
                div {
                    class: "relative rounded-xl overflow-hidden flex flex-col items-center justify-center border border-[var(--border-subtle)] bg-[#111118]",
                    style: "width: 100%; max-width: 600px; height: 300px;",
                    
                    if is_listening() {
                        div {
                            id: "audio-pulse-ring",
                            class: "absolute w-32 h-32 rounded-full border border-[var(--accent)] transition-all duration-[50ms]",
                            style: "opacity: 0; transform: scale(1);"
                        }
                        
                        Mic { size: 48, style: "color: var(--accent); margin-bottom: 2rem; z-index: 10;" }
                        
                        div {
                            class: "w-3/4 h-2 bg-[#1a1a1a] rounded-full overflow-hidden relative z-10",
                            div {
                                id: "standalone-vu-fill",
                                class: "h-full w-0 transition-all duration-[50ms]",
                                style: "background: linear-gradient(90deg, #10b981 0%, #34d399 100%);"
                            }
                        }
                        div {
                            id: "standalone-vu-value",
                            class: "mt-2 text-xs font-mono text-[var(--text-secondary)] z-10",
                            "0%"
                        }
                    } else {
                        MicOff { size: 48, style: "color: var(--text-secondary); opacity: 0.3; margin-bottom: 1rem;" }
                        span {
                            class: "text-xs text-[var(--text-secondary)]",
                            "Audio stream not active"
                        }
                        span {
                            class: "text-[10px] text-[var(--text-secondary)] opacity-60 mt-1",
                            "Select an input and click Listen"
                        }
                    }
                }
            }
        }
    }
}
