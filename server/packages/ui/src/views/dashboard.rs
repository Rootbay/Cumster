use crate::auth_state::AuthState;
use crate::tab_state::{Tab, TabState};
use dioxus::prelude::*;
use lucide_dioxus::{Activity, CircleCheck, CircleX, Zap, Shield, FileText, Users, Wifi, WifiOff, Clock};
use shared::models::auth::DashboardStats;
use crate::views::PremiumStyles;

#[component]
pub fn Dashboard() -> Element {
    let auth = use_context::<AuthState>();
    let tab_state = use_context::<TabState>();
    
    let mut stats = use_signal(DashboardStats::default);
    let mut clients_list = use_signal(Vec::<shared::models::client::ClientInfo>::new);
    let mut expanded_activities = use_signal(std::collections::HashSet::<i64>::new);

    // Poll stats
    use_future(move || async move {
        loop {
            let api_url = AuthState::api_url();
            if let Some(client) = auth.api_client() {
                if let Ok(resp) = client
                    .get(format!("{}/api/dashboard/stats", api_url))
                    .send()
                    .await
                {
                    if let Ok(s) = resp.json::<DashboardStats>().await {
                        stats.set(s);
                    }
                }
            }
            crate::sleep(std::time::Duration::from_secs(2)).await;
        }
    });

    // Poll clients list for System Overview
    use_future(move || async move {
        loop {
            let api_url = AuthState::api_url();
            if let Some(client) = auth.api_client() {
                if let Ok(resp) = client
                    .get(format!("{}/api/clients", api_url))
                    .send()
                    .await
                {
                    if let Ok(list) = resp.json::<Vec<shared::models::client::ClientInfo>>().await {
                        clients_list.set(list);
                    }
                }
            }
            crate::sleep(std::time::Duration::from_secs(3)).await;
        }
    });

    let s = stats();
    let clients = clients_list();

    let stat_items = vec![
        ("TOTAL CLIENTS", s.total_clients, "var(--text-primary)", "rgba(255,255,255,0.05)"),
        ("ONLINE", s.online_clients, "var(--status-online)", "rgba(0, 208, 132, 0.1)"),
        ("OFFLINE", s.offline_clients, "var(--status-offline)", "rgba(107, 107, 120, 0.1)"),
        ("PENDING TASKS", s.pending_tasks, "var(--severity-medium)", "rgba(255, 184, 0, 0.1)"),
    ];

    rsx! {
        PremiumStyles {}
        
        div {
            class: "h-full overflow-y-auto p-5",
            
            // Stats Grid
            div {
                class: "grid grid-cols-4 gap-3 mb-5",
                for (label, value, color, bg) in stat_items {
                    div {
                        key: "{label}",
                        class: "glass-panel rounded p-4",
                        
                        div {
                            class: "flex items-center justify-between mb-2",
                            span {
                                class: "text-[10px] font-semibold tracking-wider text-[var(--text-secondary)] uppercase",
                                "{label}"
                            }
                            div {
                                class: "w-7 h-7 rounded flex items-center justify-center",
                                style: "background: {bg};",
                                match label {
                                    "TOTAL CLIENTS" => rsx! { Users { size: 14, style: "color: {color};" } },
                                    "ONLINE" => rsx! { Wifi { size: 14, style: "color: {color};" } },
                                    "OFFLINE" => rsx! { WifiOff { size: 14, style: "color: {color};" } },
                                    _ => rsx! { Clock { size: 14, style: "color: {color};" } }
                                }
                            }
                        }
                        
                        div {
                            class: "font-mono text-2xl font-bold",
                            style: "color: {color};",
                            "{value:02}"
                        }
                    }
                }
            }

            // Quick Actions + Activity Feed
            div {
                class: "grid grid-cols-3 gap-3",
                
                // Quick Actions
                div {
                    class: "col-span-1 glass-panel rounded p-4",
                    
                    h3 {
                        class: "text-[11px] font-semibold tracking-wider mb-3 text-[var(--text-secondary)] uppercase",
                        "QUICK ACTIONS"
                    }
                    
                    div {
                        class: "flex flex-col gap-1.5",
                        
                        button {
                            onclick: move |_| {
                                tab_state.open_tab(Tab {
                                    id: "clients".to_string(),
                                    title: "Clients".to_string(),
                                    tab_type: "clients".to_string(),
                                    client_hwid: None,
                                    client_username: None,
                                    client_hostname: None,
                                });
                            },
                            class: "flex items-center gap-3 px-3 py-2.5 rounded text-left transition-all duration-200 text-[var(--text-primary)] hover:bg-[var(--surface-hover)] bg-transparent w-full border-none outline-none cursor-pointer",
                            Zap { size: 14, style: "color: #fff; flex-shrink: 0;" }
                            div {
                                div { class: "text-xs font-medium", "Manage Clients" }
                                div { class: "text-[10px] text-[var(--text-secondary)]", "Control active machines" }
                            }
                        }
                        
                        button {
                            onclick: move |_| {
                                tab_state.open_tab(Tab {
                                    id: "builder".to_string(),
                                    title: "Builder".to_string(),
                                    tab_type: "builder".to_string(),
                                    client_hwid: None,
                                    client_username: None,
                                    client_hostname: None,
                                });
                            },
                            class: "flex items-center gap-3 px-3 py-2.5 rounded text-left transition-all duration-200 text-[var(--text-primary)] hover:bg-[var(--surface-hover)] bg-transparent w-full border-none outline-none cursor-pointer",
                            Shield { size: 14, style: "color: #fff; flex-shrink: 0;" }
                            div {
                                div { class: "text-xs font-medium", "Payload Builder" }
                                div { class: "text-[10px] text-[var(--text-secondary)]", "Create stagers or clients" }
                            }
                        }

                        button {
                            onclick: move |_| {
                                tab_state.open_tab(Tab {
                                    id: "settings".to_string(),
                                    title: "Settings".to_string(),
                                    tab_type: "settings".to_string(),
                                    client_hwid: None,
                                    client_username: None,
                                    client_hostname: None,
                                });
                            },
                            class: "flex items-center gap-3 px-3 py-2.5 rounded text-left transition-all duration-200 text-[var(--text-primary)] hover:bg-[var(--surface-hover)] bg-transparent w-full border-none outline-none cursor-pointer",
                            FileText { size: 14, style: "color: #fff; flex-shrink: 0;" }
                            div {
                                div { class: "text-xs font-medium", "Global Settings" }
                                div { class: "text-[10px] text-[var(--text-secondary)]", "Adjust C2 ports and alerts" }
                            }
                        }
                    }
                }

                // Recent Activity
                div {
                    class: "col-span-2 glass-panel rounded p-4 flex flex-col",
                    
                    h3 {
                        class: "text-[11px] font-semibold tracking-wider mb-3 text-[var(--text-secondary)] uppercase",
                        "RECENT ACTIVITY"
                    }
                    
                    div {
                        class: "flex flex-col overflow-y-auto flex-1 max-h-[320px] pr-1",
                        
                        if s.recent_activity.is_empty() {
                            div { class: "p-6 text-center text-xs text-[var(--text-secondary)]", "No recent activity logged." }
                        } else {
                            for (idx, entry) in s.recent_activity.iter().enumerate() {
                                {
                                    let severity_color = if entry.action.contains("error") || entry.action.contains("removed") {
                                        "var(--severity-high)"
                                    } else if entry.action.contains("warning") || entry.action.contains("beacon") {
                                        "var(--severity-medium)"
                                    } else {
                                        "var(--status-online)"
                                    };
                                    
                                    // Split long messages into action and details
                                    let mut short_action = entry.action.as_str();
                                    let mut details = "";
                                    
                                    if let Some(idx) = short_action.find(" -> ") {
                                        let parts = short_action.split_at(idx);
                                        short_action = parts.0;
                                        details = &parts.1[4..];
                                    } else if let Some(idx) = short_action.find(": ") {
                                        let parts = short_action.split_at(idx);
                                        short_action = parts.0;
                                        details = &parts.1[2..];
                                    } else if short_action.len() > 30 {
                                        details = short_action;
                                        short_action = "System Event";
                                    }
                                    
                                    let is_expanded = expanded_activities.read().contains(&entry.id);
                                    let entry_id = entry.id;
                                    
                                    rsx! {
                                        div {
                                            key: "{entry.id}",
                                            class: "flex flex-col px-2 py-2 rounded transition-colors duration-150 hover:bg-[var(--surface-hover)] bg-transparent cursor-pointer",
                                            style: if idx < s.recent_activity.len() - 1 { "border-bottom: 1px solid var(--border-subtle);" } else { "" },
                                            onclick: move |_| {
                                                let mut expanded = expanded_activities;
                                                if expanded.read().contains(&entry_id) {
                                                    expanded.write().remove(&entry_id);
                                                } else {
                                                    expanded.write().insert(entry_id);
                                                }
                                            },
                                            
                                            div {
                                                class: "flex items-center gap-3",
                                                
                                                // Dot
                                                div {
                                                    class: "w-1.5 h-1.5 rounded-full flex-shrink-0",
                                                    style: "background: {severity_color};"
                                                }
                                                
                                                // Timestamp (extracting time)
                                                span {
                                                    class: "font-mono text-[10px] flex-shrink-0 w-16 text-[var(--text-secondary)]",
                                                    "{entry.created_at.chars().skip(11).take(8).collect::<String>()}"
                                                }
                                                
                                                // Client name/username
                                                span {
                                                    class: "font-mono text-[10px] font-medium flex-shrink-0 w-32 truncate text-[var(--text-primary)]",
                                                    if let Some(user) = &entry.hwid {
                                                        "{user}"
                                                    } else {
                                                        "System"
                                                    }
                                                }
                                                
                                                // Action tag
                                                span {
                                                    class: "text-[10px] px-1.5 py-0.5 rounded flex-shrink-0 max-w-[150px] truncate",
                                                    style: format!(
                                                        "background: {}20; color: {};",
                                                        severity_color, severity_color
                                                    ),
                                                    "{short_action}"
                                                }
    
                                                // Details
                                                span {
                                                    class: "text-[9px] truncate flex-1 text-[var(--text-secondary)]",
                                                    "{details}"
                                                }
                                            }
                                            
                                            if is_expanded {
                                                div {
                                                    class: "mt-2 pl-[18px] pr-2 py-1.5 rounded bg-black/20 text-[9px] text-[var(--text-secondary)] font-mono whitespace-pre-wrap break-all",
                                                    "{entry.action}"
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

            // System Overview
            div {
                class: "mt-3 glass-panel rounded p-4",
                
                h3 {
                    class: "text-[11px] font-semibold tracking-wider mb-3 text-[var(--text-secondary)] uppercase",
                    "SYSTEM OVERVIEW"
                }
                
                div {
                    class: "grid grid-cols-6 gap-4",
                    
                    if clients.is_empty() {
                        div {
                            class: "col-span-full p-6 text-center text-xs text-[var(--text-secondary)]",
                            "No connected clients found."
                        }
                    } else {
                        for client in clients.iter().take(6) {
                            {
                                let is_online = crate::views::clients::utils::is_client_online(&client.last_seen);
                                let status_class = if is_online { "online" } else { "offline" };
                                let ping_val = client.ping.unwrap_or(0);
                                let ping_color = if ping_val < 25 { "var(--status-online)" } else { "var(--severity-medium)" };
                                let ip_addr = client.ip_address.as_deref().unwrap_or("127.0.0.1");
                                
                                rsx! {
                                    div {
                                        key: "{client.hwid}",
                                        class: "p-3 rounded flex flex-col justify-between",
                                        style: "background: rgba(255,255,255,0.02);",
                                        
                                        div {
                                            class: "flex items-center gap-1.5 mb-1.5 overflow-hidden",
                                            span { class: "status-dot {status_class}" }
                                            span {
                                                class: "text-xs font-medium truncate text-[var(--text-primary)]",
                                                "{client.hostname}"
                                            }
                                        }
                                        
                                        div { 
                                            class: "font-mono text-[10px] text-[var(--text-secondary)] overflow-hidden text-ellipsis whitespace-nowrap",
                                            "{client.os_version}"
                                        }
                                        
                                        div { 
                                            class: "font-mono text-[10px] text-[var(--text-secondary)] mt-0.5",
                                            "{ip_addr}"
                                        }
                                        
                                        div {
                                            class: "flex items-center justify-between mt-1.5",
                                            span { 
                                                class: "text-[10px] text-[var(--text-secondary)]",
                                                if let Some(ref geo) = client.geo_location {
                                                    "{geo}"
                                                } else {
                                                    "LOC"
                                                }
                                            }
                                            span { 
                                                class: "font-mono text-[10px] font-semibold",
                                                style: "color: {ping_color};",
                                                "{ping_val}ms"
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

