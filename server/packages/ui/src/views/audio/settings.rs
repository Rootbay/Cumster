use dioxus::prelude::*;
use lucide_dioxus::{RefreshCw, Settings2};
use shared::models::audio::AudioDevice;

#[component]
pub fn CaptureSettings(
    audio_devices: Signal<Vec<AudioDevice>>,
    mut selected_device: Signal<Option<String>>,
    loading_devices: Signal<bool>,
    is_listening: Signal<bool>,
    on_fetch_devices: EventHandler<()>,
) -> Element {
    // Memoize the expensive formatting step so it only runs when devices change.
    // Use `.read()` to avoid cloning the underlying `Vec` on recalculations.
    let display_devs = use_memo(move || {
        audio_devices
            .read()
            .iter()
            .map(|dev| {
                let dev_type = if dev.is_input { "🎤 [Input] " } else { "🎧 [Output] " };
                let dev_default = if dev.is_default { " (Default)" } else { "" };
                let display = format!("{}{}{}", dev_type, dev.name, dev_default);
                let combo_val = format!("{}:{}", dev.is_input, dev.name);
                (combo_val, display)
            })
            .collect::<Vec<_>>()
    });

    rsx! {
        // Panel 1: Device Configuration
        div {
            style: "background: rgba(15, 23, 42, 0.35); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 12px; padding: 1.25rem; display: flex; flex-direction: column; gap: 1rem;",
            
            div {
                style: "display: flex; align-items: center; gap: 8px;",
                Settings2 { size: 16, class: "text-amber-500" }
                h3 { style: "margin: 0; font-size: 0.95rem; font-weight: 600; color: #cbd5e1;", "Capture Settings" }
            }
            
            div {
                style: "display: flex; flex-direction: column; gap: 6px;",
                label { style: "font-size: 0.75rem; font-weight: 600; color: #64748b; text-transform: uppercase; letter-spacing: 0.5px;", "Target Audio Device" }
                
                div {
                    style: "display: flex; gap: 8px;",
                    select {
                        class: "premium-select",
                        style: "flex: 1;",
                        disabled: is_listening(),
                        onchange: move |evt| {
                            selected_device.set(Some(evt.value()));
                        },
                        if audio_devices.read().is_empty() {
                            option { value: "", "No remote devices discovered" }
                        } else {
                            for (combo_val, display) in display_devs.read().iter() {
                                option {
                                    value: "{combo_val}",
                                    selected: selected_device.read().as_deref() == Some(combo_val.as_str()),
                                    "{display}"
                                }
                            }
                        }
                    }
                    
                    button {
                        class: "hover:bg-white/5 hover:text-slate-100 transition-all duration-200",
                        style: "display: flex; align-items: center; justify-content: center; width: 36px; height: 36px; background: rgba(255, 255, 255, 0.03); border: 1px solid rgba(255, 255, 255, 0.08); border-radius: 6px; color: #94a3b8; cursor: pointer;",
                        disabled: is_listening() || loading_devices(),
                        opacity: if is_listening() || loading_devices() { "0.4" } else { "1" },
                        onclick: move |_| on_fetch_devices.call(()),
                        RefreshCw { size: 14, class: if loading_devices() { "animate-spin" } else { "" } }
                    }
                }
            }
        }
    }
}
