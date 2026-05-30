use dioxus::prelude::*;
use shared::models::client::ClientInfo;

#[component]
pub fn SystemOverview(clients_list: Signal<Vec<ClientInfo>>) -> Element {
    let clients = clients_list();

    rsx! {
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
