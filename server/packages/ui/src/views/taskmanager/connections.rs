use dioxus::prelude::*;
use lucide_dioxus::{Search, Plug, Copy, Globe};
use shared::models::taskmanager::{TcpConnectionInfo, ProcessInfo};

#[component]
pub fn ConnectionsTab(connections: Vec<TcpConnectionInfo>, processes: Vec<ProcessInfo>) -> Element {
    let mut search_query = use_signal(String::new);
    let mut state_filter = use_signal(|| "ALL");

    let mut ctx_show = use_signal(|| false);
    let mut ctx_x = use_signal(|| 0.0f64);
    let mut ctx_y = use_signal(|| 0.0f64);
    let mut selected_conn = use_signal(|| None::<TcpConnectionInfo>);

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

    // Filter connections based on search query and state filter
    let filtered_connections: Vec<TcpConnectionInfo> = {
        let query = search_query().to_lowercase();
        let s_filter = state_filter().to_uppercase();
        
        connections
            .iter()
            .filter(|conn| {
                // 1. Filter by connection state
                let state_upper = conn.state.to_string().to_uppercase();
                if s_filter != "ALL" {
                    if s_filter == "CLOSE" {
                        if !state_upper.contains("CLOSE") && !state_upper.contains("TIME") && !state_upper.contains("WAIT") {
                            return false;
                        }
                    } else if !state_upper.contains(&s_filter) {
                        return false;
                    }
                }
                
                // 2. Filter by search query
                if query.is_empty() {
                    true
                } else {
                    conn.local_ip.to_string().contains(&query)
                        || conn.local_port.to_string().contains(&query)
                        || conn.remote_ip.to_string().contains(&query)
                        || conn.remote_port.to_string().contains(&query)
                        || conn.state.to_string().to_lowercase().contains(&query)
                        || resolve_process(conn.pid).to_lowercase().contains(&query)
                }
            })
            .cloned()
            .collect()
    };

    rsx! {
        div {
            style: "display: flex; flex-direction: column; height: 100%; gap: 12px; padding: 0 16px 16px 16px; box-sizing: border-box; position: relative;",
            onclick: move |_| {
                ctx_show.set(false);
            },
            
            // Header and search bar & state filter
            div {
                style: "display: flex; flex-direction: column; gap: 12px;",
                div {
                    style: "display: flex; flex-direction: row; justify-content: space-between; align-items: center; gap: 16px;",
                    div { style: "display: flex; flex-direction: column; gap: 2px;",
                        span { style: "font-size: 13px; font-weight: 600; color: var(--text-primary); letter-spacing: -0.01em;", "Active TCP Connections ({filtered_connections.len()})" }
                        span { style: "font-size: 11px; color: var(--text-secondary);", "Real-time network socket telemetry" }
                    }
                    
                    // Search Input
                    div {
                        style: "position: relative; width: 280px;",
                        input {
                            class: "premium-text-input",
                            style: "width: 100%; padding: 6px 10px 6px 32px; font-size: 12px; border-radius: 4px; box-sizing: border-box;",
                            placeholder: "Search address, port, process...",
                            value: "{search_query}",
                            oninput: move |evt| search_query.set(evt.value().clone()),
                        }
                        div {
                            style: "position: absolute; left: 10px; top: 50%; transform: translateY(-50%); display: flex; align-items: center; color: var(--text-secondary); pointer-events: none;",
                            Search { size: 13 }
                        }
                    }
                }
                
                // State Filter Pills
                div {
                    style: "display: flex; gap: 6px; align-items: center;",
                    span { style: "font-size: 11px; color: var(--text-secondary); margin-right: 4px;", "Filter State:" }
                    for (state_key, label) in [
                        ("ALL", "All Sockets"),
                        ("ESTABLISHED", "Established"),
                        ("LISTEN", "Listening"),
                        ("CLOSE", "Closed / Time-wait")
                    ] {
                        button {
                            class: if state_filter() == state_key {
                                "text-[10px] font-mono text-[var(--accent)] bg-[var(--surface-hover)] border border-[var(--border-focus)] px-2.5 py-0.5 rounded cursor-pointer transition-colors"
                            } else {
                                "text-[10px] font-mono text-[var(--text-secondary)] hover:text-[var(--accent)] bg-transparent border border-transparent px-2.5 py-0.5 cursor-pointer transition-colors"
                            },
                            onclick: move |_| state_filter.set(state_key),
                            "{label}"
                        }
                    }
                }
            }
            
            // Table Container
            div {
                class: "glass-panel-solid",
                style: "flex: 1; overflow-y: auto; border-radius: 4px; box-shadow: inset 0 2px 4px rgba(0, 0, 0, 0.2);",
                if filtered_connections.is_empty() {
                    div {
                        style: "display: flex; flex-direction: column; justify-content: center; align-items: center; height: 260px; gap: 12px; color: var(--text-secondary);",
                        div {
                            style: "opacity: 0.35;",
                            Plug { size: 36 }
                        }
                        span { style: "font-size: 13px; font-weight: 500;", "No active TCP connections found" }
                    }
                } else {
                    table {
                        style: "width: 100%; border-collapse: collapse; text-align: left;",
                        thead {
                            style: "position: sticky; top: 0; background: var(--surface-solid); backdrop-filter: blur(8px); z-index: 10;",
                            tr {
                                th { style: "padding: 10px 16px; color: var(--text-secondary); font-weight: 600; font-size: 11px; text-transform: uppercase; tracking-wider: 0.05em; border-bottom: 1px solid var(--border-subtle);", "Local Address" }
                                th { style: "padding: 10px 16px; color: var(--text-secondary); font-weight: 600; font-size: 11px; text-transform: uppercase; tracking-wider: 0.05em; border-bottom: 1px solid var(--border-subtle);", "Remote Address" }
                                th { style: "padding: 10px 16px; color: var(--text-secondary); font-weight: 600; font-size: 11px; text-transform: uppercase; tracking-wider: 0.05em; border-bottom: 1px solid var(--border-subtle);", "State" }
                                th { style: "padding: 10px 16px; color: var(--text-secondary); font-weight: 600; font-size: 11px; text-transform: uppercase; tracking-wider: 0.05em; border-bottom: 1px solid var(--border-subtle);", "Associated Process" }
                            }
                        }
                        tbody {
                            for conn in filtered_connections {
                                {
                                    let state_str = conn.state.to_string();
                                    let state_upper = state_str.to_uppercase();
                                    let (bg_color, border_color, text_color) = if state_upper.contains("ESTABLISHED") {
                                        ("rgba(0, 208, 132, 0.12)", "rgba(0, 208, 132, 0.3)", "var(--status-online)")
                                    } else if state_upper.contains("LISTEN") {
                                        ("rgba(255, 184, 0, 0.12)", "rgba(255, 184, 0, 0.3)", "var(--severity-medium)")
                                    } else if state_upper.contains("CLOSE") || state_upper.contains("TIME") {
                                        ("rgba(255, 51, 51, 0.12)", "rgba(255, 51, 51, 0.3)", "var(--severity-high)")
                                    } else {
                                        ("rgba(138, 138, 147, 0.12)", "rgba(138, 138, 147, 0.3)", "var(--text-secondary)")
                                    };
                                    
                                    rsx! {
                                        tr {
                                            class: "client-row",
                                            style: "border-bottom: 1px solid var(--border-subtle); cursor: context-menu;",
                                            oncontextmenu: {
                                                let conn_clone = conn.clone();
                                                move |e| {
                                                    e.prevent_default();
                                                    e.stop_propagation();
                                                    selected_conn.set(Some(conn_clone.clone()));
                                                    let coords = e.page_coordinates();
                                                    ctx_x.set(coords.x);
                                                    ctx_y.set(coords.y);
                                                    ctx_show.set(true);
                                                }
                                            },
                                            
                                            // Local Addr
                                            td {
                                                style: "padding: 8px 16px; font-family: monospace; font-size: 12px; color: var(--text-primary); font-weight: 500;",
                                                "{conn.local_ip}:{conn.local_port}"
                                            }
                                            
                                            // Remote Addr
                                            td {
                                                style: "padding: 8px 16px; font-family: monospace; font-size: 12px; color: var(--text-secondary);",
                                                "{conn.remote_ip}:{conn.remote_port}"
                                            }
                                            
                                            // State Badge
                                            td {
                                                style: "padding: 8px 16px;",
                                                span {
                                                    style: format!(
                                                        "display: inline-flex; align-items: center; padding: 2px 8px; border-radius: 4px; font-size: 11px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.02em; background: {}; border: 1px solid {}; color: {};",
                                                        bg_color, border_color, text_color
                                                    ),
                                                    "{conn.state}"
                                                }
                                            }
                                            
                                            // Process Info
                                            td {
                                                style: "padding: 8px 16px; font-size: 13px; color: var(--text-primary); font-weight: 500;",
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

            // Premium Connection Context Menu popup
            if ctx_show() {
                div {
                    class: "fixed w-56 bg-[var(--surface-glass)] backdrop-blur-md border border-[var(--border-subtle)] rounded shadow-2xl py-1.5 z-[200] font-['Inter'] flex flex-col shadow-black/50 text-[var(--text-primary)]",
                    style: "left: {ctx_x()}px; top: {ctx_y()}px;",
                    onclick: move |e| e.stop_propagation(),
                    
                    div { class: "px-3 py-1 text-[10px] font-semibold text-[var(--text-secondary)] uppercase tracking-wider mb-0.5", "Socket Actions" }
                    
                    button {
                        class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                        onclick: move |_| {
                            ctx_show.set(false);
                            if let Some(conn) = selected_conn() {
                                let addr = format!("{}:{}", conn.local_ip, conn.local_port);
                                let js = format!("navigator.clipboard.writeText('{}');", addr);
                                let _ = document::eval(&js);
                            }
                        },
                        Copy { size: 14 }
                        span { "Copy Local Address" }
                    }
                    button {
                        class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                        onclick: move |_| {
                            ctx_show.set(false);
                            if let Some(conn) = selected_conn() {
                                let addr = format!("{}:{}", conn.remote_ip, conn.remote_port);
                                let js = format!("navigator.clipboard.writeText('{}');", addr);
                                let _ = document::eval(&js);
                            }
                        },
                        Copy { size: 14 }
                        span { "Copy Remote Address" }
                    }
                    div { class: "h-px w-full bg-[var(--border-subtle)] my-1" }
                    button {
                        class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                        onclick: move |_| {
                            ctx_show.set(false);
                            if let Some(conn) = selected_conn() {
                                let js = format!("window.open('https://ipinfo.io/{}');", conn.remote_ip);
                                let _ = document::eval(&js);
                            }
                        },
                        Globe { size: 14 }
                        span { "GeoIP Lookup (ipinfo)" }
                    }
                    if let Some(conn) = selected_conn() {
                        if let Some(pid) = conn.pid {
                            button {
                                class: "w-full flex items-center gap-2.5 px-3 py-1.5 text-xs text-[var(--text-primary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)] text-left transition-colors border-none bg-transparent cursor-pointer outline-none",
                                onclick: {
                                    let proc_map = proc_map.clone();
                                    move |_| {
                                        ctx_show.set(false);
                                        if let Some(name) = proc_map.get(&pid) {
                                            let js = format!("window.open('https://www.google.com/search?q={}');", name);
                                            let _ = document::eval(&js);
                                        }
                                    }
                                },
                                Search { size: 14 }
                                span { "Search Associated Process" }
                            }
                        }
                    }
                }
            }
        }
    }
}

