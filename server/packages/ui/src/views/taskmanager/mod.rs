use dioxus::prelude::*;
use shared::models::task::TaskResult;
use shared::models::taskmanager::{NetworkInfo, PerformanceInfo, ProcessInfo, TaskManagerRequest, TaskManagerResponse, TcpConnectionInfo};
use crate::auth_state::AuthState;
use lucide_dioxus::{Cpu, Activity, Globe, Plug};

mod processes;
mod performance;
mod network;
mod connections;

pub use processes::ProcessesTab;
pub use performance::PerformanceTab;
pub use network::NetworkTab;
pub use connections::ConnectionsTab;

#[derive(PartialEq, Clone, Copy)]
pub enum Tab {
    Processes,
    Performance,
    Network,
    Connections,
}

#[component]
pub fn TaskManager(hwid: String) -> Element {
    let auth = use_context::<AuthState>();
    let mut active_tab = use_signal(|| Tab::Processes);
    
    // Data state
    let mut processes = use_signal(Vec::<ProcessInfo>::new);
    let mut performance = use_signal(|| None::<PerformanceInfo>);
    let mut network = use_signal(|| None::<NetworkInfo>);
    let mut connections = use_signal(Vec::<TcpConnectionInfo>::new);
    
    let mut last_result_id = use_signal(|| 0i64);
    
    // Polling loop for results
    let poll_hwid = hwid.clone();
    use_future(move || {
        let poll_hwid = poll_hwid.clone();
        async move {
            loop {
                crate::sleep(std::time::Duration::from_secs(2)).await;

                if poll_hwid.is_empty() {
                    continue;
                }

                let url = format!(
                    "{}/api/clients/{}/results?plugin_id=5&since_id={}",
                    AuthState::api_url(),
                    poll_hwid,
                    last_result_id.peek()
                );

                if let Some(client) = auth.api_client() {
                    if let Ok(resp) = client.get(&url).send().await {
                        if let Ok(results) = resp.json::<Vec<TaskResult>>().await {
                            for result in results {
                                if result.id > *last_result_id.peek() {
                                    last_result_id.set(result.id);
                                }

                                if let Some(data) = &result.data {
                                    if let Ok(task_resp) = serde_json::from_value::<TaskManagerResponse>(data.clone()) {
                                        match task_resp {
                                            TaskManagerResponse::ProcessList(list) => {
                                                processes.set(list);
                                            }
                                            TaskManagerResponse::Performance(perf) => {
                                                performance.set(Some(perf));
                                            }
                                            TaskManagerResponse::Network(net) => {
                                                network.set(Some(net));
                                            }
                                            TaskManagerResponse::Connections(list) => {
                                                connections.set(list);
                                            }
                                            TaskManagerResponse::Killed { success, error } => {
                                                if !success {
                                                    tracing::error!("Failed to kill process: {:?}", error);
                                                }
                                            }
                                            TaskManagerResponse::Error(err) => {
                                                tracing::error!("Task Manager error: {}", err);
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
    });

    // Data request function
    let request_data = {
        let hwid = hwid.clone();
        move |req: TaskManagerRequest| {
            let hwid = hwid.clone();
            spawn(async move {
                if let Some(client) = auth.api_client() {
                    let url = format!("{}/api/clients/{}/taskmanager", AuthState::api_url(), hwid);
                    let _ = client.post(&url).json(&req).send().await;
                }
            });
        }
    };

    // Request data on tab change and periodically
    let hwid_for_effect = hwid.clone();
    let request_data_for_effect = request_data.clone();
    use_effect(move || {
        if hwid_for_effect.is_empty() {
            return;
        }
        
        match active_tab() {
            Tab::Processes => request_data_for_effect(TaskManagerRequest::GetProcesses),
            Tab::Performance => request_data_for_effect(TaskManagerRequest::GetPerformance),
            Tab::Network => request_data_for_effect(TaskManagerRequest::GetNetwork),
            Tab::Connections => request_data_for_effect(TaskManagerRequest::GetConnections),
        }
    });

    // Initial load and periodic refresh based on tab
    let request_data_for_future = request_data.clone();
    use_future(move || {
        let request_data_clone = request_data_for_future.clone();
        async move {
            loop {
                crate::sleep(std::time::Duration::from_secs(5)).await;
                // Read the latest active tab inside the loop
                match *active_tab.peek() {
                    Tab::Processes => request_data_clone(TaskManagerRequest::GetProcesses),
                    Tab::Performance => request_data_clone(TaskManagerRequest::GetPerformance),
                    Tab::Network => request_data_clone(TaskManagerRequest::GetNetwork),
                    Tab::Connections => request_data_clone(TaskManagerRequest::GetConnections),
                }
            }
        }
    });

    rsx! {
        div {
            style: "display: flex; flex-direction: row; height: 100%; width: 100%; color: var(--text); font-family: 'Inter', sans-serif; background: transparent; overflow: hidden; box-sizing: border-box;",
            
            // Sidebar
            div {
                id: "navbar",
                style: "display: flex; flex-direction: column; align-items: flex-start; justify-content: flex-start; padding: 2.5rem 1.5rem; margin: 0; margin-right: 1.5rem; width: 280px; height: 100%; background: rgba(28, 25, 23, 0.82); backdrop-filter: blur(18px); -webkit-backdrop-filter: blur(18px); border: 1px solid rgba(168, 162, 158, 0.14); border-top: 1px solid rgba(214, 211, 209, 0.18); border-left: 1px solid rgba(214, 211, 209, 0.08); box-shadow: 0 18px 42px rgba(0, 0, 0, 0.42), inset 0 1px 0 rgba(214, 211, 209, 0.08); border-radius: 14px; flex-shrink: 0; box-sizing: border-box;",
                div {
                    class: "nav-brand",
                    style: "font-size: 1.75rem; font-weight: 800; color: #f4f1ea; margin-bottom: 3rem; padding-left: 0.5rem; font-family: 'Inter', sans-serif; letter-spacing: 0;",
                    "Task Manager"
                }
                
                div {
                    class: "nav-links",
                    style: "display: flex; flex-direction: column; width: 100%; gap: 0.5rem;",
                    for (tab_val, label) in [
                        (Tab::Processes, "Processes"),
                        (Tab::Performance, "Performance"),
                        (Tab::Network, "Network"),
                        (Tab::Connections, "Connections"),
                    ] {
                        button {
                            style: format!(
                                "display: flex; align-items: center; gap: 0.75rem; width: 100%; padding: 1rem 1.5rem; border-radius: 16px; border: {}; background: {}; color: {}; text-align: left; cursor: pointer; transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1); font-size: 1.05rem; font-weight: 500; font-family: 'Inter', sans-serif; box-shadow: none; outline: none; box-sizing: border-box;",
                                if active_tab() == tab_val { "1px solid rgba(217, 119, 6, 0.35)" } else { "1px solid transparent" },
                                if active_tab() == tab_val { "rgba(217, 119, 6, 0.18)" } else { "transparent" },
                                if active_tab() == tab_val { "#f4f1ea" } else { "#94a3b8" }
                            ),
                            onclick: {
                                let request_data_for_click = request_data.clone();
                                move |_| {
                                    active_tab.set(tab_val);
                                    let req_clone = request_data_for_click.clone();
                                    match tab_val {
                                        Tab::Processes => req_clone(TaskManagerRequest::GetProcesses),
                                        Tab::Performance => req_clone(TaskManagerRequest::GetPerformance),
                                        Tab::Network => req_clone(TaskManagerRequest::GetNetwork),
                                        Tab::Connections => req_clone(TaskManagerRequest::GetConnections),
                                    }
                                }
                            },
                            span { style: "display: flex; align-items: center; justify-content: center; width: 1.25rem; height: 1.25rem; color: currentColor;",
                                match tab_val {
                                    Tab::Processes => rsx! { Cpu { size: 18 } },
                                    Tab::Performance => rsx! { Activity { size: 18 } },
                                    Tab::Network => rsx! { Globe { size: 18 } },
                                    Tab::Connections => rsx! { Plug { size: 18 } },
                                }
                            }
                            span { "{label}" }
                        }
                    }
                }
            }
            
            // Main Content Area
            div {
                style: "flex: 1; height: 100%; overflow-y: auto; padding: 0; display: flex; flex-direction: column; box-sizing: border-box;",
                match active_tab() {
                    Tab::Processes => rsx! {
                        ProcessesTab {
                            processes: processes(),
                            on_kill: {
                                let request_data_for_kill = request_data.clone();
                                move |pid| {
                                    let req_clone = request_data_for_kill.clone();
                                    req_clone(TaskManagerRequest::KillProcess { pid });
                                }
                            },
                        }
                    },
                    Tab::Performance => rsx! {
                        PerformanceTab { performance: performance() }
                    },
                    Tab::Network => rsx! {
                        NetworkTab { network: network() }
                    },
                    Tab::Connections => rsx! {
                        ConnectionsTab { connections: connections(), processes: processes() }
                    },
                }
            }
        }
    }
}
