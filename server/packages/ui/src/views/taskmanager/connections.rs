use dioxus::prelude::*;
use lucide_dioxus::{Search, Plug};
use shared::models::taskmanager::{TcpConnectionInfo, ProcessInfo};

#[component]
pub fn ConnectionsTab(connections: Vec<TcpConnectionInfo>, processes: Vec<ProcessInfo>) -> Element {
    let mut search_query = use_signal(String::new);

    // Create a fast lookup map for PIDs to process names
    let proc_map: std::collections::HashMap<u32, String> = processes
        .iter()
        .map(|p| (p.pid, p.name.clone()))
        .collect();

    // Helper to resolve PID to process name
    let resolve_process = |pid_opt: Option<u32>| -> String {
        if let Some(pid) = pid_opt {
            if let Some(name) = proc_map.get(&pid) {
                format!("{} ({})", name, pid)
            } else {
                format!("PID {}", pid)
            }
        } else {
            "System / Unknown".to_string()
        }
    };

    // Filter connections based on search query
    let filtered_connections: Vec<TcpConnectionInfo> = {
        let query = search_query().to_lowercase();
        if query.is_empty() {
            connections.clone()
        } else {
            connections
                .iter()
                .filter(|conn| {
                    conn.local_ip.to_string().contains(&query)
                        || conn.local_port.to_string().contains(&query)
                        || conn.remote_ip.to_string().contains(&query)
                        || conn.remote_port.to_string().contains(&query)
                        || conn.state.to_string().to_lowercase().contains(&query)
                        || resolve_process(conn.pid).to_lowercase().contains(&query)
                })
                .cloned()
                .collect()
        }
    };

    rsx! {
        div {
            style: "display: flex; flex-direction: column; height: 100%; gap: 1.25rem; padding: 0 1rem;",
            
            // Header and search bar
            div {
                style: "display: flex; flex-direction: row; justify-content: space-between; align-items: center; gap: 1.5rem;",
                div {
                    h3 { style: "margin: 0; font-size: 1.15rem; color: #e2e8f0; font-weight: 600;", "Active TCP Connections ({filtered_connections.len()})" }
                    p { style: "margin: 0.25rem 0 0 0; font-size: 0.85rem; color: #64748b;", "Real-time network socket telemetry" }
                }
                
                // Search Input
                div {
                    style: "position: relative; width: 320px;",
                    input {
                        class: "premium-input",
                        style: "width: 100%; padding: 0.65rem 1rem 0.65rem 2.25rem; font-size: 0.9rem; border-radius: 10px; box-sizing: border-box;",
                        placeholder: "Search address, port, state or process...",
                        value: "{search_query}",
                        oninput: move |evt| search_query.set(evt.value().clone()),
                    }
                    div {
                        style: "position: absolute; left: 0.85rem; top: 50%; transform: translateY(-50%); display: flex; align-items: center; color: #64748b; pointer-events: none;",
                        Search { size: 16 }
                    }
                }
            }
            
            // Table Container
            div {
                style: "flex: 1; overflow-y: auto; background: rgba(0,0,0,0.2); border: 1px solid rgba(255,255,255,0.05); border-radius: 12px; box-shadow: inset 0 2px 4px rgba(0, 0, 0, 0.2);",
                if filtered_connections.is_empty() {
                    div {
                        style: "display: flex; flex-direction: column; justify-content: center; align-items: center; height: 300px; gap: 1.25rem; color: #64748b;",
                        div {
                            style: "opacity: 0.4;",
                            Plug { size: 44, stroke_width: 2 }
                        }
                        span { style: "font-size: 0.95rem; font-weight: 500;", "No active TCP connections found" }
                    }
                } else {
                    table {
                        style: "width: 100%; border-collapse: collapse; text-align: left;",
                        thead {
                            style: "position: sticky; top: 0; background: rgba(15, 23, 42, 0.95); backdrop-filter: blur(4px); z-index: 10;",
                            tr {
                                th { style: "padding: 1rem 1.25rem; color: #94a3b8; font-weight: 600; font-size: 0.8rem; text-transform: uppercase; letter-spacing: 0.05em; border-bottom: 1px solid rgba(255,255,255,0.1);", "Local Address" }
                                th { style: "padding: 1rem 1.25rem; color: #94a3b8; font-weight: 600; font-size: 0.8rem; text-transform: uppercase; letter-spacing: 0.05em; border-bottom: 1px solid rgba(255,255,255,0.1);", "Remote Address" }
                                th { style: "padding: 1rem 1.25rem; color: #94a3b8; font-weight: 600; font-size: 0.8rem; text-transform: uppercase; letter-spacing: 0.05em; border-bottom: 1px solid rgba(255,255,255,0.1);", "State" }
                                th { style: "padding: 1rem 1.25rem; color: #94a3b8; font-weight: 600; font-size: 0.8rem; text-transform: uppercase; letter-spacing: 0.05em; border-bottom: 1px solid rgba(255,255,255,0.1);", "Associated Process" }
                            }
                        }
                        tbody {
                            for conn in filtered_connections {
                                {
                                    let state_str = conn.state.to_string();
                                    let state_upper = state_str.to_uppercase();
                                    let (bg_color, border_color, text_color) = if state_upper.contains("ESTABLISHED") {
                                        ("rgba(16, 185, 129, 0.12)", "rgba(16, 185, 129, 0.35)", "#34d399")
                                    } else if state_upper.contains("LISTEN") {
                                        ("rgba(245, 158, 11, 0.12)", "rgba(245, 158, 11, 0.35)", "#fbbf24")
                                    } else if state_upper.contains("CLOSE") || state_upper.contains("TIME") {
                                        ("rgba(239, 68, 68, 0.12)", "rgba(239, 68, 68, 0.35)", "#f87171")
                                    } else {
                                        ("rgba(100, 116, 139, 0.12)", "rgba(100, 116, 139, 0.35)", "#cbd5e1")
                                    };
                                    
                                    rsx! {
                                        tr {
                                            style: "border-bottom: 1px solid rgba(255,255,255,0.02); hover: background: rgba(255,255,255,0.05); transition: background 0.15s ease-in-out;",
                                            
                                            // Local Addr
                                            td {
                                                style: "padding: 0.85rem 1.25rem; font-family: monospace; font-size: 0.85rem; color: #e2e8f0; font-weight: 500;",
                                                "{conn.local_ip}:{conn.local_port}"
                                            }
                                            
                                            // Remote Addr
                                            td {
                                                style: "padding: 0.85rem 1.25rem; font-family: monospace; font-size: 0.85rem; color: #cbd5e1;",
                                                "{conn.remote_ip}:{conn.remote_port}"
                                            }
                                            
                                            // State Badge
                                            td {
                                                style: "padding: 0.85rem 1.25rem;",
                                                span {
                                                    style: format!(
                                                        "display: inline-flex; align-items: center; padding: 0.25rem 0.65rem; border-radius: 6px; font-size: 0.75rem; font-weight: 600; text-transform: uppercase; letter-spacing: 0.02em; background: {}; border: 1px solid {}; color: {};",
                                                        bg_color, border_color, text_color
                                                    ),
                                                    "{conn.state}"
                                                }
                                            }
                                            
                                            // Process Info
                                            td {
                                                style: "padding: 0.85rem 1.25rem; font-size: 0.85rem; color: #f1f5f9; font-weight: 500;",
                                                "{resolve_process(conn.pid)}"
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
