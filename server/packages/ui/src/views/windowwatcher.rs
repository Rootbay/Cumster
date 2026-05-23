use dioxus::prelude::*;
use crate::auth_state::AuthState;
use lucide_dioxus::{Search, Plus, Trash2, RefreshCw, TriangleAlert, Sparkles, BellOff};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct UiWatcherRule {
    pub id: i64,
    pub hwid: String,
    pub pattern: String,
    pub created_at: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct UiWatcherAlert {
    pub id: i64,
    pub hwid: String,
    pub window_title: String,
    pub matched_pattern: String,
    pub created_at: String,
}

fn format_time(t: &str) -> String {
    if t.len() >= 19 {
        let time_part = &t[11..16]; // "18:30"
        let date_part = &t[5..10];  // "05-21"
        format!("{} @ {}", date_part, time_part)
    } else {
        t.to_string()
    }
}

#[component]
pub fn WindowWatcher(hwid: String) -> Element {
    let auth = use_context::<AuthState>();
    let hwid_sig = use_signal(|| hwid.clone());
    let mut rules = use_signal(Vec::<UiWatcherRule>::new);
    let mut alerts = use_signal(Vec::<UiWatcherAlert>::new);
    let mut new_pattern = use_signal(String::new);
    let mut search_query = use_signal(String::new);
    let mut status_message = use_signal(|| None::<String>);
    let mut status_is_error = use_signal(|| false);
    let mut is_loading = use_signal(|| false);

    // Fetch rules helper (Copy-friendly as it captures Copy signals)
    let fetch_rules = move || {
        let auth = auth.clone();
        let hwid_str = hwid_sig();
        spawn(async move {
            if let Some(client) = auth.api_client() {
                let url = format!("{}/api/clients/{}/window-watcher/rules", AuthState::api_url(), hwid_str);
                if let Ok(resp) = client.get(&url).send().await {
                    if let Ok(list) = resp.json::<Vec<UiWatcherRule>>().await {
                        rules.set(list);
                    }
                }
            }
        });
    };

    // Fetch alerts helper (Copy-friendly as it captures Copy signals)
    let fetch_alerts = move || {
        let auth = auth.clone();
        let hwid_str = hwid_sig();
        spawn(async move {
            if let Some(client) = auth.api_client() {
                let url = format!("{}/api/clients/{}/window-watcher/alerts", AuthState::api_url(), hwid_str);
                if let Ok(resp) = client.get(&url).send().await {
                    if let Ok(list) = resp.json::<Vec<UiWatcherAlert>>().await {
                        alerts.set(list);
                    }
                }
            }
        });
    };

    // Load initial data
    let fetch_rules_init = fetch_rules;
    let fetch_alerts_init = fetch_alerts;
    use_effect(move || {
        fetch_rules_init();
        fetch_alerts_init();
    });

    // Auto-polling for alerts
    let poll_auth = auth.clone();
    let poll_hwid = hwid_sig();
    use_future(move || {
        let poll_auth = poll_auth.clone();
        let poll_hwid = poll_hwid.clone();
        async move {
            loop {
                if let Some(client) = poll_auth.api_client() {
                    let url = format!("{}/api/clients/{}/window-watcher/alerts", AuthState::api_url(), poll_hwid);
                    if let Ok(resp) = client.get(&url).send().await {
                        if let Ok(list) = resp.json::<Vec<UiWatcherAlert>>().await {
                            alerts.set(list);
                        }
                    }
                }
                crate::sleep(std::time::Duration::from_millis(1500)).await;
            }
        }
    });

    let mut handle_add_rule = move || {
        let auth = auth.clone();
        let hwid_str = hwid_sig();
        let pattern = new_pattern().trim().to_string();
        if pattern.is_empty() {
            status_message.set(Some("Keyword cannot be empty".to_string()));
            status_is_error.set(true);
            return;
        }
        new_pattern.set("".to_string());
        is_loading.set(true);

        spawn(async move {
            if let Some(client) = auth.api_client() {
                let url = format!("{}/api/clients/{}/window-watcher/rules", AuthState::api_url(), hwid_str);
                let req = serde_json::json!({ "pattern": pattern });
                match client.post(&url).json(&req).send().await {
                    Ok(resp) => {
                        if resp.status().is_success() {
                            status_message.set(Some(format!("Added Watch Keyword: '{}'", pattern)));
                            status_is_error.set(false);
                            fetch_rules_init();
                        } else {
                            status_message.set(Some(format!("Failed to add rule: HTTP {}", resp.status())));
                            status_is_error.set(true);
                        }
                    }
                    Err(e) => {
                        status_message.set(Some(format!("Connection error: {}", e)));
                        status_is_error.set(true);
                    }
                }
                is_loading.set(false);
            }
        });
    };

    let handle_delete_rule = move |rule_id: i64| {
        let auth = auth.clone();
        let hwid_str = hwid_sig();
        spawn(async move {
            if let Some(client) = auth.api_client() {
                let url = format!("{}/api/clients/{}/window-watcher/rules/{}", AuthState::api_url(), hwid_str, rule_id);
                if let Ok(resp) = client.delete(&url).send().await {
                    if resp.status().is_success() {
                        fetch_rules_init();
                    }
                }
            }
        });
    };

    let handle_delete_alert = move |alert_id: i64| {
        let auth = auth.clone();
        let hwid_str = hwid_sig();
        spawn(async move {
            if let Some(client) = auth.api_client() {
                let url = format!("{}/api/clients/{}/window-watcher/alerts/{}", AuthState::api_url(), hwid_str, alert_id);
                if let Ok(resp) = client.delete(&url).send().await {
                    if resp.status().is_success() {
                        fetch_alerts_init();
                    }
                }
            }
        });
    };

    // Filter alerts based on search query
    let filtered_alerts: Vec<UiWatcherAlert> = alerts()
        .iter()
        .filter(|a| {
            let query = search_query().to_lowercase();
            query.is_empty() 
                || a.window_title.to_lowercase().contains(&query)
                || a.matched_pattern.to_lowercase().contains(&query)
        })
        .cloned()
        .collect();

    rsx! {
        div {
            style: "display: flex; flex-direction: column; height: 100%; gap: 1.5rem; background: #0f1012; color: #f4f1ea; padding: 1.5rem; box-sizing: border-box; font-family: 'Inter', -apple-system, sans-serif;",
            
            // Premium Header with Glowing effects
            div {
                style: "display: flex; align-items: center; justify-content: space-between; padding: 1rem 1.5rem; background: rgba(22, 23, 26, 0.7); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 12px; backdrop-filter: blur(8px); box-shadow: 0 4px 20px rgba(0, 0, 0, 0.2);",
                div {
                    style: "display: flex; flex-direction: column; gap: 4px;",
                    div {
                        style: "display: flex; align-items: center; gap: 10px;",
                        span { style: "color: #ff3b30; text-shadow: 0 0 10px rgba(255,59,48,0.4); display: flex; align-items: center;",
                            TriangleAlert { size: 24 }
                        }
                        h2 { style: "margin: 0; font-size: 1.35rem; font-weight: 700; background: linear-gradient(90deg, #ff8a00, #e52e71); -webkit-background-clip: text; -webkit-text-fill-color: transparent;",
                            "Window Watcher"
                        }
                    }
                    span { style: "font-size: 0.75rem; color: #a1a1a6;",
                        "Monitor client foreground window switches in real-time and alert on configured triggers."
                    }
                }
                
                button {
                    class: "action-btn",
                    style: "background: rgba(255,255,255,0.04); border: 1px solid rgba(255,255,255,0.06); padding: 8px 12px; border-radius: 8px; font-size: 0.75rem; font-weight: 600; color: #f4f1ea; cursor: pointer; display: flex; align-items: center; gap: 6px; transition: all 0.2s;",
                    onclick: move |_| {
                        fetch_rules_init();
                        fetch_alerts_init();
                    },
                    RefreshCw { size: 14 }
                    "Refresh Logs"
                }
            }

            // Main Columns
            div {
                style: "display: flex; gap: 1.5rem; flex: 1; min-height: 0;",
                
                // Left Column: Watch Keywords List
                div {
                    style: "width: 320px; display: flex; flex-direction: column; gap: 1rem; background: rgba(22, 23, 26, 0.5); border: 1px solid rgba(255, 255, 255, 0.04); border-radius: 12px; padding: 1.25rem; box-sizing: border-box;",
                    
                    h3 { style: "margin: 0 0 0.5rem 0; font-size: 0.95rem; font-weight: 600; color: #ff8a00; display: flex; align-items: center; gap: 8px;",
                        Sparkles { size: 16 }
                        "Keyword Alerts Configuration"
                    }
                    
                    // Add new pattern input
                    div {
                        style: "display: flex; flex-direction: column; gap: 8px;",
                        div {
                            style: "position: relative; display: flex; align-items: center;",
                            input {
                                style: "width: 100%; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.08); border-radius: 8px; padding: 10px 40px 10px 12px; font-size: 0.8rem; color: #ffffff; outline: none; transition: border-color 0.2s; box-sizing: border-box;",
                                placeholder: "e.g. discord, youtube, banking",
                                value: "{new_pattern}",
                                oninput: move |e| new_pattern.set(e.value().clone()),
                                onkeydown: move |e| {
                                    if e.key() == Key::Enter {
                                        handle_add_rule();
                                    }
                                }
                            }
                            button {
                                style: "position: absolute; right: 6px; top: 50%; transform: translateY(-50%); background: #ff8a00; border: none; border-radius: 6px; width: 28px; height: 28px; display: flex; align-items: center; justify-content: center; color: white; cursor: pointer; transition: all 0.2s;",
                                onclick: move |_| handle_add_rule(),
                                Plus { size: 16 }
                            }
                        }
                        span { style: "font-size: 0.7rem; color: #a1a1a6; line-height: 1.3;",
                            "Beacons match these patterns (case-insensitive) against client's foreground window titles."
                        }
                    }

                    div {
                        style: "width: 100%; height: 1px; background: rgba(255,255,255,0.06); margin: 0.5rem 0;"
                    }

                    // Active Keywords Header
                    div {
                        style: "display: flex; align-items: center; justify-content: space-between;",
                        span { style: "font-size: 0.75rem; font-weight: 600; color: #a1a1a6; text-transform: uppercase; letter-spacing: 0.05em;",
                            "Active Keywords"
                        }
                        span { style: "font-size: 0.7rem; background: rgba(255, 255, 255, 0.05); padding: 2px 6px; border-radius: 12px; color: #cbd5e1; font-weight: 500;",
                            "{rules().len()}"
                        }
                    }

                    // Keyword list
                    div {
                        style: "flex: 1; overflow-y: auto; display: flex; flex-direction: column; gap: 8px; padding-right: 2px; scrollbar-width: thin;",
                        if rules().is_empty() {
                            div {
                                style: "flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 2rem 0; color: #64748b; font-size: 0.75rem; text-align: center; gap: 8px;",
                                span { style: "opacity: 0.25; display: inline-flex; align-items: center; justify-content: center;",
                                    Search { size: 36 }
                                }
                                span { "No trigger keywords set." }
                            }
                        } else {
                            for r in rules() {
                                div {
                                    key: "{r.id}",
                                    style: "display: flex; align-items: center; justify-content: space-between; background: rgba(255,255,255,0.02); border: 1px solid rgba(255,255,255,0.03); border-radius: 8px; padding: 8px 10px; font-size: 0.8rem; transition: background 0.15s; hover:background: rgba(255,255,255,0.05);",
                                    
                                    div { style: "display: flex; align-items: center; gap: 8px; min-width: 0;",
                                        span { style: "width: 6px; height: 6px; border-radius: 50%; background: #ff8a00; flex-shrink: 0;" }
                                        span { style: "font-weight: 600; color: #cbd5e1; font-family: monospace; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;",
                                            "{r.pattern}"
                                        }
                                    }
                                    
                                    button {
                                        style: "background: transparent; border: none; color: #94a3b8; cursor: pointer; display: flex; align-items: center; padding: 4px; border-radius: 4px; transition: all 0.15s; hover:color: #f87171; hover:background: rgba(248,113,113,0.05);",
                                        title: "Delete keyword trigger",
                                        onclick: move |_| handle_delete_rule(r.id),
                                        Trash2 { size: 13 }
                                    }
                                }
                            }
                        }
                    }

                    // Status Bar inside Config panel
                    if let Some(msg) = status_message() {
                        div {
                            style: format!("display: flex; align-items: center; gap: 6px; padding: 8px; border-radius: 6px; font-size: 0.72rem; line-height: 1.2; {}",
                                if status_is_error() {
                                    "background: rgba(239, 68, 68, 0.08); border: 1px solid rgba(239, 68, 68, 0.12); color: #f87171;"
                                } else {
                                    "background: rgba(16, 185, 129, 0.08); border: 1px solid rgba(16, 185, 129, 0.12); color: #34d399;"
                                }
                            ),
                            span { "{msg}" }
                        }
                    }
                }

                // Right Column: Matched Alert Logs Feed
                div {
                    style: "flex: 1; display: flex; flex-direction: column; gap: 1rem; background: rgba(22, 23, 26, 0.5); border: 1px solid rgba(255, 255, 255, 0.04); border-radius: 12px; padding: 1.25rem; box-sizing: border-box; min-width: 0;",
                    
                    // Alert Feed Header & Search
                    div {
                        style: "display: flex; align-items: center; justify-content: space-between; gap: 1rem; flex-wrap: wrap;",
                        h3 { style: "margin: 0; font-size: 0.95rem; font-weight: 600; color: #e52e71; display: flex; align-items: center; gap: 8px;",
                            span { style: "display: flex; align-items: center; animation: pulse 2s infinite;",
                                TriangleAlert { size: 16 }
                            }
                            "Triggered Alert Logs Feed"
                        }
                        
                        // Search bar
                        div {
                            style: "position: relative; width: 240px; display: flex; align-items: center;",
                            input {
                                style: "width: 100%; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.08); border-radius: 6px; padding: 6px 10px 6px 30px; font-size: 0.75rem; color: #ffffff; outline: none; box-sizing: border-box;",
                                placeholder: "Filter alerts...",
                                value: "{search_query}",
                                oninput: move |e| search_query.set(e.value().clone())
                            }
                            span { style: "position: absolute; left: 8px; color: #64748b; display: flex; align-items: center;",
                                Search { size: 12 }
                            }
                        }
                    }

                    // Alerts Stream Container (Scrollable)
                    div {
                        style: "flex: 1; overflow-y: auto; display: flex; flex-direction: column; gap: 10px; padding-right: 2px; scrollbar-width: thin;",
                        
                        if filtered_alerts.is_empty() {
                            div {
                                style: "flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; padding: 4rem 1rem; color: #64748b; font-size: 0.8rem; text-align: center; gap: 12px;",
                                span { style: "opacity: 0.25; display: inline-flex; align-items: center; justify-content: center;",
                                    BellOff { size: 44 }
                                }
                                span { "No matching window watcher alerts have been recorded." }
                            }
                        } else {
                            for alert in filtered_alerts {
                                div {
                                    key: "{alert.id}",
                                    style: "position: relative; display: flex; align-items: center; justify-content: space-between; background: rgba(22, 23, 26, 0.7); border: 1px solid rgba(255, 255, 255, 0.04); border-left: 3px solid #e52e71; border-radius: 8px; padding: 12px 14px; gap: 16px; box-shadow: 0 4px 10px rgba(0,0,0,0.1);",
                                    
                                    // Alert details
                                    div {
                                        style: "display: flex; flex-direction: column; gap: 6px; min-width: 0;",
                                        
                                        // Window title (Premium big label)
                                        div {
                                            style: "font-size: 0.85rem; font-weight: 700; color: #f8fafc; font-family: sans-serif; white-space: nowrap; overflow: hidden; text-overflow: ellipsis;",
                                            "{alert.window_title}"
                                        }
                                        
                                        // Metatags: Pattern & Timestamp
                                        div {
                                            style: "display: flex; align-items: center; gap: 12px; font-size: 0.72rem; color: #94a3b8;",
                                            
                                            // Pattern match indicator
                                            span { style: "display: flex; align-items: center; gap: 4px; background: rgba(229,46,113,0.08); border: 1px solid rgba(229,46,113,0.15); color: #f472b6; padding: 2px 6px; border-radius: 4px; font-family: monospace; font-weight: 600;",
                                                "Pattern: \"{alert.matched_pattern}\""
                                            }
                                            
                                            // Elapsed relative/absolute timestamp
                                            span { style: "display: flex; align-items: center; gap: 4px; opacity: 0.8;",
                                                "Logged: {format_time(&alert.created_at)}"
                                            }
                                        }
                                    }
                                    
                                    // Quick dismiss action button
                                    button {
                                        style: "background: rgba(255,255,255,0.02); border: 1px solid rgba(255,255,255,0.04); color: #94a3b8; cursor: pointer; display: flex; align-items: center; justify-content: center; padding: 6px; border-radius: 6px; transition: all 0.2s; hover:color: #ef4444; hover:background: rgba(239,68,68,0.06); hover:border-color: rgba(239,68,68,0.15);",
                                        title: "Dismiss alert log",
                                        onclick: move |_| handle_delete_alert(alert.id),
                                        Trash2 { size: 14 }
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
