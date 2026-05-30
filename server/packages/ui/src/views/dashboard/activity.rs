use dioxus::prelude::*;
use shared::models::auth::DashboardStats;

#[component]
pub fn RecentActivity(stats: Signal<DashboardStats>) -> Element {
    let expanded_activities = use_signal(std::collections::HashSet::<i64>::new);
    let s = stats();
    
    rsx! {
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
}
