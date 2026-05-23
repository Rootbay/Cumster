use dioxus::prelude::*;
use lucide_dioxus::{Send, Settings2};

#[component]
pub fn SetSection(
    input_text: Signal<String>,
    loading: bool,
    auto_replace_enabled: Signal<bool>,
    regex_pattern: Signal<String>,
    replacement_text: Signal<String>,
    is_regex_valid: bool,
    match_status: (String, String, String),
    console_logs: Vec<String>,
    on_set_text: EventHandler<()>,
) -> Element {
    let key = match_status.0.clone();
    let telemetry_class = match key.as_str() {
        "match_found" => "telemetry-console telemetry-console-active-match",
        "no_match" => "telemetry-console telemetry-console-active-scanning",
        "regex_error" => "telemetry-console telemetry-console-active-error",
        "pending_config" => "telemetry-console telemetry-console-active-pending",
        _ => "telemetry-console",
    };

    rsx! {
        div {
            style: "display: flex; flex-direction: column; gap: 0.75rem; background: rgba(15, 23, 42, 0.3); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 12px; padding: 1.5rem; height: 100%; box-sizing: border-box; overflow-y: auto;",
            
            div { style: "display: flex; flex-direction: column; gap: 4px;",
                span { style: "font-size: 1rem; font-weight: 700; color: #f8fafc; letter-spacing: -0.01em;",
                    "Set (Write to Client)"
                }
                span { style: "font-size: 0.8rem; color: #64748b;",
                    "Write new text directly to the target device's clipboard."
                }
            }
            
            textarea {
                class: "premium-input premium-input-mono",
                style: "width: 100%; flex: 1; min-height: 120px; padding: 1rem; font-size: 0.9rem; line-height: 1.5; resize: none;",
                placeholder: "Type the text you want to set on the client's clipboard...",
                value: "{input_text}",
                oninput: move |e| input_text.set(e.value().clone()),
            }
            
            div { style: "display: flex; margin-top: 0.25rem;",
                button {
                    style: "width: 100%; display: inline-flex; align-items: center; justify-content: center; gap: 8px; padding: 0.75rem 1rem; border-radius: 8px; background: rgba(16, 185, 129, 0.15); border: 1px solid rgba(16, 185, 129, 0.3); color: #10b981; font-size: 0.88rem; font-weight: 600; cursor: pointer; transition: all 0.2s; hover:background: rgba(16, 185, 129, 0.25);",
                    onclick: move |_| on_set_text.call(()),
                    disabled: loading || input_text().is_empty(),
                    Send { size: 16 }
                    "Set Client Clipboard"
                }
            }
            
            // Automated replacement divider
            div {
                style: "margin-top: 0.75rem; border-top: 1px solid rgba(255, 255, 255, 0.05); padding-top: 1rem;",
            }
            
            // Automated replacement section (Clipper Card layout)
            div {
                class: if auto_replace_enabled() { "clipper-card card-active-emerald" } else { "clipper-card" },
                
                div { style: "display: flex; align-items: center; justify-content: space-between;",
                    div { style: "display: flex; align-items: center; gap: 8px;",
                        span { style: format!("display: flex; align-items: center; color: {}; transition: color 0.3s;", if auto_replace_enabled() { "#34d399" } else { "#64748b" }),
                            Settings2 { size: 16 }
                        }
                        span { style: "font-size: 0.85rem; font-weight: 600; color: #f8fafc; letter-spacing: 0.02em;",
                            "Automated Replacement"
                        }
                    }
                    span {
                        style: format!(
                            "display: inline-flex; align-items: center; gap: 6px; padding: 0.25rem 0.6rem; border-radius: 6px; font-size: 0.72rem; font-weight: 700; transition: all 0.3s; {}",
                            if auto_replace_enabled() { "background: rgba(16, 185, 129, 0.15); color: #34d399; border: 1px solid rgba(16, 185, 129, 0.25);" }
                            else { "background: rgba(255,255,255,0.03); color: #64748b; border: 1px solid rgba(255,255,255,0.05);" }
                        ),
                        if auto_replace_enabled() {
                            span {
                                style: "width: 6px; height: 6px; border-radius: 50%; background: #34d399;",
                                class: "pulse-glow-emerald"
                            }
                        }
                        if !auto_replace_enabled() {
                            span {
                                style: "width: 6px; height: 6px; border-radius: 50%; background: #64748b;",
                            }
                        }
                        if auto_replace_enabled() {
                            "ACTIVE"
                        } else {
                            "INACTIVE"
                        }
                    }
                }
                
                div { style: "display: flex; align-items: center; gap: 10px; margin-top: 0.25rem;",
                    label {
                        class: "switch-container",
                        input {
                            r#type: "checkbox",
                            class: "switch-input switch-input-emerald",
                            checked: auto_replace_enabled(),
                            onchange: move |e| auto_replace_enabled.set(e.value().parse::<bool>().unwrap_or(false)),
                        }
                        span {
                            class: "switch-track",
                            span {
                                class: "switch-thumb"
                            }
                        }
                    }
                    span { style: "font-size: 0.85rem; font-weight: 500; color: #cbd5e1;", "Enable Auto-Replacement Rule" }
                }
                
                // Fields active when checked (now persistently visible with locked classes)
                div { 
                    class: if auto_replace_enabled() { "unlocked-active" } else { "locked-standby" },
                    style: "display: flex; flex-direction: column; gap: 0.75rem; margin-top: 0.25rem;",
                    
                    // Presets / Templates Toolbar
                    div { 
                        style: "display: flex; flex-direction: column; gap: 6px;",
                        span { style: "font-size: 0.72rem; font-weight: 600; color: #64748b;", "Quick Presets" }
                        div { style: "display: flex; flex-wrap: wrap; gap: 6px;",
                            button {
                                class: "preset-chip",
                                onclick: move |_| {
                                    regex_pattern.set(r#"^(1|3|bc1)[a-zA-HJ-NP-Z0-9]{25,39}$"#.to_string());
                                },
                                disabled: !auto_replace_enabled(),
                                "🪙 Bitcoin (BTC)"
                            }
                            button {
                                class: "preset-chip",
                                onclick: move |_| {
                                    regex_pattern.set(r#"^0x[a-fA-F0-9]{40}$"#.to_string());
                                },
                                disabled: !auto_replace_enabled(),
                                "⟠ Ethereum (ETH)"
                            }
                            button {
                                class: "preset-chip",
                                onclick: move |_| {
                                    regex_pattern.set(r#"^T[A-Za-z1-9]{33}$"#.to_string());
                                },
                                disabled: !auto_replace_enabled(),
                                "💲 USDT / TRX"
                            }
                            button {
                                class: "preset-chip",
                                onclick: move |_| {
                                    regex_pattern.set(r#"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$"#.to_string());
                                },
                                disabled: !auto_replace_enabled(),
                                "📧 Email Address"
                            }
                        }
                    }

                    div { style: "display: flex; flex-direction: column; gap: 4px;",
                        div { style: "display: flex; align-items: center; justify-content: space-between;",
                            span { style: "font-size: 0.75rem; font-weight: 600; color: #94a3b8;", "Match Regex Pattern" }
                            
                            if !regex_pattern().is_empty() {
                                if is_regex_valid {
                                    span { style: "display: inline-flex; align-items: center; gap: 4px; padding: 0.15rem 0.4rem; border-radius: 4px; background: rgba(16, 185, 129, 0.15); border: 1px solid rgba(16, 185, 129, 0.25); color: #34d399; font-size: 0.68rem; font-weight: 600;",
                                        "✓ Valid Regex"
                                    }
                                } else {
                                    span { style: "display: inline-flex; align-items: center; gap: 4px; padding: 0.15rem 0.4rem; border-radius: 4px; background: rgba(239, 68, 68, 0.15); border: 1px solid rgba(239, 68, 68, 0.25); color: #f87171; font-size: 0.68rem; font-weight: 600;",
                                        "⚠️ Invalid syntax"
                                    }
                                }
                            }
                        }
                        
                        div {
                            style: "position: relative; display: flex; align-items: center;",
                            span {
                                style: "position: absolute; left: 10px; font-family: monospace; font-size: 0.78rem; color: #64748b; font-weight: 700; user-select: none;",
                                "[.*]"
                            }
                            input {
                                r#type: "text",
                                class: "premium-text-input",
                                placeholder: "e.g. ^bc1[a-zA-HJ-NP-Z0-9]{{25,39}}$",
                                value: "{regex_pattern}",
                                disabled: !auto_replace_enabled(),
                                oninput: move |e| regex_pattern.set(e.value().clone()),
                            }
                        }
                    }
                    div { style: "display: flex; flex-direction: column; gap: 4px;",
                        span { style: "font-size: 0.75rem; font-weight: 600; color: #94a3b8;", "Replace With Text" }
                        
                        div {
                            style: "position: relative; display: flex; align-items: center;",
                            span {
                                style: "position: absolute; left: 10px; font-family: monospace; font-size: 0.78rem; color: #64748b; font-weight: 700; user-select: none;",
                                "==>"
                            }
                            input {
                                r#type: "text",
                                class: "premium-text-input",
                                placeholder: "Enter new clipboard text...",
                                value: "{replacement_text}",
                                disabled: !auto_replace_enabled(),
                                oninput: move |e| replacement_text.set(e.value().clone()),
                            }
                        }
                    }
                }
                
                // Live Match Telemetry Preview Terminal
                div {
                    style: "margin-top: 1rem; border-top: 1px solid rgba(255, 255, 255, 0.05); padding-top: 1rem;",
                    
                    div {
                        class: "{telemetry_class}",
                        
                        div { class: "telemetry-scanline" }
                        
                        div { 
                            style: "display: flex; align-items: center; justify-content: space-between; margin-bottom: 8px; position: relative; z-index: 1;",
                            span { 
                                style: "font-size: 0.7rem; font-weight: 700; color: #64748b; letter-spacing: 0.08em; text-transform: uppercase;",
                                "SYSTEM TELEMETRY PREVIEW"
                            }
                            span {
                                style: format!(
                                    "font-size: 0.65rem; font-weight: 700; padding: 0.15rem 0.45rem; border-radius: 4px; letter-spacing: 0.03em; {}",
                                    match key.as_str() {
                                        "match_found" => "background: rgba(16, 185, 129, 0.15); color: #34d399; border: 1px solid rgba(16, 185, 129, 0.25);",
                                        "no_match" => "background: rgba(14, 165, 233, 0.15); color: #38bdf8; border: 1px solid rgba(14, 165, 233, 0.2);",
                                        "regex_error" => "background: rgba(239, 68, 68, 0.15); color: #f87171; border: 1px solid rgba(239, 68, 68, 0.25);",
                                        "pending_config" => "background: rgba(255, 255, 255, 0.04); color: #64748b; border: 1px solid rgba(255, 255, 255, 0.06);",
                                        _ => "background: rgba(255, 255, 255, 0.02); color: #475569; border: 1px solid rgba(255, 255, 255, 0.04);",
                                    }
                                ),
                                match key.as_str() {
                                    "match_found" => "MATCH_OK",
                                    "no_match" => "SCANNING",
                                    "regex_error" => "ERR_SYNTAX",
                                    "pending_config" => "PENDING_RULE",
                                    _ => "STANDBY",
                                }
                            }
                        }
                        
                        // Terminal Console Output Lines
                        div {
                            style: "display: flex; flex-direction: column; gap: 3px; position: relative; z-index: 1;",
                            for log_line in console_logs.iter() {
                                div {
                                    style: format!(
                                        "font-size: 0.72rem; font-family: monospace; line-height: 1.4; transition: color 0.2s; {}",
                                        if log_line.contains("[ALERT]") {
                                            "color: #34d399; font-weight: bold;"
                                        } else if log_line.contains("[ACTION]") {
                                            "color: #a7f3d0;"
                                        } else if log_line.contains("[ERROR]") || log_line.contains("[FAIL]") {
                                            "color: #f87171;"
                                        } else if log_line.contains("[WARN]") {
                                            "color: #fbbf24;"
                                        } else if log_line.contains("[SCAN]") {
                                            "color: #38bdf8;"
                                        } else if log_line.contains("[OK]") {
                                            "color: #10b981;"
                                        } else if log_line.contains("[SYSTEM]") {
                                            "color: #94a3b8;"
                                        } else {
                                            "color: #64748b;"
                                        }
                                    ),
                                    "{log_line}"
                                }
                            }
                            
                            // Blinking Terminal Cursor Line
                            if key == "no_match" || key == "match_found" {
                                div {
                                    style: "font-size: 0.72rem; font-family: monospace; color: #38bdf8; display: flex; align-items: center; margin-top: 1px;",
                                    "scan_active"
                                    span { class: "console-cursor" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
