use dioxus::prelude::*;
use shared::models::taskmanager::ProcessInfo;

#[component]
pub fn ProcessesTab(processes: Vec<ProcessInfo>, on_kill: EventHandler<u32>) -> Element {
    rsx! {
        div {
            style: "display: flex; flex-direction: column; height: 100%;",
            div {
                style: "display: flex; justify-content: space-between; align-items: center; margin-bottom: 1rem;",
                h3 { style: "margin: 0; font-size: 1.1rem; color: #e2e8f0;", "Running Processes ({processes.len()})" }
            }
            
            div {
                style: "flex: 1; overflow-y: auto; background: rgba(0,0,0,0.2); border: 1px solid rgba(255,255,255,0.05); border-radius: 8px;",
                table {
                    style: "width: 100%; border-collapse: collapse; text-align: left;",
                    thead {
                        style: "position: sticky; top: 0; background: rgba(15, 23, 42, 0.95); backdrop-filter: blur(4px);",
                        tr {
                            th { style: "padding: 1rem; color: #94a3b8; font-weight: 500; font-size: 0.85rem; border-bottom: 1px solid rgba(255,255,255,0.1);", "Name" }
                            th { style: "padding: 1rem; color: #94a3b8; font-weight: 500; font-size: 0.85rem; border-bottom: 1px solid rgba(255,255,255,0.1);", "PID" }
                            th { style: "padding: 1rem; color: #94a3b8; font-weight: 500; font-size: 0.85rem; border-bottom: 1px solid rgba(255,255,255,0.1);", "User" }
                            th { style: "padding: 1rem; color: #94a3b8; font-weight: 500; font-size: 0.85rem; border-bottom: 1px solid rgba(255,255,255,0.1);", "CPU" }
                            th { style: "padding: 1rem; color: #94a3b8; font-weight: 500; font-size: 0.85rem; border-bottom: 1px solid rgba(255,255,255,0.1);", "Memory" }
                            th { style: "padding: 1rem; color: #94a3b8; font-weight: 500; font-size: 0.85rem; border-bottom: 1px solid rgba(255,255,255,0.1);", "Actions" }
                        }
                    }
                    tbody {
                        for process in processes {
                            tr {
                                style: "border-bottom: 1px solid rgba(255,255,255,0.02); hover: background: rgba(255,255,255,0.05); transition: background 0.1s;",
                                td { style: "padding: 0.75rem 1rem; font-weight: 500; color: #e2e8f0;", "{process.name}" }
                                td { style: "padding: 0.75rem 1rem; font-family: monospace; color: #94a3b8;", "{process.pid}" }
                                td { style: "padding: 0.75rem 1rem; color: #cbd5e1;", "{process.user}" }
                                td { style: "padding: 0.75rem 1rem; color: #cbd5e1;", "{process.cpu_usage:.1}%" }
                                td { style: "padding: 0.75rem 1rem; color: #cbd5e1;", "{process.memory_bytes / 1024 / 1024} MB" }
                                td { style: "padding: 0.75rem 1rem;",
                                    button {
                                        style: "background: rgba(239, 68, 68, 0.1); color: #ef4444; border: 1px solid rgba(239, 68, 68, 0.2); padding: 0.25rem 0.5rem; border-radius: 4px; font-size: 0.8rem; cursor: pointer; transition: all 0.2s;",
                                        onclick: move |_| on_kill.call(process.pid),
                                        "End Task"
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
