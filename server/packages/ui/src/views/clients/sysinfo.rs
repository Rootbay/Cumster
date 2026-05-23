#![cfg(feature = "desktop")]

use dioxus::prelude::*;
use shared::models::client::ClientInfo;

pub fn format_memory(bytes: u64) -> String {
    let gb = bytes as f64 / 1_073_741_824.0;
    format!("{:.2} GB", gb)
}

pub fn format_uptime(secs: u64) -> String {
    let days = secs / 86400;
    let hours = (secs % 86400) / 3600;
    let mins = (secs % 3600) / 60;
    if days > 0 {
        format!("{}d {}h {}m", days, hours, mins)
    } else if hours > 0 {
        format!("{}h {}m", hours, mins)
    } else {
        format!("{}m", mins)
    }
}

pub fn format_timestamp(secs: u64) -> String {
    if secs == 0 {
        return "Unknown".to_string();
    }
    use chrono::{TimeZone, Utc};
    if let chrono::LocalResult::Single(dt) = Utc.timestamp_opt(secs as i64, 0) {
        dt.format("%Y-%m-%d %H:%M:%S UTC").to_string()
    } else {
        "Invalid Time".to_string()
    }
}

#[component]
pub fn SysInfoContent(info: ClientInfo) -> Element {
    let is_system = info.username.ends_with('$') || info.username.to_uppercase() == "SYSTEM";
    let admin_text = if is_system {
        "SYSTEM"
    } else if info.is_admin {
        "Admin"
    } else {
        "User"
    };
    let admin_color = if info.is_admin || is_system { "#ef4444" } else { "#94a3b8" };

    rsx! {
        div { style: "width: 100%; height: 100%; padding: 0; color: white; overflow-y: auto; box-sizing: border-box;",
            h3 { style: "margin-top: 0; color: white; border-bottom: 1px solid rgba(255,255,255,0.1); padding-bottom: 10px; margin-bottom: 20px;",
                "System Intelligence"
            }
            
            div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 20px; margin-bottom: 20px;",
                // Identity & OS
                div { style: "background: rgba(0,0,0,0.2); padding: 15px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.05);",
                    h4 { style: "margin-top: 0; color: #d97706; margin-bottom: 15px; font-weight: 500;", "Identity & Location" }
                    div { style: "display: flex; flex-direction: column; gap: 10px; color: #cbd5e1; font-size: 0.9rem;",
                        div { strong { style: "color: #94a3b8; display: inline-block; width: 100px;", "HWID:" } span { style: "color: #d97706; font-family: monospace;", "{info.hwid}" } }
                        div { strong { style: "color: #94a3b8; display: inline-block; width: 100px;", "Hostname:" } span { "{info.hostname}" } }
                        div { strong { style: "color: #94a3b8; display: inline-block; width: 100px;", "Domain:" } span { "{info.domain}" } }
                        div { strong { style: "color: #94a3b8; display: inline-block; width: 100px;", "Username:" } span { "{info.username}" } }
                        div { strong { style: "color: #94a3b8; display: inline-block; width: 100px;", "Privileges:" } span { style: "color: {admin_color}; font-weight: 600;", "{admin_text}" } }
                        div { strong { style: "color: #94a3b8; display: inline-block; width: 100px;", "Antivirus:" } span { style: "color: #f87171;", "{info.antivirus.as_ref().map(|v| v.join(\", \")).unwrap_or_else(|| \"None / Unknown\".to_string())}" } }
                        div { strong { style: "color: #94a3b8; display: inline-block; width: 100px;", "IP Address:" } span { style: "color: #fbbf24;", "{info.ip_address.as_deref().unwrap_or(\"Unknown\")}" } }
                        div { strong { style: "color: #94a3b8; display: inline-block; width: 100px;", "Location:" } span { "{info.geo_location.as_deref().unwrap_or(\"Unknown\")}" } }
                        div { strong { style: "color: #94a3b8; display: inline-block; width: 100px;", "ISP:" } span { "{info.isp.as_deref().unwrap_or(\"Unknown\")}" } }
                    }
                }

                // Hardware
                div { style: "background: rgba(0,0,0,0.2); padding: 15px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.05);",
                    h4 { style: "margin-top: 0; color: #a8a29e; margin-bottom: 15px; font-weight: 500;", "Hardware Telemetry" }
                    div { style: "display: flex; flex-direction: column; gap: 10px; color: #cbd5e1; font-size: 0.9rem;",
                        div { strong { style: "color: #94a3b8; display: inline-block; width: 100px;", "CPU:" } span { "{info.cpu_name} ({info.cpu_cores} cores)" } }
                        div { strong { style: "color: #94a3b8; display: inline-block; width: 100px;", "CPU Usage:" } span { style: "color: #fbbf24;", "{info.cpu_usage:.1}%" } }
                        div { strong { style: "color: #94a3b8; display: inline-block; width: 100px;", "GPU:" } span { "{info.gpu_name.as_deref().unwrap_or(\"Unknown\")}" } }
                        div { strong { style: "color: #94a3b8; display: inline-block; width: 100px;", "Memory:" } span { "{format_memory(info.ram_usage)} / {format_memory(info.total_memory)}" } }
                        div { strong { style: "color: #94a3b8; display: inline-block; width: 100px;", "OS Version:" } span { "{info.os_version} ({info.arch})" } }
                        div { strong { style: "color: #94a3b8; display: inline-block; width: 100px;", "Locale:" } span { "{info.locale}" } }
                        div { strong { style: "color: #94a3b8; display: inline-block; width: 100px;", "Last Boot:" } span { "{format_timestamp(info.last_boot)}" } }
                        div { strong { style: "color: #94a3b8; display: inline-block; width: 100px;", "Uptime:" } span { "{format_uptime(info.uptime)}" } }
                        div { strong { style: "color: #94a3b8; display: inline-block; width: 100px;", "Active Window:" } span { style: "color: #34d399;", "{info.active_window.as_deref().unwrap_or(\"None\")}" } }
                    }
                }
            }

            div { style: "display: grid; grid-template-columns: 1fr 1fr; gap: 20px;",
                // Disks
                div { style: "background: rgba(0,0,0,0.2); padding: 15px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.05);",
                    h4 { style: "margin-top: 0; color: #34d399; margin-bottom: 15px; font-weight: 500;", "Storage Volumes" }
                    div { style: "display: flex; flex-direction: column; gap: 8px; font-size: 0.85rem; color: #cbd5e1;",
                        for disk in info.disks {
                            div { style: "display: flex; justify-content: space-between; border-bottom: 1px solid rgba(255,255,255,0.05); padding-bottom: 5px;",
                                span { strong { "{disk.name}" } " ({disk.file_system})" }
                                span { style: "color: #94a3b8;", "{format_memory(disk.available_space)} free of {format_memory(disk.total_space)}" }
                            }
                        }
                    }
                }

                // Networks
                div { style: "background: rgba(0,0,0,0.2); padding: 15px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.05);",
                    h4 { style: "margin-top: 0; color: #fbbf24; margin-bottom: 15px; font-weight: 500;", "Network Adapters" }
                    div { style: "display: flex; flex-direction: column; gap: 8px; font-size: 0.85rem; color: #cbd5e1;",
                        for net in info.networks {
                            div { style: "display: flex; justify-content: space-between; border-bottom: 1px solid rgba(255,255,255,0.05); padding-bottom: 5px;",
                                span { "{net.name}" }
                                span { style: "color: #94a3b8; font-family: monospace;", "{net.mac_address}" }
                            }
                        }
                    }
                }
            }
        }
    }
}
