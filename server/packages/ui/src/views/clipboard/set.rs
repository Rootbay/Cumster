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
            class: "glass-panel",
            style: "display: flex; flex-direction: column; gap: 12px; padding: 20px; height: 100%; box-sizing: border-box; overflow-y: auto; border-radius: 4px;",
            
            div { style: "display: flex; flex-direction: column; gap: 2px;",
                span { style: "font-size: 13px; font-weight: 600; color: var(--text-primary); letter-spacing: -0.01em;",
                    "Set (Write to Client)"
                }
                span { style: "font-size: 11px; color: var(--text-secondary);",
                    "Inject and execute new clipboard updates directly on the target client's device."
                }
            }
            
            // Interactive Monospace Writer Input
            textarea {
                class: "premium-text-input font-mono",
                style: "width: 100%; flex: 1; min-height: 120px; padding: 12px; font-size: 12px; line-height: 1.5; resize: none; border-radius: 4px; background: rgba(0,0,0,0.3); border: 1px solid var(--border-subtle); color: var(--text-primary);",
                placeholder: "Type the text you want to set on the client's clipboard...",
                value: "{input_text}",
                oninput: move |e| input_text.set(e.value().clone()),
            }
            
            // Official branded buttons
            div { style: "display: flex; margin-top: 4px;",
                button {
                    class: "btn-premium-primary w-full",
                    onclick: move |_| on_set_text.call(()),
                    disabled: loading || input_text().is_empty(),
                    Send { size: 13 }
                    "Set Client Clipboard"
                }
            }
            
            // Automated replacement divider
            div {
                style: "border-top: 1px solid var(--border-subtle); padding-top: 8px;",
            }
            
            // Automated replacement section (Clipper Card layout)
            div {
                class: if auto_replace_enabled() { "clipper-card card-active-emerald" } else { "clipper-card" },
                style: "border-radius: 4px; padding: 12px; gap: 10px;",
                
                div { style: "display: flex; align-items: center; justify-content: space-between;",
                    div { style: "display: flex; align-items: center; gap: 8px;",
                        span { style: format!("display: flex; align-items: center; color: {}; transition: color 0.3s;", if auto_replace_enabled() { "var(--status-online)" } else { "var(--text-secondary)" }),
                            Settings2 { size: 14 }
                        }
                        span { style: "font-size: 12px; font-weight: 600; color: var(--text-primary); letter-spacing: 0.02em;",
                            "Automated Replacement Rules"
                        }
                    }
                    span {
                        style: format!(
                            "display: inline-flex; align-items: center; gap: 6px; padding: 3px 8px; border-radius: 4px; font-size: 10px; font-weight: 700; transition: all 0.3s; {}",
                            if auto_replace_enabled() { "background: rgba(0, 208, 132, 0.15); color: var(--status-online); border: 1px solid rgba(0, 208, 132, 0.25);" }
                            else { "background: rgba(255,255,255,0.03); color: var(--text-secondary); border: 1px solid var(--border-subtle);" }
                        ),
                        if auto_replace_enabled() {
                            span {
                                style: "width: 5px; height: 5px; border-radius: 50%; background: var(--status-online); box-shadow: 0 0 6px var(--status-online); animation: premium-fade 1.2s infinite ease-in-out;",
                            }
                        }
                        if !auto_replace_enabled() {
                            span {
                                style: "width: 5px; height: 5px; border-radius: 50%; background: var(--text-secondary);",
                            }
                        }
                        if auto_replace_enabled() {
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
                                class: "switch-input switch-input-emerald",
                                checked: auto_replace_enabled(),
                                onchange: move |_| auto_replace_enabled.toggle(),
                            }
                            span {
                                class: "switch-track",
                                span {
                                    class: "switch-thumb",
                                }
                            }
                        }
                        span { style: "font-size: 11px; font-weight: 500; color: var(--text-primary);", "Enable Auto-Replacement Rule" }
                    }
                }
                
                // Fields active when checked (now persistently visible with locked classes)
                div { 
                    class: if auto_replace_enabled() { "unlocked-active" } else { "locked-standby" },
                    style: "display: flex; flex-direction: column; gap: 10px;",
                    
                    // Presets / Templates Toolbar
                    div { 
                        style: "display: flex; flex-direction: column; gap: 4px;",
                        span { style: "font-size: 11px; font-weight: 600; color: var(--text-secondary);", "Quick Presets" }
                        div { style: "display: flex; flex-wrap: wrap; gap: 6px;",
                            button {
                                class: "preset-chip",
                                style: "border-radius: 4px; padding: 4px 8px; font-size: 10px; font-weight: 500;",
                                onclick: move |_| {
                                    regex_pattern.set(r#"^(1|3|bc1)[a-zA-HJ-NP-Z0-9]{25,39}$"#.to_string());
                                },
                                disabled: !auto_replace_enabled(),
                                "Bitcoin (BTC)"
                            }
                            button {
                                class: "preset-chip",
                                style: "border-radius: 4px; padding: 4px 8px; font-size: 10px; font-weight: 500;",
                                onclick: move |_| {
                                    regex_pattern.set(r#"^0x[a-fA-F0-9]{40}$"#.to_string());
                                },
                                disabled: !auto_replace_enabled(),
                                "Ethereum (ETH)"
                            }
                            button {
                                class: "preset-chip",
                                style: "border-radius: 4px; padding: 4px 8px; font-size: 10px; font-weight: 500;",
                                onclick: move |_| {
                                    regex_pattern.set(r#"^T[A-Za-z1-9]{33}$"#.to_string());
                                },
                                disabled: !auto_replace_enabled(),
                                "USDT / TRX"
                            }
                            button {
                                class: "preset-chip",
                                style: "border-radius: 4px; padding: 4px 8px; font-size: 10px; font-weight: 500;",
                                onclick: move |_| {
                                    regex_pattern.set(r#"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$"#.to_string());
                                },
                                disabled: !auto_replace_enabled(),
                                "Email Address"
                            }
                        }
                    }

                    div { style: "display: flex; flex-direction: column; gap: 4px;",
                        div { style: "display: flex; align-items: center; justify-content: space-between;",
                            span { style: "font-size: 11px; font-weight: 600; color: var(--text-primary);", "Match Regex Pattern" }
                            
                            if !regex_pattern().is_empty() {
                                if is_regex_valid {
                                    span { style: "display: inline-flex; align-items: center; gap: 4px; padding: 2px 6px; border-radius: 4px; background: rgba(0, 208, 132, 0.15); border: 1px solid rgba(0, 208, 132, 0.22); color: var(--status-online); font-size: 9px; font-weight: 600;",
                                        "✓ Valid Syntax"
                                    }
                                } else {
                                    span { style: "display: inline-flex; align-items: center; gap: 4px; padding: 2px 6px; border-radius: 4px; background: rgba(255, 51, 51, 0.15); border: 1px solid rgba(255, 51, 51, 0.22); color: var(--severity-high); font-size: 9px; font-weight: 600;",
                                        "⚠️ Invalid Syntax"
                                    }
                                }
                            }
                        }
                        
                        div {
                            style: "position: relative; display: flex; align-items: center;",
                            span {
                                style: "position: absolute; left: 10px; font-family: monospace; font-size: 11px; color: var(--text-secondary); font-weight: 700; user-select: none;",
                                "[.*]"
                            }
                            input {
                                r#type: "text",
                                class: "premium-text-input font-mono text-xs",
                                style: "border-radius: 4px; width: 100%; padding-left: 36px;",
                                placeholder: "e.g. ^bc1[a-zA-HJ-NP-Z0-9]{{25,39}}$",
                                value: "{regex_pattern}",
                                disabled: !auto_replace_enabled(),
                                oninput: move |e| regex_pattern.set(e.value().clone()),
                            }
                        }
                    }
                    div { style: "display: flex; flex-direction: column; gap: 4px;",
                        span { style: "font-size: 11px; font-weight: 600; color: var(--text-primary);", "Replace With Text" }
                        
                        div {
                            style: "position: relative; display: flex; align-items: center;",
                            span {
                                style: "position: absolute; left: 10px; font-family: monospace; font-size: 11px; color: var(--text-secondary); font-weight: 700; user-select: none;",
                                "==>"
                            }
                            input {
                                r#type: "text",
                                class: "premium-text-input font-mono text-xs",
                                style: "border-radius: 4px; width: 100%; padding-left: 36px;",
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
                    style: "margin-top: 4px; border-top: 1px solid var(--border-subtle); padding-top: 8px;",
                    
                    div {
                        class: "{telemetry_class}",
                        style: "border-radius: 4px; padding: 12px; background: rgba(0,0,0,0.45); border: 1px solid var(--border-subtle);",
                        
                        div { class: "telemetry-scanline" }
                        
                        div { 
                            style: "display: flex; align-items: center; justify-content: space-between; margin-bottom: 8px; position: relative; z-index: 1;",
                            span { 
                                style: "font-size: 9px; font-weight: 700; color: var(--text-secondary); letter-spacing: 0.08em; text-transform: uppercase;",
                                "SYSTEM TELEMETRY PREVIEW"
                            }
                            span {
                                style: format!(
                                    "font-size: 9px; font-weight: 700; padding: 2px 6px; border-radius: 4px; letter-spacing: 0.03em; {}",
                                    match key.as_str() {
                                        "match_found" => "background: rgba(0, 208, 132, 0.15); color: var(--status-online); border: 1px solid rgba(0, 208, 132, 0.22);",
                                        "no_match" => "background: rgba(255, 123, 36, 0.15); color: var(--accent); border: 1px solid rgba(255, 123, 36, 0.22);",
                                        "regex_error" => "background: rgba(255, 51, 51, 0.15); color: var(--severity-high); border: 1px solid rgba(255, 51, 51, 0.22);",
                                        "pending_config" => "background: rgba(255, 255, 255, 0.04); color: var(--text-secondary); border: 1px solid var(--border-subtle);",
                                        _ => "background: rgba(255, 255, 255, 0.02); color: var(--text-secondary); border: 1px solid var(--border-subtle);",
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
                                        "font-size: 11px; font-family: monospace; line-height: 1.4; transition: color 0.2s; {}",
                                        if log_line.contains("[ALERT]") {
                                            "color: var(--status-online); font-weight: bold;"
                                        } else if log_line.contains("[ACTION]") {
                                            "color: #a7f3d0;"
                                        } else if log_line.contains("[ERROR]") || log_line.contains("[FAIL]") {
                                            "color: var(--severity-high);"
                                        } else if log_line.contains("[WARN]") {
                                            "color: var(--severity-medium);"
                                        } else if log_line.contains("[SCAN]") {
                                            "color: #38bdf8;"
                                        } else if log_line.contains("[OK]") {
                                            "color: var(--status-online);"
                                        } else if log_line.contains("[SYSTEM]") {
                                            "color: var(--text-secondary);"
                                        } else {
                                            "color: var(--text-secondary);"
                                        }
                                    ),
                                    "{log_line}"
                                }
                            }
                            
                            // Blinking Terminal Cursor Line
                            if key == "no_match" || key == "match_found" {
                                div {
                                    style: "font-size: 11px; font-family: monospace; color: #38bdf8; display: flex; align-items: center; margin-top: 1px;",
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

