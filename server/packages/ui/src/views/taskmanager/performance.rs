use dioxus::prelude::*;
use shared::models::taskmanager::PerformanceInfo;

#[component]
pub fn PerformanceTab(performance: Option<PerformanceInfo>) -> Element {
    match performance {
        Some(perf) => rsx! {
            div {
                style: "display: flex; flex-direction: column; gap: 2rem;",
                h3 { style: "margin: 0; font-size: 1.1rem; color: #e2e8f0;", "System Performance" }
                
                div {
                    style: "display: grid; grid-template-columns: 1fr 1fr; gap: 1.5rem;",
                    
                    // CPU Card
                    div {
                        style: "background: rgba(0,0,0,0.2); border: 1px solid rgba(255,255,255,0.05); border-radius: 12px; padding: 1.5rem;",
                        div { style: "display: flex; justify-content: space-between; margin-bottom: 1rem;",
                            span { style: "color: #94a3b8; font-size: 0.9rem;", "CPU Usage" }
                            span { style: "color: #d97706; font-weight: 600;", "{perf.cpu_usage_total:.1}%" }
                        }
                        div {
                            style: "width: 100%; height: 8px; background: rgba(255,255,255,0.1); border-radius: 4px; overflow: hidden;",
                            div {
                                style: format!("width: {}%; height: 100%; background: linear-gradient(90deg, #d97706, #15803d); border-radius: 4px; transition: width 0.5s ease;", perf.cpu_usage_total.min(100.0)),
                            }
                        }
                    }
                    
                    // Memory Card
                    div {
                        style: "background: rgba(0,0,0,0.2); border: 1px solid rgba(255,255,255,0.05); border-radius: 12px; padding: 1.5rem;",
                        div { style: "display: flex; justify-content: space-between; margin-bottom: 1rem;",
                            span { style: "color: #94a3b8; font-size: 0.9rem;", "Memory Usage" }
                            span { style: "color: #a7f3d0; font-weight: 600;", "{perf.memory_used_bytes / 1024 / 1024} MB / {perf.memory_total_bytes / 1024 / 1024} MB" }
                        }
                        div {
                            style: "width: 100%; height: 8px; background: rgba(255,255,255,0.1); border-radius: 4px; overflow: hidden;",
                            div {
                                style: format!("width: {}%; height: 100%; background: linear-gradient(90deg, #10b981, #34d399); border-radius: 4px; transition: width 0.5s ease;", (perf.memory_used_bytes as f64 / perf.memory_total_bytes.max(1) as f64) * 100.0),
                            }
                        }
                    }

                    // Swap Card
                    div {
                        style: "background: rgba(0,0,0,0.2); border: 1px solid rgba(255,255,255,0.05); border-radius: 12px; padding: 1.5rem;",
                        div { style: "display: flex; justify-content: space-between; margin-bottom: 1rem;",
                            span { style: "color: #94a3b8; font-size: 0.9rem;", "Swap Usage" }
                            span { style: "color: #fbbf24; font-weight: 600;", "{perf.swap_used_bytes / 1024 / 1024} MB / {perf.swap_total_bytes / 1024 / 1024} MB" }
                        }
                        div {
                            style: "width: 100%; height: 8px; background: rgba(255,255,255,0.1); border-radius: 4px; overflow: hidden;",
                            div {
                                style: format!("width: {}%; height: 100%; background: linear-gradient(90deg, #f59e0b, #fbbf24); border-radius: 4px; transition: width 0.5s ease;", (perf.swap_used_bytes as f64 / perf.swap_total_bytes.max(1) as f64) * 100.0),
                            }
                        }
                    }
                }
            }
        },
        None => rsx! {
            div { style: "display: flex; justify-content: center; align-items: center; height: 100%; color: #94a3b8;", "Loading performance data..." }
        }
    }
}
