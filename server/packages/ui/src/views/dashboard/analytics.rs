use dioxus::prelude::*;
use lucide_dioxus::{Globe, Activity};
use shared::models::client::ClientInfo;
use crate::auth_state::AuthState;

#[component]
pub fn AnalyticsCard(clients_list: Signal<Vec<ClientInfo>>) -> Element {
    let mut show_analytics = use_signal(|| false);
    let api_url = AuthState::api_url();

    // Memoize the heavy client aggregations so they only run when clients_list changes
    let data = use_memo(move || {
        let clients = clients_list();
        let total_clients = clients.len();

        // 1. Top Countries aggregation
        let mut top_countries: Vec<(String, usize, String)> = Vec::new();
        if total_clients > 0 {
            let mut country_counts = std::collections::HashMap::<String, (usize, String)>::new();
            for client in clients.iter() {
                let code = client.country_code.clone().unwrap_or_else(|| "unknown".to_string()).to_lowercase();
                let geo = client.geo_location.clone().unwrap_or_else(|| "Unknown".to_string());
                let entry = country_counts.entry(code).or_insert((0, geo));
                entry.0 += 1;
            }
            top_countries = country_counts
                .into_iter()
                .map(|(code, (count, geo))| (code, count, geo))
                .collect();
            top_countries.sort_by(|a, b| b.1.cmp(&a.1));
        }

        // 2. OS platform distribution
        let mut win11_count = 0;
        let mut win10_count = 0;
        let mut linux_count = 0;
        let mut mac_count = 0;
        let mut other_count = 0;

        for client in clients.iter() {
            let os = client.os_version.to_lowercase();
            if os.contains("windows") {
                if os.contains("11") {
                    win11_count += 1;
                } else {
                    win10_count += 1;
                }
            } else if os.contains("linux") {
                linux_count += 1;
            } else if os.contains("mac") || os.contains("darwin") || os.contains("osx") || os.contains("os x") {
                mac_count += 1;
            } else {
                other_count += 1;
            }
        }

        // 3. Latency distribution
        let mut ping_fast = 0;
        let mut ping_medium = 0;
        let mut ping_slow = 0;

        for client in clients.iter() {
            if let Some(ping) = client.ping {
                if ping < 50 {
                    ping_fast += 1;
                } else if ping <= 200 {
                    ping_medium += 1;
                } else {
                    ping_slow += 1;
                }
            }
        }

        (
            top_countries,
            win11_count,
            win10_count,
            linux_count,
            mac_count,
            other_count,
            ping_fast,
            ping_medium,
            ping_slow,
            total_clients,
        )
    });

    let (
        top_countries,
        win11_count,
        win10_count,
        linux_count,
        mac_count,
        other_count,
        ping_fast,
        ping_medium,
        ping_slow,
        total_clients,
    ) = data();

    rsx! {
        div {
            class: "col-span-1 glass-panel rounded p-4 flex flex-col justify-between",
            
            // Card Header with dynamic tab toggling classes
            div {
                class: "flex items-center justify-between mb-3 pb-1.5",
                style: "border-bottom: 1px solid rgba(255, 255, 255, 0.05);",
                
                h3 {
                    class: "text-[11px] font-semibold tracking-wider text-[var(--text-secondary)] uppercase m-0",
                    if show_analytics() { "System Analytics" } else { "Top Countries" }
                }
                
                div {
                    class: "flex items-center gap-1 bg-black/30 p-0.5 rounded border border-white/5",
                    
                    button {
                        onclick: move |_| show_analytics.set(false),
                        class: if !show_analytics() {
                            "px-1.5 py-0.5 rounded text-[9px] font-semibold transition-all duration-150 border-none outline-none flex items-center gap-1 bg-accent text-white cursor-default"
                        } else {
                            "px-1.5 py-0.5 rounded text-[9px] font-semibold transition-all duration-150 border-none outline-none flex items-center gap-1 bg-transparent text-secondary cursor-pointer hover:text-white"
                        },
                        title: "Top Countries",
                        Globe { size: 10 }
                        span { "Geo" }
                    }
                    
                    button {
                        onclick: move |_| show_analytics.set(true),
                        class: if show_analytics() {
                            "px-1.5 py-0.5 rounded text-[9px] font-semibold transition-all duration-150 border-none outline-none flex items-center gap-1 bg-accent text-white cursor-default"
                        } else {
                            "px-1.5 py-0.5 rounded text-[9px] font-semibold transition-all duration-150 border-none outline-none flex items-center gap-1 bg-transparent text-secondary cursor-pointer hover:text-white"
                        },
                        title: "System Stats",
                        Activity { size: 10 }
                        span { "Stats" }
                    }
                }
            }

            // Card Body
            if show_analytics() {
                // System Analytics View
                div {
                    class: "flex flex-col gap-3 py-1 flex-grow justify-between min-h-[160px]",
                    
                    // OS distribution
                    div {
                        class: "flex flex-col gap-1.5",
                        div {
                            class: "text-[9px] font-semibold tracking-wider text-[var(--text-secondary)] uppercase",
                            "OS Platforms"
                        }
                        
                        if total_clients == 0 {
                            div { class: "text-center text-[10px] text-[var(--text-secondary)] py-2", "No OS data available" }
                        } else {
                            // Windows
                            if win11_count + win10_count > 0 {
                                {
                                    let win_total = win11_count + win10_count;
                                    let pct = (win_total * 100) / total_clients;
                                    rsx! {
                                        div { class: "flex items-center justify-between text-[10px] font-medium text-[var(--text-primary)]",
                                            span { "Windows ({win_total})" }
                                            span { class: "font-mono text-[var(--text-secondary)]", "{pct}%" }
                                        }
                                        div { class: "w-full bg-black/40 h-1 rounded-full overflow-hidden border border-white/5",
                                            div { class: "h-full bg-blue-500 rounded-full", style: "width: {pct}%; background-color: #3b82f6;" }
                                        }
                                    }
                                }
                            }
                            
                            // Linux
                            if linux_count > 0 {
                                {
                                    let pct = (linux_count * 100) / total_clients;
                                    rsx! {
                                        div { class: "flex items-center justify-between text-[10px] font-medium text-[var(--text-primary)] mt-1",
                                            span { "Linux ({linux_count})" }
                                            span { class: "font-mono text-[var(--text-secondary)]", "{pct}%" }
                                        }
                                        div { class: "w-full bg-black/40 h-1 rounded-full overflow-hidden border border-white/5",
                                            div { class: "h-full bg-amber-500 rounded-full", style: "width: {pct}%; background-color: #f59e0b;" }
                                        }
                                    }
                                }
                            }
                            
                            // Mac
                            if mac_count > 0 {
                                {
                                    let pct = (mac_count * 100) / total_clients;
                                    rsx! {
                                        div { class: "flex items-center justify-between text-[10px] font-medium text-[var(--text-primary)] mt-1",
                                            span { "macOS ({mac_count})" }
                                            span { class: "font-mono text-[var(--text-secondary)]", "{pct}%" }
                                        }
                                        div { class: "w-full bg-black/40 h-1 rounded-full overflow-hidden border border-white/5",
                                            div { class: "h-full bg-slate-400 rounded-full", style: "width: {pct}%; background-color: #94a3b8;" }
                                        }
                                    }
                                }
                            }
                            
                            // Other
                            if other_count > 0 {
                                {
                                    let pct = (other_count * 100) / total_clients;
                                    rsx! {
                                        div { class: "flex items-center justify-between text-[10px] font-medium text-[var(--text-primary)] mt-1",
                                            span { "Other ({other_count})" }
                                            span { class: "font-mono text-[var(--text-secondary)]", "{pct}%" }
                                        }
                                        div { class: "w-full bg-black/40 h-1 rounded-full overflow-hidden border border-white/5",
                                            div { class: "h-full bg-stone-500 rounded-full", style: "width: {pct}%; background-color: #78716c;" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    
                    // Latency Distribution
                    div {
                        class: "flex flex-col gap-1.5 mt-2",
                        div {
                            class: "text-[9px] font-semibold tracking-wider text-[var(--text-secondary)] uppercase",
                            "Latency Distribution"
                        }
                        
                        if total_clients == 0 {
                            div { class: "text-center text-[10px] text-[var(--text-secondary)] py-2", "No latency data available" }
                        } else {
                            div {
                                class: "grid grid-cols-3 gap-1.5 text-center mt-0.5",
                                
                                div {
                                    class: "p-2 rounded bg-black/20 border border-white/5",
                                    div { class: "text-[9px] font-semibold text-[var(--status-online)]", "FAST (<50ms)" }
                                    div { class: "font-mono text-xs font-bold mt-0.5 text-[var(--text-primary)]", "{ping_fast:02}" }
                                }
                                
                                div {
                                    class: "p-2 rounded bg-black/20 border border-white/5",
                                    div { class: "text-[9px] font-semibold text-[var(--severity-medium)]", "AVG (50-200)" }
                                    div { class: "font-mono text-xs font-bold mt-0.5 text-[var(--text-primary)]", "{ping_medium:02}" }
                                }
                                
                                div {
                                    class: "p-2 rounded bg-black/20 border border-white/5",
                                    div { class: "text-[9px] font-semibold text-[var(--severity-high)]", "SLOW (>200)" }
                                    div { class: "font-mono text-xs font-bold mt-0.5 text-[var(--text-primary)]", "{ping_slow:02}" }
                                }
                            }
                        }
                    }
                }
            } else {
                // Top Countries View
                div {
                    class: "flex flex-col gap-2 py-1 flex-grow justify-start min-h-[160px]",
                    
                    if top_countries.is_empty() {
                        div { class: "text-center text-[10px] text-[var(--text-secondary)] py-8 flex-grow flex items-center justify-center", "No active clients to analyze" }
                    } else {
                        for (code , count , geo) in top_countries.iter().take(4) {
                            {
                                let percentage = (count * 100) / total_clients;
                                rsx! {
                                    div {
                                        key: "{code}",
                                        class: "flex flex-col gap-1 w-full py-1",
                                        
                                        div {
                                            class: "flex items-center justify-between text-[10px] font-medium",
                                            
                                            div {
                                                class: "flex items-center gap-2 text-[var(--text-primary)]",
                                                img {
                                                    src: "{api_url}/assets/flags/{code}.png",
                                                    class: "w-4 h-3.5 object-cover rounded-sm border border-white/10 flex-shrink-0",
                                                    alt: "{code}",
                                                    onerror: move |_| {
                                                        // Fallback handled by browser
                                                    }
                                                }
                                                span { class: "truncate max-w-[120px]", "{geo}" }
                                            }
                                            
                                            span {
                                                class: "font-mono font-semibold text-[var(--text-secondary)]",
                                                "{count} ({percentage}%)"
                                            }
                                        }
                                        
                                        div {
                                            class: "w-full bg-black/40 h-1 rounded-full overflow-hidden border border-white/5",
                                            div {
                                                class: "h-full rounded-full transition-all duration-500",
                                                style: format!(
                                                    "width: {}%; background: linear-gradient(90deg, var(--accent) 0%, var(--accent-hover) 100%);",
                                                    percentage
                                                )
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
