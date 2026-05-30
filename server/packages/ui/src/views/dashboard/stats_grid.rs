use dioxus::prelude::*;
use lucide_dioxus::{Users, Wifi, WifiOff, Clock};
use shared::models::auth::DashboardStats;

#[component]
pub fn StatsGrid(stats: Signal<DashboardStats>) -> Element {
    let s = stats();
    let stat_items = vec![
        ("TOTAL CLIENTS", s.total_clients, "var(--text-primary)", "rgba(255,255,255,0.05)"),
        ("ONLINE", s.online_clients, "var(--status-online)", "rgba(0, 208, 132, 0.1)"),
        ("OFFLINE", s.offline_clients, "var(--status-offline)", "rgba(107, 107, 120, 0.1)"),
        ("PENDING TASKS", s.pending_tasks, "var(--severity-medium)", "rgba(255, 184, 0, 0.1)"),
    ];

    rsx! {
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
    }
}
