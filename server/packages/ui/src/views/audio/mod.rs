use crate::auth_state::AuthState;
use crate::tab_state::TabState;
use crate::components::dropdown::{Dropdown, DropdownOption};
use dioxus::prelude::*;
use lucide_dioxus::{Mic, MicOff, Square, ChevronDown, Volume2, Settings2};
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
                                                                  const vuCore = document.getElementById("standalone-vu-core");
                                                                  const vuRing1 = document.getElementById("standalone-vu-ring-1");
                                                                  const vuRing2 = document.getElementById("standalone-vu-ring-2");
                                                                  const vuRing3 = document.getElementById("standalone-vu-ring-3");
                                                                  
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
                                                                  if (vuCore) {{
                                                                      const scale = 1.0 + (rms * 1.3);
                                                                      const glow = Math.min(30, 10 + (rms * 100));
                                                                      vuCore.style.transform = "scale(" + scale + ")";
                                                                      vuCore.style.boxShadow = "0 0 " + glow + "px rgba(255, 123, 36, " + Math.min(1.0, 0.4 + (rms * 3)) + ")";
                                                                  }}
                                                                  if (vuRing1) {{
                                                                      const scale = 1.0 + (rms * 1.5);
                                                                      vuRing1.style.transform = "scale(" + scale + ")";
                                                                      vuRing1.style.opacity = Math.min(0.8, 0.2 + (rms * 2.5)).toString();
                                                                  }}
                                                                  if (vuRing2) {{
                                                                      const scale = 1.0 + (rms * 2.0);
                                                                      vuRing2.style.transform = "scale(" + scale + ")";
                                                                      vuRing2.style.opacity = Math.min(0.6, 0.1 + (rms * 1.8)).toString();
                                                                  }}
                                                                  if (vuRing3) {{
                                                                      const scale = 1.0 + (rms * 2.6);
                                                                      vuRing3.style.transform = "scale(" + scale + ")";
                                                                      vuRing3.style.opacity = Math.min(0.4, 0.05 + (rms * 1.2)).toString();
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
                                                              const vuCore = document.getElementById("standalone-vu-core");
                                                              const vuRing1 = document.getElementById("standalone-vu-ring-1");
                                                              const vuRing2 = document.getElementById("standalone-vu-ring-2");
                                                              const vuRing3 = document.getElementById("standalone-vu-ring-3");
                                                              if (meterBar) meterBar.style.width = "0%";
                                                              if (meterValue) meterValue.textContent = "0%";
                                                              if (vuCore) {{
                                                                  vuCore.style.transform = "scale(1)";
                                                                  vuCore.style.boxShadow = "0 0 10px rgba(255, 123, 36, 0.4)";
                                                              }}
                                                              if (vuRing1) {{
                                                                  vuRing1.style.transform = "scale(1)";
                                                                  vuRing1.style.opacity = "0";
                                                              }}
                                                              if (vuRing2) {{
                                                                  vuRing2.style.transform = "scale(1)";
                                                                  vuRing2.style.opacity = "0";
                                                              }}
                                                              if (vuRing3) {{
                                                                  vuRing3.style.transform = "scale(1)";
                                                                  vuRing3.style.opacity = "0";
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

    let type_options = vec![
        DropdownOption::new("input", "Microphone"),
        DropdownOption::new("output", "System Audio"),
    ];

    let selected_type_id = if stream_input_selected() { "input" } else { "output" };

    let device_options: Vec<DropdownOption> = if audio_devices.read().is_empty() {
        vec![DropdownOption::new("", "Loading devices...")]
    } else if stream_input_selected() {
        audio_devices.read().iter().filter(|d| d.is_input).map(|d| {
            DropdownOption::new(d.name.clone(), d.name.clone())
        }).collect()
    } else {
        audio_devices.read().iter().filter(|d| !d.is_input).map(|d| {
            DropdownOption::new(d.name.clone(), d.name.clone())
        }).collect()
    };

    let selected_device_id = if stream_input_selected() {
        selected_input().unwrap_or_default()
    } else {
        selected_output().unwrap_or_default()
    };

    rsx! {
        div {
            class: "h-full flex flex-col font-['Inter'] text-[var(--text-primary)] bg-[#0a0a0f]",
            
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
                        // Type Selection Dropdown (Mic vs System Audio)
                        Dropdown {
                            options: type_options,
                            selected_id: selected_type_id.to_string(),
                            button_class: "flex items-center justify-center h-6 px-1.5 rounded transition-colors text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] font-medium text-[11px] gap-1.5".to_string(),
                            custom_button_content: rsx! { 
                                div { class: "flex items-center gap-1",
                                    Settings2 { size: 13 }
                                    ChevronDown { size: 12, class: "opacity-60" }
                                }
                            },
                            menu_width: "150px".to_string(),
                            on_select: move |id: String| {
                                if id == "input" {
                                    stream_input_selected.set(true);
                                } else {
                                    stream_input_selected.set(false);
                                }
                            }
                        }
                        
                        // Device Dropdown
                        Dropdown {
                            options: device_options,
                            selected_id: selected_device_id.clone(),
                            button_class: "flex items-center justify-center h-6 px-1.5 rounded transition-colors text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]".to_string(),
                            custom_button_content: rsx! { 
                                div { class: "flex items-center gap-1",
                                    if stream_input_selected() {
                                        Mic { size: 13 }
                                    } else {
                                        Volume2 { size: 13 }
                                    }
                                    ChevronDown { size: 12, class: "opacity-60" }
                                }
                            },
                            menu_width: "250px".to_string(),
                            disabled: audio_devices.read().is_empty(),
                            on_select: move |id: String| {
                                if stream_input_selected() {
                                    selected_input.set(Some(id));
                                } else {
                                    selected_output.set(Some(id));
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
                    
                    div { class: "w-[1px] h-3.5 mx-1 bg-[var(--border-subtle)]" }
                    
                    // Listen/Stop Toggle Button
                    button {
                        class: if is_listening() {
                            "flex items-center h-6 px-2.5 rounded transition-colors text-[var(--accent)] bg-[var(--surface-hover)] border border-[var(--accent)]/20 text-[11px] font-medium gap-1.5 cursor-pointer"
                        } else {
                            "flex items-center h-6 px-2.5 rounded transition-colors text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--text-primary)] border border-transparent text-[11px] font-medium gap-1.5 cursor-pointer"
                        },
                        title: if is_listening() { "Stop Listening" } else { "Start Listening" },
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

            // Stream Visualizer
            div {
                class: "flex-1 flex flex-col items-center justify-center p-4 bg-[#0a0a0f]",
                
                div {
                    class: "relative rounded-xl overflow-hidden flex flex-col items-center justify-center border border-[var(--border-subtle)] bg-[#111118]",
                    style: "width: 100%; max-width: 600px; height: 300px;",
                    
                    if is_listening() {
                        // Concentric visualizer wrapper
                        div {
                            class: "relative flex items-center justify-center w-36 h-36 mb-4 z-10",
                            
                            // Ring 3 (Outer)
                            div {
                                id: "standalone-vu-ring-3",
                                class: "absolute rounded-full border border-[var(--accent)]/10 transition-all duration-[50ms]",
                                style: "width: 144px; height: 144px; opacity: 0; transform: scale(1);"
                            }
                            // Ring 2 (Middle)
                            div {
                                id: "standalone-vu-ring-2",
                                class: "absolute rounded-full border border-[var(--accent)]/20 transition-all duration-[50ms]",
                                style: "width: 108px; height: 108px; opacity: 0; transform: scale(1);"
                            }
                            // Ring 1 (Inner)
                            div {
                                id: "standalone-vu-ring-1",
                                class: "absolute rounded-full border border-[var(--accent)]/30 transition-all duration-[50ms]",
                                style: "width: 72px; height: 72px; opacity: 0; transform: scale(1);"
                            }
                            
                            // Core glowing orb
                            div {
                                id: "standalone-vu-core",
                                class: "rounded-full transition-all duration-[50ms] z-10",
                                style: "width: 40px; height: 40px; background: radial-gradient(circle, var(--accent) 0%, rgba(255, 123, 36, 0.4) 100%); box-shadow: 0 0 10px rgba(255, 123, 36, 0.4);"
                            }
                        }
                        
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
            
            // Status bar
            div {
                class: "flex items-center justify-between px-3 py-1.5 bg-[var(--surface-glass)] border-t border-[var(--border-subtle)]",
                div { class: "flex items-center gap-3",
                    span { class: "font-mono text-[10px]", style: if is_listening() { "color: var(--status-online);" } else { "color: var(--text-secondary);" },
                        if is_listening() { "● Connected" } else { "○ Disconnected" }
                    }
                    if is_listening() {
                        div { class: "w-[1px] h-3 mx-1 bg-[var(--border-subtle)]" }
                        span { class: "font-mono text-[10px] text-[var(--text-secondary)]",
                            if stream_input_selected() { "Microphone" } else { "System Audio" }
                        }
                        div { class: "w-[1px] h-3 mx-1 bg-[var(--border-subtle)]" }
                        span { class: "font-mono text-[10px] text-[var(--text-secondary)]",
                            "{selected_device_id}"
                        }
                    }
                }
                span { class: "font-mono text-[10px] text-[var(--text-secondary)] flex items-center gap-1.5",
                    if loading_devices() {
                        div { class: "w-3 h-3 rounded-full border border-t-transparent border-[var(--accent)] animate-spin" }
                        span { "Loading hardware..." }
                    } else if let Some(msg) = status_msg() {
                        span {
                            class: if is_error() { "text-red-400 font-semibold" } else { "text-amber-400" },
                            "{msg}"
                        }
                    } else {
                        span { if is_listening() { "Streaming" } else { "Idle" } }
                    }
                }
            }
        }
    }
}
