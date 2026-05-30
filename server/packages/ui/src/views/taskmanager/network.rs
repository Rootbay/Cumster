use dioxus::prelude::*;
use shared::models::taskmanager::NetworkInfo;
use lucide_dioxus::Globe;

#[component]
pub fn NetworkTab(network: Option<NetworkInfo>) -> Element {
    match network {
        Some(net) => rsx! {
            div {
                style: "display: flex; flex-direction: column; gap: 16px; padding: 0 16px 16px 16px; box-sizing: border-box; height: 100%; overflow-y: auto;",
                div {
                    style: "display: flex; justify-content: space-between; align-items: center;",
                    span { style: "font-size: 13px; font-weight: 600; color: var(--text-primary); letter-spacing: -0.01em;", "Network Interfaces" }
                }
                
                div {
                    style: "display: grid; grid-template-columns: repeat(auto-fill, minmax(280px, 1fr)); gap: 16px;",
                    for interface in net.interfaces {
                        div {
                            class: "glass-panel",
                            style: "border-radius: 4px; padding: 20px; display: flex; flex-direction: column; gap: 12px; position: relative;",
                            div { style: "display: flex; align-items: center; gap: 8px;",
                                Globe { size: 15, style: "color: var(--accent);" }
                                span { style: "font-weight: 600; color: var(--text-primary); font-size: 13px;", "{interface.name}" }
                            }
                            div { style: "font-family: monospace; font-size: 11px; color: var(--text-secondary);", "MAC: {interface.mac}" }
                            
                            div { style: "margin-top: 4px; display: flex; flex-direction: column; gap: 6px;",
                                div { style: "display: flex; justify-content: space-between; font-size: 12px; font-weight: 500;",
                                    span { style: "color: var(--text-secondary);", "Received" }
                                    span { style: "color: var(--status-online); font-family: monospace;", "{interface.bytes_received / 1024 / 1024} MB" }
                                }
                                div { style: "display: flex; justify-content: space-between; font-size: 12px; font-weight: 500;",
                                    span { style: "color: var(--text-secondary);", "Transmitted" }
                                    span { style: "color: var(--accent); font-family: monospace;", "{interface.bytes_transmitted / 1024 / 1024} MB" }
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
                style: "background: rgba(10, 11, 14, 0.4); backdrop-filter: blur(4px);",
                div {
                    style: "position: relative; width: 24px; height: 24px; display: flex; align-items: center; justify-content: center;",
                    div {
                        style: "position: absolute; width: 100%; height: 100%; border: 2px solid rgba(255, 123, 36, 0.1); border-top-color: var(--accent); border-radius: 50%; animation: premium-spin 0.8s infinite linear; box-shadow: 0 0 8px rgba(255, 123, 36, 0.12);"
                    }
                }
                div {
                    class: "flex flex-col items-center gap-1",
                    span {
                        style: "font-size: 11px; font-weight: 700; color: var(--text-primary); letter-spacing: 0.8px; animation: premium-fade 1.5s infinite ease-in-out;",
                        "RETRIEVING NETWORK INFORMATION"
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
