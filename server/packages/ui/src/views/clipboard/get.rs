use dioxus::prelude::*;
use lucide_dioxus::{ClipboardCopy, RefreshCw, Timer, Notebook, Clipboard};

#[component]
pub fn GetSection(
    remote_text: String,
    loading: bool,
    auto_get_enabled: Signal<bool>,
    auto_get_interval: Signal<i32>,
    clipboard_history: Signal<Vec<(String, String)>>,
    on_get_text: EventHandler<()>,
    on_copy_to_operator: EventHandler<()>,
    on_restore_history: EventHandler<String>,
) -> Element {
    rsx! {
        div {
            class: "glass-panel",
            style: "display: flex; flex-direction: column; gap: 12px; padding: 20px; height: 100%; box-sizing: border-box; overflow-y: auto; border-radius: 4px;",
            
            div { style: "display: flex; flex-direction: column; gap: 2px;",
                span { style: "font-size: 13px; font-weight: 600; color: var(--text-primary); letter-spacing: -0.01em;",
                    "Get (Read from Client)"
                }
                span { style: "font-size: 11px; color: var(--text-secondary);",
                    "Read and log the text currently copied on the target device's clipboard."
                }
            }
            
            // Monospace Stream Monitor
            div {
                style: "position: relative; flex: 1; min-height: 120px; display: flex; flex-direction: column;",
                textarea {
                    class: "premium-text-input font-mono",
                    style: "width: 100%; flex: 1; padding: 12px; font-size: 12px; line-height: 1.5; resize: none; border-radius: 4px; background: rgba(0,0,0,0.3); border: 1px solid var(--border-subtle); color: var(--text-primary);",
                    readonly: true,
                    placeholder: "No remote clipboard text retrieved yet. Click 'Get Client Clipboard' below to read.",
                    value: "{remote_text}",
                }
                div {
                    style: "position: absolute; right: 10px; bottom: 10px; font-size: 8px; font-family: monospace; color: var(--text-secondary); letter-spacing: 0.1em; opacity: 0.4; user-select: none;",
                    "LIVE MONITOR STREAM"
                }
            }
            
            // Official branded buttons
            div { style: "display: flex; gap: 10px; margin-top: 4px;",
                button {
                    class: "btn-premium-primary",
                    style: "flex: 1;",
                    onclick: move |_| on_get_text.call(()),
                    disabled: loading,
                    RefreshCw { 
                        size: 13, 
                        class: if loading { "animate-spin" } else { "" }
                    }
                    "Get Client Clipboard"
                }
                button {
                    class: "btn-premium-secondary",
                    onclick: move |_| on_copy_to_operator.call(()),
                    disabled: remote_text.is_empty(),
                    ClipboardCopy { size: 13 }
                    "Copy to Operator"
                }
            }
            
            // Clipboard History Ledger
            div {
                style: "display: flex; flex-direction: column; gap: 8px; height: 200px; margin-top: 8px; border-top: 1px solid var(--border-subtle); padding-top: 12px; overflow: hidden;",
                div {
                    style: "display: flex; align-items: center; justify-content: space-between;",
                    div { style: "display: flex; align-items: center; gap: 8px;",
                        Notebook { size: 14, style: "color: var(--accent);" }
                        span { style: "font-size: 12px; font-weight: 600; color: var(--text-primary); letter-spacing: 0.02em;",
                            "Clipboard Capture History Ledger"
                        }
                    }
                    span { style: "font-size: 10px; font-family: monospace; color: var(--text-secondary);",
                        "{clipboard_history.read().len()} CACHED"
                    }
                }
                
                div {
                    style: "flex: 1; overflow-y: auto; display: flex; flex-direction: column; gap: 6px; padding-right: 4px;",
                    if clipboard_history.read().is_empty() {
                        div {
                            style: "display: flex; flex-direction: column; justify-content: center; align-items: center; height: 100%; min-height: 100px; color: var(--text-secondary); opacity: 0.4; gap: 6px;",
                            Clipboard { size: 20 }
                            span { style: "font-size: 11px;", "Awaiting initial clipboard capture..." }
                        }
                    } else {
                        for (timestamp, text) in clipboard_history.read().clone() {
                            div {
                                class: "client-row",
                                style: "display: flex; align-items: center; justify-content: space-between; padding: 6px 10px; border: 1px solid var(--border-subtle); border-radius: 4px; background: rgba(0,0,0,0.15); transition: all 0.2s;",
                                div {
                                    style: "display: flex; flex-direction: column; gap: 2px; flex: 1; min-width: 0; padding-right: 12px;",
                                    span { style: "font-size: 9px; font-family: monospace; color: var(--text-secondary);", "[{timestamp}]" }
                                    span { 
                                        style: "font-size: 11px; font-family: monospace; color: var(--text-primary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis;",
                                        "{text}"
                                    }
                                }
                                div {
                                    style: "display: flex; gap: 4px; shrink-0;",
                                    button {
                                        class: "text-[10px] font-medium text-[var(--accent)] hover:text-white bg-transparent border border-[var(--border-subtle)] hover:bg-[var(--accent-dim)] px-2 py-0.5 rounded cursor-pointer transition-all",
                                        title: "Load into manual writer",
                                        onclick: {
                                            let text_clone = text.clone();
                                            move |_| on_restore_history.call(text_clone.clone())
                                        },
                                        "Load"
                                    }
                                    button {
                                        class: "text-[10px] font-medium text-emerald-400 hover:text-white bg-transparent border border-[var(--border-subtle)] hover:bg-emerald-500/10 px-2 py-0.5 rounded cursor-pointer transition-all",
                                        title: "Copy to operator",
                                        onclick: {
                                            let text_clone = text.clone();
                                            move |_| {
                                                let js = format!("navigator.clipboard.writeText({:?});", text_clone);
                                                let _ = document::eval(&js);
                                            }
                                        },
                                        "Copy"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            
            // Automated monitoring divider
            div {
                style: "border-top: 1px solid var(--border-subtle); padding-top: 8px;",
            }
            
            // Automated monitoring section (Card layout)
            div {
                class: if auto_get_enabled() { "clipper-card card-active-amber" } else { "clipper-card" },
                style: "border-radius: 4px; padding: 12px; gap: 10px;",
                
                div { style: "display: flex; align-items: center; justify-content: space-between;",
                    div { style: "display: flex; align-items: center; gap: 8px;",
                        span { style: format!("display: flex; align-items: center; color: {}; transition: color 0.3s;", if auto_get_enabled() { "var(--accent)" } else { "var(--text-secondary)" }),
                            Timer { size: 14 }
                        }
                        span { style: "font-size: 12px; font-weight: 600; color: var(--text-primary); letter-spacing: 0.02em;",
                            "Automated Monitoring"
                        }
                    }
                    span {
                        style: format!(
                            "display: inline-flex; align-items: center; gap: 6px; padding: 3px 8px; border-radius: 4px; font-size: 10px; font-weight: 700; transition: all 0.3s; {}",
                            if auto_get_enabled() { "background: rgba(255, 123, 36, 0.15); color: var(--accent); border: 1px solid rgba(255, 123, 36, 0.25);" }
                            else { "background: rgba(255,255,255,0.03); color: var(--text-secondary); border: 1px solid var(--border-subtle);" }
                        ),
                        if auto_get_enabled() {
                            span {
                                style: "width: 5px; height: 5px; border-radius: 50%; background: var(--accent); box-shadow: 0 0 6px var(--accent); animation: premium-fade 1.2s infinite ease-in-out;",
                            }
                        }
                        if !auto_get_enabled() {
                            span {
                                style: "width: 5px; height: 5px; border-radius: 50%; background: var(--text-secondary);",
                            }
                        }
                        if auto_get_enabled() {
                            "ACTIVE"
                        } else {
                            "INACTIVE"
                        }
                    }
                }
                
                // Sleek rounded slide switch
                div { style: "display: flex; align-items: center; justify-content: space-between;",
                    div { style: "display: flex; align-items: center; gap: 10px;",
                        label {
                            class: "switch-container",
                            input {
                                r#type: "checkbox",
                                class: "switch-input",
                                checked: auto_get_enabled(),
                                onchange: move |_| auto_get_enabled.toggle(),
                            }
                            span {
                                class: "switch-track",
                                span {
                                    class: "switch-thumb",
                                }
                            }
                        }
                        span { style: "font-size: 11px; font-weight: 500; color: var(--text-primary);", "Enable Auto-Get" }
                    }
                    div { style: "display: flex; align-items: center; gap: 8px;",
                        span { style: "font-size: 11px; color: var(--text-secondary);", "Interval:" }
                        div { 
                            style: "display: flex; align-items: center; background: rgba(0,0,0,0.2); border: 1px solid var(--border-subtle); border-radius: 4px; padding: 2px 8px; transition: border-color 0.3s; focus-within:border-color: var(--accent);",
                            input {
                                r#type: "number",
                                style: "width: 36px; background: transparent; border: none; color: var(--text-primary); text-align: center; font-family: monospace; font-size: 12px; outline: none;",
                                min: "2",
                                value: "{auto_get_interval}",
                                disabled: !auto_get_enabled(),
                                oninput: move |e| {
                                    if let Ok(val) = e.value().parse::<i32>() {
                                        auto_get_interval.set(val.max(2));
                                    }
                                }
                            }
                            span { style: "font-size: 11px; color: var(--text-secondary); margin-left: 2px;", "s" }
                        }
                    }
                }
 
                // Animated Oscilloscope Polling Wave
                if auto_get_enabled() {
                    div {
                        style: "display: flex; flex-direction: column; gap: 4px; margin-top: 4px; background: rgba(0, 0, 0, 0.25); border-radius: 4px; border: 1px solid rgba(255, 123, 36, 0.15); padding: 8px; overflow: hidden; position: relative;",
                        div { style: "display: flex; align-items: center; justify-content: space-between; position: relative; z-index: 1;",
                            span { style: "font-size: 9px; font-weight: 700; color: var(--accent); letter-spacing: 0.05em; text-transform: uppercase;",
                                "Telemetry Signal"
                            }
                            span { style: "font-size: 9px; font-family: monospace; color: var(--text-secondary);",
                                "CYCLE ACTIVE: {auto_get_interval}s"
                            }
                        }
                        svg {
                            style: "width: 100%; height: 26px; color: var(--accent); margin-top: 4px; filter: drop-shadow(0 0 2px var(--accent));",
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

