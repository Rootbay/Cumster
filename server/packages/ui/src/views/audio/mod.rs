use crate::auth_state::AuthState;
use dioxus::prelude::*;
use lucide_dioxus::Mic;
use shared::models::audio::{AudioAction, AudioDevice, AudioResponse};



#[component]
pub fn AudioManager(hwid: String) -> Element {
    let auth = use_context::<AuthState>();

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
            style: "display: flex; flex-direction: column; width: 100%; height: 100%; padding: 0; background: transparent; color: #f1f5f9; font-family: 'Inter', sans-serif; gap: 1.5rem; overflow-y: auto; box-sizing: border-box;",
            
            // Header Section
            div { 
                style: "display: flex; align-items: center; justify-content: space-between; border-bottom: 1px solid rgba(255, 255, 255, 0.05); padding-bottom: 1rem;",
                div {
                    style: "display: flex; align-items: center; gap: 12px;",
                    div {
                        style: "background: rgba(217, 119, 6, 0.12); border: 1px solid rgba(217, 119, 6, 0.25); border-radius: 8px; width: 40px; height: 40px; display: flex; align-items: center; justify-content: center; color: #d97706;",
                        Mic { size: 20 }
                    }
                    div {
                        h2 { style: "margin: 0; font-size: 1.25rem; font-weight: 700; letter-spacing: -0.3px; color: #f8fafc;", "Audio Stream Monitor" }
                        p { style: "margin: 2px 0 0 0; font-size: 0.78rem; color: #64748b;", "Real-time microphone & output streaming capture" }
                    }
                }
                
                // Active Status Badge
                div {
                    style: "display: flex; align-items: center; gap: 8px; padding: 0.4rem 0.85rem; border-radius: 9999px; background: rgba(15, 23, 42, 0.6); border: 1px solid rgba(255, 255, 255, 0.05); font-size: 0.8rem; font-weight: 500;",
                    div {
                        style: if is_listening() {
                            "width: 8px; height: 8px; border-radius: 50%; background: #10b981; box-shadow: 0 0 8px #10b981; animation: pulse 1.5s infinite;"
                        } else {
                            "width: 8px; height: 8px; border-radius: 50%; background: #64748b;"
                        }
                    }
                    span { style: "color: #94a3b8;",
                        if is_listening() { "Stream Active" } else { "Idle" }
                    }
                }
            }

            // Quick Status Msg
            if let Some(msg) = status_msg() {
                div {
                    style: if is_error() {
                        "padding: 0.75rem 1rem; border-radius: 8px; background: rgba(239, 68, 68, 0.08); border: 1px solid rgba(239, 68, 68, 0.2); color: #f87171; font-size: 0.85rem; font-weight: 500;"
                    } else {
                        "padding: 0.75rem 1rem; border-radius: 8px; background: rgba(217, 119, 6, 0.08); border: 1px solid rgba(217, 119, 6, 0.2); color: #f59e0b; font-size: 0.85rem; font-weight: 500;"
                    },
                    "{msg}"
                }
            }

            div {
                style: "background: rgba(15, 23, 42, 0.35); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 12px; padding: 1.5rem; display: flex; flex-direction: column; gap: 1.5rem;",
                
                div {
                    style: "display: grid; grid-template-columns: 1fr 1fr; gap: 1.5rem;",
                    // Input Dropdown
                    div {
                        style: "display: flex; flex-direction: column; gap: 8px;",
                        label { 
                            style: "font-size: 0.85rem; font-weight: 600; color: #cbd5e1; display: flex; align-items: center; gap: 8px; cursor: pointer;",
                            input {
                                type: "radio",
                                name: "stream_target",
                                checked: stream_input_selected(),
                                onchange: move |_| stream_input_selected.set(true),
                            }
                            "Microphone (Input)" 
                        }
                        select {
                            class: "premium-select",
                            disabled: is_listening(),
                            onchange: move |evt| { selected_input.set(Some(evt.value())); },
                            if audio_devices.read().is_empty() {
                                option { value: "", "Loading devices..." }
                            } else {
                                for dev in audio_devices.read().iter().filter(|d| d.is_input) {
                                    option {
                                        value: "{dev.name}",
                                        selected: selected_input.read().as_deref() == Some(dev.name.as_str()),
                                        "{dev.name}"
                                    }
                                }
                            }
                        }
                    }
                    
                    // Output Dropdown
                    div {
                        style: "display: flex; flex-direction: column; gap: 8px;",
                        label { 
                            style: "font-size: 0.85rem; font-weight: 600; color: #cbd5e1; display: flex; align-items: center; gap: 8px; cursor: pointer;",
                            input {
                                type: "radio",
                                name: "stream_target",
                                checked: !stream_input_selected(),
                                onchange: move |_| stream_input_selected.set(false),
                            }
                            "System Audio (Output)" 
                        }
                        select {
                            class: "premium-select",
                            disabled: is_listening(),
                            onchange: move |evt| { selected_output.set(Some(evt.value())); },
                            if audio_devices.read().is_empty() {
                                option { value: "", "Loading devices..." }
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
                }

                // Listen Actions
                div {
                    style: "display: flex; justify-content: center; gap: 1rem; margin-top: 1rem;",
                    if !is_listening() {
                        button {
                            style: "padding: 0.7rem 3rem; border-radius: 8px; background: #d97706; border: none; color: white; font-size: 0.95rem; font-weight: 600; cursor: pointer; transition: all 0.2s;",
                            disabled: audio_devices.read().is_empty(),
                            opacity: if audio_devices.read().is_empty() { "0.5" } else { "1" },
                            onclick: move |_| {
                                if stream_input_selected() {
                                    if let Some(name) = selected_input.read().clone() {
                                        start_audio_btn(name, true);
                                    }
                                } else {
                                    if let Some(name) = selected_output.read().clone() {
                                        start_audio_btn(name, false);
                                    }
                                }
                            },
                            "Listen"
                        }
                    } else {
                        button {
                            style: "padding: 0.7rem 3rem; border-radius: 8px; background: #ef4444; border: none; color: white; font-size: 0.95rem; font-weight: 600; cursor: pointer; transition: all 0.2s;",
                            onclick: move |_| stop_audio(),
                            "Stop Stream"
                        }
                    }
                }
            }
        }
    }
}
