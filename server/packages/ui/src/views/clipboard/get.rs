use dioxus::prelude::*;
use lucide_dioxus::{ClipboardCopy, RefreshCw, Timer};

#[component]
pub fn GetSection(
    remote_text: String,
    loading: bool,
    auto_get_enabled: Signal<bool>,
    auto_get_interval: Signal<i32>,
    on_get_text: EventHandler<()>,
    on_copy_to_operator: EventHandler<()>,
) -> Element {
    rsx! {
        div {
            style: "display: flex; flex-direction: column; gap: 0.75rem; background: rgba(15, 23, 42, 0.3); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 12px; padding: 1.5rem; height: 100%; box-sizing: border-box; overflow-y: auto;",
            
            div { style: "display: flex; flex-direction: column; gap: 4px;",
                span { style: "font-size: 1rem; font-weight: 700; color: #f8fafc; letter-spacing: -0.01em;",
                    "Get (Read from Client)"
                }
                span { style: "font-size: 0.8rem; color: #64748b;",
                    "Read the text currently copied on the target device's clipboard."
                }
            }
            
            textarea {
                class: "premium-input premium-input-mono",
                style: "width: 100%; flex: 1; min-height: 120px; padding: 1rem; font-size: 0.9rem; line-height: 1.5; resize: none;",
                readonly: true,
                placeholder: "No remote clipboard text retrieved yet. Click 'Get Client Clipboard' below to read.",
                value: "{remote_text}",
            }
            
            div { style: "display: flex; gap: 10px; margin-top: 0.25rem;",
                button {
                    style: "flex: 1; display: inline-flex; align-items: center; justify-content: center; gap: 8px; padding: 0.75rem 1rem; border-radius: 8px; background: #d97706; border: none; color: white; font-size: 0.88rem; font-weight: 600; cursor: pointer; transition: all 0.2s; hover:background: #b45309; box-shadow: 0 4px 12px rgba(217, 119, 6, 0.15);",
                    onclick: move |_| on_get_text.call(()),
                    disabled: loading,
                    RefreshCw { size: 16 }
                    "Get Client Clipboard"
                }
                button {
                    style: "display: inline-flex; align-items: center; justify-content: center; gap: 8px; padding: 0.75rem 1.25rem; border-radius: 8px; background: rgba(255,255,255,0.03); border: 1px solid rgba(255,255,255,0.08); color: #cbd5e1; font-size: 0.88rem; font-weight: 600; cursor: pointer; transition: all 0.2s; hover:background: rgba(255,255,255,0.08);",
                    onclick: move |_| on_copy_to_operator.call(()),
                    disabled: remote_text.is_empty(),
                    ClipboardCopy { size: 16 }
                    "Copy to Operator"
                }
            }
            
            // Automated monitoring divider
            div {
                style: "margin-top: 0.75rem; border-top: 1px solid rgba(255, 255, 255, 0.05); padding-top: 1rem;",
            }
            
            // Automated monitoring section (Card layout)
            div {
                class: if auto_get_enabled() { "clipper-card card-active-amber" } else { "clipper-card" },
                
                div { style: "display: flex; align-items: center; justify-content: space-between;",
                    div { style: "display: flex; align-items: center; gap: 8px;",
                        span { style: format!("display: flex; align-items: center; color: {}; transition: color 0.3s;", if auto_get_enabled() { "#fbbf24" } else { "#64748b" }),
                            Timer { size: 16 }
                        }
                        span { style: "font-size: 0.85rem; font-weight: 600; color: #f8fafc; letter-spacing: 0.02em;",
                            "Automated Monitoring"
                        }
                    }
                    span {
                        style: format!(
                            "display: inline-flex; align-items: center; gap: 6px; padding: 0.25rem 0.6rem; border-radius: 6px; font-size: 0.72rem; font-weight: 700; transition: all 0.3s; {}",
                            if auto_get_enabled() { "background: rgba(217, 119, 6, 0.15); color: #fbbf24; border: 1px solid rgba(217, 119, 6, 0.25);" }
                            else { "background: rgba(255,255,255,0.03); color: #64748b; border: 1px solid rgba(255,255,255,0.05);" }
                        ),
                        if auto_get_enabled() {
                            span {
                                style: "width: 6px; height: 6px; border-radius: 50%; background: #fbbf24;",
                                class: "pulse-glow-amber"
                            }
                        }
                        if !auto_get_enabled() {
                            span {
                                style: "width: 6px; height: 6px; border-radius: 50%; background: #64748b;",
                            }
                        }
                        if auto_get_enabled() {
                            "ACTIVE"
                        } else {
                            "INACTIVE"
                        }
                    }
                }
                
                div { style: "display: flex; align-items: center; justify-content: space-between; margin-top: 0.25rem;",
                    div { style: "display: flex; align-items: center; gap: 10px;",
                        label {
                            class: "switch-container",
                            input {
                                r#type: "checkbox",
                                class: "switch-input",
                                checked: auto_get_enabled(),
                                onchange: move |e| auto_get_enabled.set(e.value().parse::<bool>().unwrap_or(false)),
                            }
                            span {
                                class: "switch-track",
                                span {
                                    class: "switch-thumb"
                                }
                            }
                        }
                        span { style: "font-size: 0.85rem; font-weight: 500; color: #cbd5e1;", "Enable Auto-Get Interval" }
                    }
                    div { style: "display: flex; align-items: center; gap: 8px;",
                        span { style: "font-size: 0.8rem; color: #64748b;", "Interval:" }
                        div { style: "display: flex; align-items: center; background: var(--input-bg); border: 1px solid var(--border); border-radius: 6px; padding: 0.25rem 0.5rem; transition: border-color 0.3s; focus-within:border-color: var(--accent); focus-within:box-shadow: 0 0 8px var(--accent-glow);",
                            input {
                                r#type: "number",
                                style: "width: 40px; background: transparent; border: none; color: white; text-align: center; font-family: monospace; font-size: 0.85rem; outline: none;",
                                min: "2",
                                value: "{auto_get_interval}",
                                disabled: !auto_get_enabled(),
                                oninput: move |e| {
                                    if let Ok(val) = e.value().parse::<i32>() {
                                        auto_get_interval.set(val.max(2));
                                    }
                                }
                            }
                            span { style: "font-size: 0.8rem; color: #64748b; margin-left: 2px;", "s" }
                        }
                    }
                }

                // Animated Oscilloscope Polling Wave
                if auto_get_enabled() {
                    div {
                        style: "display: flex; flex-direction: column; gap: 4px; margin-top: 0.5rem; background: rgba(10, 15, 26, 0.4); border-radius: 8px; border: 1px solid rgba(217, 119, 6, 0.15); padding: 0.5rem; overflow: hidden;",
                        div { style: "display: flex; align-items: center; justify-content: space-between;",
                            span { style: "font-size: 0.65rem; font-weight: 700; color: #d97706; letter-spacing: 0.05em; text-transform: uppercase;",
                                "Telemetry Signal"
                            }
                            span { style: "font-size: 0.62rem; font-family: monospace; color: #a16207;",
                                "CYCLE ACTIVE: {auto_get_interval}s"
                            }
                        }
                        svg {
                            style: "width: 100%; height: 26px; color: #fbbf24; margin-top: 2px;",
                            view_box: "0 0 120 20",
                            preserve_aspect_ratio: "none",
                            path {
                                class: "oscilloscope-wave",
                                stroke: "currentColor",
                                stroke_width: "1.5",
                                fill: "none",
                                d: "M 0 10 L 25 10 L 30 2 L 35 18 L 40 10 L 75 10 L 80 4 L 85 16 L 90 10 L 120 10"
                            }
                        }
                    }
                }
            }
        }
    }
}
