use dioxus::prelude::*;
use shared::models::taskmanager::PerformanceInfo;
use lucide_dioxus::{Cpu, Layers, Database};

#[component]
pub fn PerformanceTab(performance: Option<PerformanceInfo>, history: Vec<PerformanceInfo>) -> Element {
    match performance {
        Some(perf) => {
            let n = history.len();
            
            // Generate CPU line paths (flat curves only)
            let cpu_path = if history.is_empty() {
                "M 0 60 L 300 60".to_string()
            } else {
                let mut d = String::new();
                for (i, p) in history.iter().enumerate() {
                    let x = if n > 1 { i as f64 * (300.0 / (n - 1) as f64) } else { 0.0 };
                    let y = 60.0 - (p.cpu_usage_total.min(100.0) as f64 * 0.55);
                    if i == 0 {
                        d.push_str(&format!("M {:.1} {:.1} ", x, y));
                    } else {
                        d.push_str(&format!("L {:.1} {:.1} ", x, y));
                    }
                }
                d
            };

            // Generate Physical Memory line paths (flat curves only)
            let mem_path = if history.is_empty() {
                "M 0 60 L 300 60".to_string()
            } else {
                let mut d = String::new();
                for (i, p) in history.iter().enumerate() {
                    let x = if n > 1 { i as f64 * (300.0 / (n - 1) as f64) } else { 0.0 };
                    let ratio = p.memory_used_bytes as f64 / p.memory_total_bytes.max(1) as f64;
                    let y = 60.0 - (ratio * 100.0).min(100.0) * 0.55;
                    if i == 0 {
                        d.push_str(&format!("M {:.1} {:.1} ", x, y));
                    } else {
                        d.push_str(&format!("L {:.1} {:.1} ", x, y));
                    }
                }
                d
            };

            // Generate Swap Memory line paths (flat curves only)
            let swap_path = if history.is_empty() {
                "M 0 60 L 300 60".to_string()
            } else {
                let mut d = String::new();
                for (i, p) in history.iter().enumerate() {
                    let x = if n > 1 { i as f64 * (300.0 / (n - 1) as f64) } else { 0.0 };
                    let ratio = p.swap_used_bytes as f64 / p.swap_total_bytes.max(1) as f64;
                    let y = 60.0 - (ratio * 100.0).min(100.0) * 0.55;
                    if i == 0 {
                        d.push_str(&format!("M {:.1} {:.1} ", x, y));
                    } else {
                        d.push_str(&format!("L {:.1} {:.1} ", x, y));
                    }
                }
                d
            };

            rsx! {
                div {
                    style: "display: flex; flex-direction: column; gap: 16px; padding: 0 16px 16px 16px; box-sizing: border-box; height: 100%; overflow-y: auto;",
                    div {
                        style: "display: flex; justify-content: space-between; align-items: center;",
                        span { style: "font-size: 13px; font-weight: 600; color: var(--text-primary); letter-spacing: -0.01em;", "System Performance Telemetry" }
                    }
                    
                    div {
                        style: "display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 16px;",
                        
                        // CPU Card
                        div {
                            class: "glass-panel",
                            style: "border-radius: 4px; padding: 20px; display: flex; flex-direction: column; gap: 12px; position: relative;",
                            
                            div {
                                style: "display: flex; justify-content: space-between; align-items: center;",
                                div { style: "display: flex; align-items: center; gap: 8px;",
                                    Cpu { size: 14, style: "color: var(--accent);" }
                                    span { style: "color: var(--text-secondary); font-size: 12px; font-weight: 600; text-transform: uppercase; tracking-wider: 0.05em;", "CPU Total" }
                                }
                                span { style: "color: var(--accent); font-weight: 700; font-family: monospace; font-size: 14px;", "{perf.cpu_usage_total:.1}%" }
                            }
                            
                            // Visual SVG Live Chart (Minimalistic flat line)
                            svg {
                                style: "width: 100%; height: 60px; color: var(--accent);",
                                view_box: "0 0 300 60",
                                preserve_aspect_ratio: "none",
                                // Subtle grid lines
                                for y_grid in [15.0, 30.0, 45.0] {
                                    line {
                                        x1: "0", y1: "{y_grid}", x2: "300", y2: "{y_grid}",
                                        stroke: "rgba(255,255,255,0.02)",
                                        stroke_width: "1"
                                    }
                                }
                                path {
                                    stroke: "currentColor",
                                    stroke_width: "1.2",
                                    fill: "none",
                                    d: "{cpu_path}"
                                }
                            }

                            div {
                                style: "width: 100%; height: 4px; background: rgba(255,255,255,0.04); border-radius: 2px; overflow: hidden; position: relative;",
                                div {
                                    style: format!("width: {}%; height: 100%; background: linear-gradient(90deg, var(--accent), #ff9858); border-radius: 2px; transition: width 0.5s cubic-bezier(0.1, 0.8, 0.2, 1);", perf.cpu_usage_total.min(100.0)),
                                }
                            }
                        }
                        
                        // Memory Card
                        div {
                            class: "glass-panel",
                            style: "border-radius: 4px; padding: 20px; display: flex; flex-direction: column; gap: 12px; position: relative;",
                            
                            div {
                                style: "display: flex; justify-content: space-between; align-items: center;",
                                div { style: "display: flex; align-items: center; gap: 8px;",
                                    Layers { size: 14, style: "color: var(--status-online);" }
                                    span { style: "color: var(--text-secondary); font-size: 12px; font-weight: 600; text-transform: uppercase; tracking-wider: 0.05em;", "Physical Memory" }
                                }
                                span { style: "color: var(--status-online); font-weight: 700; font-family: monospace; font-size: 13px;", "{perf.memory_used_bytes / 1024 / 1024} MB / {perf.memory_total_bytes / 1024 / 1024} MB" }
                            }
                            
                            // Visual SVG Live Chart (Minimalistic flat line)
                            svg {
                                style: "width: 100%; height: 60px; color: var(--status-online);",
                                view_box: "0 0 300 60",
                                preserve_aspect_ratio: "none",
                                // Subtle grid lines
                                for y_grid in [15.0, 30.0, 45.0] {
                                    line {
                                        x1: "0", y1: "{y_grid}", x2: "300", y2: "{y_grid}",
                                        stroke: "rgba(255,255,255,0.02)",
                                        stroke_width: "1"
                                    }
                                }
                                path {
                                    stroke: "currentColor",
                                    stroke_width: "1.2",
                                    fill: "none",
                                    d: "{mem_path}"
                                }
                            }

                            div {
                                style: "width: 100%; height: 4px; background: rgba(255,255,255,0.04); border-radius: 2px; overflow: hidden; position: relative;",
                                div {
                                    style: format!("width: {}%; height: 100%; background: linear-gradient(90deg, var(--status-online), #5effbe); border-radius: 2px; transition: width 0.5s cubic-bezier(0.1, 0.8, 0.2, 1);", (perf.memory_used_bytes as f64 / perf.memory_total_bytes.max(1) as f64) * 100.0),
                                }
                            }
                        }
                        
                        // Swap Card
                        div {
                            class: "glass-panel",
                            style: "border-radius: 4px; padding: 20px; display: flex; flex-direction: column; gap: 12px; position: relative;",
                            
                            div {
                                style: "display: flex; justify-content: space-between; align-items: center;",
                                div { style: "display: flex; align-items: center; gap: 8px;",
                                    Database { size: 14, style: "color: var(--severity-medium);" }
                                    span { style: "color: var(--text-secondary); font-size: 12px; font-weight: 600; text-transform: uppercase; tracking-wider: 0.05em;", "Virtual Memory (Swap)" }
                                }
                                span { style: "color: var(--severity-medium); font-weight: 700; font-family: monospace; font-size: 13px;", "{perf.swap_used_bytes / 1024 / 1024} MB / {perf.swap_total_bytes / 1024 / 1024} MB" }
                            }
                            
                            // Visual SVG Live Chart (Minimalistic flat line)
                            svg {
                                style: "width: 100%; height: 60px; color: var(--severity-medium);",
                                view_box: "0 0 300 60",
                                preserve_aspect_ratio: "none",
                                // Subtle grid lines
                                for y_grid in [15.0, 30.0, 45.0] {
                                    line {
                                        x1: "0", y1: "{y_grid}", x2: "300", y2: "{y_grid}",
                                        stroke: "rgba(255,255,255,0.02)",
                                        stroke_width: "1"
                                    }
                                }
                                path {
                                    stroke: "currentColor",
                                    stroke_width: "1.2",
                                    fill: "none",
                                    d: "{swap_path}"
                                }
                            }

                            div {
                                style: "width: 100%; height: 4px; background: rgba(255,255,255,0.04); border-radius: 2px; overflow: hidden; position: relative;",
                                div {
                                    style: format!("width: {}%; height: 100%; background: linear-gradient(90deg, var(--severity-medium), #ffe57f); border-radius: 2px; transition: width 0.5s cubic-bezier(0.1, 0.8, 0.2, 1);", (perf.swap_used_bytes as f64 / perf.swap_total_bytes.max(1) as f64) * 100.0),
                                }
                            }
                        }
                    }
                }
            }
        },
        None => rsx! {
            div {
                class: "flex flex-col items-center justify-center h-full gap-3 text-[var(--text-secondary)]",
                style: "background: rgba(10, 10, 12, 0.65);",
                div {
                    style: "relative width: 20px; height: 20px; display: flex; align-items: center; justify-content: center;",
                    div {
                        style: "position: absolute; width: 100%; height: 100%; border: 1.5px solid rgba(255, 123, 36, 0.08); border-top-color: var(--accent); border-radius: 50%; animation: premium-spin 0.8s infinite linear;"
                    }
                }
                div {
                    class: "flex flex-col items-center gap-1",
                    span {
                        style: "font-size: 11px; font-weight: 700; color: var(--text-primary); letter-spacing: 0.8px; animation: premium-fade 1.5s infinite ease-in-out;",
                        "RETRIEVING SYSTEM PERFORMANCE"
                    }
                    span {
                        style: "font-size: 9px; color: var(--text-muted); opacity: 0.7;",
                        "Waiting for client response..."
                    }
                }
            }
        }
    }
}


