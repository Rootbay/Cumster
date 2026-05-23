use dioxus::prelude::*;
use lucide_dioxus::{Mic, MicOff, Radio, Play, Square};

#[component]
pub fn AudioVisualizer(
    is_listening: Signal<bool>,
    audio_devices_empty: bool,
    on_start_audio: EventHandler<()>,
    on_stop_audio: EventHandler<()>,
) -> Element {
    rsx! {
        // Panel 2: Live Stream Output & Visualizer
        div {
            style: "background: rgba(15, 23, 42, 0.35); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 12px; padding: 2rem 1.25rem; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 2rem; flex: 1;",
            
            // Main visual micro-pulsing core
            div {
                style: "position: relative; width: 120px; height: 120px; display: flex; align-items: center; justify-content: center;",
                
                // Pulsing outer glow ring driven by JS
                div {
                    id: "audio-pulse-ring",
                    style: "position: absolute; inset: 0; border-radius: 50%; background: rgba(217, 119, 6, 0.15); transform: scale(1); opacity: 0; transition: transform 0.08s ease-out, opacity 0.08s ease-out; pointer-events: none;"
                }
                
                // Inner solid visual shell
                div {
                    style: if is_listening() {
                        "position: relative; width: 88px; height: 88px; border-radius: 50%; background: rgba(217, 119, 6, 0.1); border: 2px dashed rgba(217, 119, 6, 0.4); display: flex; align-items: center; justify-content: center; color: #d97706; transition: all 0.3s;"
                    } else {
                        "position: relative; width: 88px; height: 88px; border-radius: 50%; background: rgba(255, 255, 255, 0.02); border: 2px dashed rgba(255, 255, 255, 0.1); display: flex; align-items: center; justify-content: center; color: #475569; transition: all 0.3s;"
                    },
                    if is_listening() {
                        Mic { size: 36, class: "animate-pulse" }
                    } else {
                        MicOff { size: 36 }
                    }
                }
                
                // Small live indicator
                if is_listening() {
                    div {
                        style: "position: absolute; top: 12px; right: 12px; display: flex; align-items: center; justify-content: center; width: 22px; height: 22px; border-radius: 50%; background: #10b981; border: 3px solid #0f172a; color: white;",
                        Radio { size: 10 }
                    }
                }
            }
            
            // VU volume meter bar
            div {
                style: "width: 100%; max-width: 380px; display: flex; flex-direction: column; gap: 8px;",
                div {
                    style: "display: flex; justify-content: space-between; align-items: center;",
                    span { style: "font-size: 0.72rem; font-weight: 600; color: #64748b; text-transform: uppercase; letter-spacing: 0.5px;", "Signal Amplitude (VU)" }
                    span { 
                        id: "standalone-vu-value",
                        style: "font-size: 0.75rem; font-weight: 700; color: #d97706;", 
                        "0%" 
                    }
                }
                
                // Bar track
                div {
                    style: "width: 100%; height: 8px; background: rgba(0, 0, 0, 0.4); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 9999px; overflow: hidden; position: relative;",
                    // Dynamic bar fill driven by JS
                    div {
                        id: "standalone-vu-fill",
                        style: "width: 0%; height: 100%; background: linear-gradient(90deg, #10b981 0%, #34d399 100%); border-radius: 9999px; transition: width 0.06s ease-out, background 0.15s ease-out;"
                    }
                }
            }
            
            // Large play/stop button triggers
            div {
                style: "display: flex; justify-content: center;",
                if !is_listening() {
                    button {
                        style: "display: inline-flex; align-items: center; gap: 10px; padding: 0.8rem 2.2rem; border-radius: 9999px; background: #d97706; border: none; color: white; font-size: 0.95rem; font-weight: 600; cursor: pointer; transition: all 0.2s; hover:background: #b45309; hover:scale: 1.03; box-shadow: 0 6px 20px -4px rgba(217, 119, 6, 0.35);",
                        disabled: audio_devices_empty,
                        opacity: if audio_devices_empty { "0.5" } else { "1" },
                        onclick: move |_| on_start_audio.call(()),
                        Play { size: 16 }
                        "Start Streaming"
                    }
                } else {
                    button {
                        style: "display: inline-flex; align-items: center; gap: 10px; padding: 0.8rem 2.2rem; border-radius: 9999px; background: #ef4444; border: none; color: white; font-size: 0.95rem; font-weight: 600; cursor: pointer; transition: all 0.2s; hover:background: #dc2626; hover:scale: 1.03; box-shadow: 0 6px 20px -4px rgba(239, 68, 68, 0.35);",
                        onclick: move |_| on_stop_audio.call(()),
                        Square { size: 16 }
                        "Stop Streaming"
                    }
                }
            }
        }
    }
}
