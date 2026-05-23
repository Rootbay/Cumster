use dioxus::prelude::*;
use shared::models::taskmanager::NetworkInfo;

#[component]
pub fn NetworkTab(network: Option<NetworkInfo>) -> Element {
    match network {
        Some(net) => rsx! {
            div {
                style: "display: flex; flex-direction: column; gap: 1.5rem; height: 100%;",
                h3 { style: "margin: 0; font-size: 1.1rem; color: #e2e8f0;", "Network Interfaces" }
                
                div {
                    style: "flex: 1; overflow-y: auto; display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 1rem;",
                    for interface in net.interfaces {
                        div {
                            style: "background: rgba(0,0,0,0.2); border: 1px solid rgba(255,255,255,0.05); border-radius: 12px; padding: 1.5rem; display: flex; flex-direction: column; gap: 0.75rem;",
                            div { style: "display: flex; align-items: center; gap: 0.5rem;",
                                span { style: "font-size: 1.2rem;", "🌐" }
                                span { style: "font-weight: 500; color: #e2e8f0;", "{interface.name}" }
                            }
                            div { style: "font-family: monospace; font-size: 0.85rem; color: #64748b;", "MAC: {interface.mac}" }
                            
                            div { style: "margin-top: 0.5rem; display: flex; flex-direction: column; gap: 0.5rem;",
                                div { style: "display: flex; justify-content: space-between; font-size: 0.9rem;",
                                    span { style: "color: #94a3b8;", "Received" }
                                    span { style: "color: #a7f3d0;", "{interface.bytes_received / 1024 / 1024} MB" }
                                }
                                div { style: "display: flex; justify-content: space-between; font-size: 0.9rem;",
                                    span { style: "color: #94a3b8;", "Transmitted" }
                                    span { style: "color: #d97706;", "{interface.bytes_transmitted / 1024 / 1024} MB" }
                                }
                            }
                        }
                    }
                }
            }
        },
        None => rsx! {
            div { style: "display: flex; justify-content: center; align-items: center; height: 100%; color: #94a3b8;", "Loading network data..." }
        }
    }
}
