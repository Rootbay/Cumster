use dioxus::prelude::*;
use shared::models::client::ClientInfo;
use lucide_dioxus::{Cpu, Monitor, HardDrive, Globe};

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
        "Administrator"
    } else {
        "Standard User"
    };

    let (admin_bg, admin_border, admin_color) = if info.is_admin || is_system {
        ("rgba(239, 68, 68, 0.08)", "rgba(239, 68, 68, 0.2)", "var(--severity-high)")
    } else {
        ("rgba(255, 255, 255, 0.03)", "rgba(255, 255, 255, 0.06)", "var(--text-secondary)")
    };

    let ram_used = info.ram_usage as f64;
    let ram_total = info.total_memory as f64;
    let ram_pct = if ram_total > 0.0 { (ram_used / ram_total) * 100.0 } else { 0.0 };
    let ram_used_gb = ram_used / 1_073_741_824.0;
    let ram_total_gb = ram_total / 1_073_741_824.0;

    let av_str = info.antivirus.as_ref().map(|v| v.join(", ")).unwrap_or_else(|| "None Detected".to_string());
    
    // Determine the general state of antivirus.
    // If any AV is "(Active)", it's fully active.
    // If there are AVs but none are active, we highlight in warning color (e.g. yellow or orange/secondary).
    // If no AV is detected, it's danger color (high severity red).
    let av_color = if info.antivirus.is_none() || info.antivirus.as_ref().map(|v| v.is_empty()).unwrap_or(true) {
        "var(--severity-high)" // Red
    } else if av_str.contains("(Active)") {
        "var(--status-online)" // Green
    } else {
        "var(--status-offline)" // Offline/Inactive color (gray or amber/warning)
    };

    rsx! {
        div { style: "width: 100%; max-width: 900px; margin: 0 auto; padding: 0; color: var(--text-primary); box-sizing: border-box; display: flex; flex-direction: column; gap: 0.75rem;",
            
            // Header panel (horizontal profile card)
            div { 
                style: "background: linear-gradient(135deg, rgba(255, 123, 36, 0.04) 0%, rgba(20, 20, 25, 0.6) 100%); padding: 0.85rem 1rem; border-radius: 4px; border: 1px solid rgba(255, 123, 36, 0.15); display: flex; align-items: center; justify-content: space-between; gap: 1rem;",
                
                div { style: "display: flex; align-items: center; gap: 12px;",
                    div { style: "width: 42px; height: 42px; border-radius: 4px; background: rgba(255, 123, 36, 0.08); display: flex; align-items: center; justify-content: center; border: 1px solid rgba(255, 123, 36, 0.15);",
                        Monitor { size: 22, style: "color: var(--accent);" }
                    }
                    div { style: "display: flex; flex-direction: column; gap: 2px;",
                        h3 { style: "margin: 0; font-size: 1.05rem; font-weight: 700; color: var(--text-primary); letter-spacing: -0.01em;",
                            "{info.username}@{info.hostname}"
                        }
                        span { style: "font-family: monospace; font-size: 0.7rem; color: var(--text-secondary);",
                            "HWID: {info.hwid}"
                        }
                    }
                }

                div { style: "display: flex; align-items: center; gap: 8px;",
                    // Privilege badge
                    span { 
                        style: "background: {admin_bg}; border: 1px solid {admin_border}; color: {admin_color}; padding: 3px 8px; border-radius: 4px; font-size: 0.72rem; font-weight: 600;", 
                        "{admin_text}" 
                    }
                    // Country/IP badge
                    span { 
                        style: "background: rgba(255, 255, 255, 0.03); border: 1px solid rgba(255, 255, 255, 0.06); color: var(--text-secondary); padding: 3px 8px; border-radius: 4px; font-size: 0.72rem; display: flex; align-items: center; gap: 4px;",
                        Globe { size: 12 }
                        "{info.geo_location.as_deref().unwrap_or(\"Unknown\")} ({info.ip_address.as_deref().unwrap_or(\"Unknown\")})"
                    }
                }
            }

            // Responsive flex content wrapping
            div { style: "display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: start; width: 100%;",
                
                // Left Column: System specs list
                div { style: "flex: 1 1 450px; min-width: 320px; background: rgba(255, 255, 255, 0.015); padding: 1rem; border-radius: 4px; border: 1px solid rgba(255, 255, 255, 0.04); backdrop-filter: blur(16px); display: flex; flex-direction: column; gap: 0.75rem;",
                    div { class: "flex items-center gap-2 pb-2 border-b border-white/5",
                        Cpu { size: 15, style: "color: var(--accent);" }
                        span { class: "font-semibold text-xs text-[var(--accent)] uppercase tracking-wide", "System & Hardware" }
                    }
                    
                    div { style: "display: flex; flex-direction: column; gap: 8px; font-size: 0.8rem;",
                        div { class: "flex justify-between items-start py-1 border-b border-white/[0.02]",
                            span { class: "text-[var(--text-secondary)] flex-shrink-0 mr-4", "Operating System" }
                            span { class: "text-[var(--text-primary)] text-right font-medium break-all", "{info.os_version} ({info.arch})" }
                        }
                        div { class: "flex justify-between items-center py-1 border-b border-white/[0.02]",
                            span { class: "text-[var(--text-secondary)]", "System Locale" }
                            span { class: "text-[var(--text-primary)] font-medium", "{info.locale}" }
                        }
                        div { class: "flex justify-between items-start py-1 border-b border-white/[0.02]",
                            span { class: "text-[var(--text-secondary)] flex-shrink-0 mr-4", "Processor" }
                            span { class: "text-[var(--text-primary)] text-right font-medium break-words", "{info.cpu_name} ({info.cpu_cores} Cores)" }
                        }
                        div { class: "flex justify-between items-center py-1 border-b border-white/[0.02]",
                            span { class: "text-[var(--text-secondary)]", "Domain / Workgroup" }
                            span { class: "text-[var(--text-primary)] font-medium", "{info.domain}" }
                        }
                        div { class: "flex justify-between items-center py-1 border-b border-white/[0.02]",
                            span { class: "text-[var(--text-secondary)]", "Geo ISP" }
                            span { class: "text-[var(--text-primary)] font-medium", "{info.isp.as_deref().unwrap_or(\"Unknown\")}" }
                        }
                        div { class: "flex justify-between items-start py-1 border-b border-white/[0.02]",
                            span { class: "text-[var(--text-secondary)] flex-shrink-0 mr-4", "Active Antivirus" }
                            span { 
                                class: "text-right font-semibold truncate max-w-[240px]", 
                                title: "{av_str}",
                                style: "color: {av_color}; cursor: help;", 
                                "{av_str}" 
                            }
                        }
                        div { class: "flex justify-between items-center py-1 border-b border-white/[0.02]",
                            span { class: "text-[var(--text-secondary)]", "System Uptime" }
                            span { class: "text-[var(--text-primary)] font-medium", "{format_uptime(info.uptime)}" }
                        }
                        div { class: "flex justify-between items-center py-1 border-b border-white/[0.02]",
                            span { class: "text-[var(--text-secondary)]", "Last Boot Timestamp" }
                            span { class: "text-[var(--text-primary)] font-medium", "{format_timestamp(info.last_boot)}" }
                        }
                        div { class: "flex justify-between items-start py-1 border-b border-white/[0.02]",
                            span { class: "text-[var(--text-secondary)] flex-shrink-0 mr-4", "Active Window" }
                            span { class: "text-[var(--status-online)] text-right font-semibold break-words", "{info.active_window.as_deref().unwrap_or(\"None\")}" }
                        }
                        
                        // CPU load telemetry bar
                        div { class: "flex flex-col gap-1 mt-2",
                            div { class: "flex justify-between text-xs",
                                span { class: "text-[var(--text-secondary)]", "CPU Load" }
                                span { class: "font-semibold text-[var(--accent)]", "{info.cpu_usage:.1}%" }
                            }
                            div { class: "w-full h-1.5 bg-white/5 rounded-full overflow-hidden mt-1",
                                div { class: "h-full bg-[var(--accent)] transition-all duration-300", style: "width: {info.cpu_usage:.1}%;" }
                            }
                        }
                        
                        // RAM load telemetry bar
                        div { class: "flex flex-col gap-1 mt-1",
                            div { class: "flex justify-between text-xs",
                                span { class: "text-[var(--text-secondary)]", "RAM Utilization" }
                                span { class: "font-semibold text-[var(--accent)]", "{ram_used_gb:.2} / {ram_total_gb:.2} GB ({ram_pct:.1}%)" }
                            }
                            div { class: "w-full h-1.5 bg-white/5 rounded-full overflow-hidden mt-1",
                                div { class: "h-full bg-[var(--accent)] transition-all duration-300", style: "width: {ram_pct:.1}%;" }
                            }
                        }
                    }
                }
                
                // Right Column: Storage & Networks
                div { style: "flex: 1 1 350px; min-width: 280px; display: flex; flex-direction: column; gap: 0.75rem;",
                    
                    // Storage Volumes
                    div { style: "background: rgba(255, 255, 255, 0.015); padding: 1rem; border-radius: 4px; border: 1px solid rgba(255, 255, 255, 0.04); backdrop-filter: blur(16px); display: flex; flex-direction: column; gap: 0.75rem;",
                        div { class: "flex items-center gap-2 pb-2 border-b border-white/5",
                            HardDrive { size: 15, style: "color: var(--accent);" }
                            span { class: "font-semibold text-xs text-[var(--accent)] uppercase tracking-wide", "Storage Volumes" }
                        }
                        
                        div { style: "display: flex; flex-direction: column; gap: 10px;",
                            for disk in info.disks {
                                {
                                    let disk_total = disk.total_space as f64;
                                    let disk_avail = disk.available_space as f64;
                                    let disk_used = disk_total - disk_avail;
                                    let disk_pct = if disk_total > 0.0 { (disk_used / disk_total) * 100.0 } else { 0.0 };
                                    let disk_used_gb = disk_used / 1_073_741_824.0;
                                    let disk_total_gb = disk_total / 1_073_741_824.0;
                                    
                                    rsx! {
                                        div { class: "flex flex-col gap-1",
                                            div { class: "flex justify-between text-[11px] font-semibold",
                                                span { class: "text-[var(--text-primary)]", "{disk.name} ({disk.file_system})" }
                                                span { class: "text-[var(--text-secondary)]", "{disk_used_gb:.1} / {disk_total_gb:.1} GB ({disk_pct:.1}%)" }
                                            }
                                            div { class: "w-full h-1 bg-white/5 rounded-full overflow-hidden mt-1",
                                                div { class: "h-full bg-[var(--accent)]", style: "width: {disk_pct:.1}%;" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    
                    // Network Adapters
                    div { style: "background: rgba(255, 255, 255, 0.015); padding: 1rem; border-radius: 4px; border: 1px solid rgba(255, 255, 255, 0.04); backdrop-filter: blur(16px); display: flex; flex-direction: column; gap: 0.75rem;",
                        div { class: "flex items-center gap-2 pb-2 border-b border-white/5",
                            Globe { size: 15, style: "color: var(--accent);" }
                            span { class: "font-semibold text-xs text-[var(--accent)] uppercase tracking-wide", "Network Adapters" }
                        }
                        
                        div { style: "display: flex; flex-direction: column; gap: 8px; font-size: 0.78rem;",
                            for net in info.networks {
                                div { class: "flex justify-between items-center py-1 border-b border-white/[0.02]",
                                    span { class: "text-[var(--text-primary)] font-medium truncate max-w-[120px]", title: "{net.name}", "{net.name}" }
                                    span { class: "font-mono text-[var(--text-secondary)] text-xs", "{net.mac_address}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
