use dioxus::prelude::*;
use shared::models::task::TaskResult;
use shared::models::taskmanager::{NetworkInfo, PerformanceInfo, ProcessInfo, TaskManagerRequest, TaskManagerResponse, TcpConnectionInfo};
use crate::auth_state::AuthState;
use crate::tab_state::TabState;
use lucide_dioxus::{Cpu, Activity, Globe, Plug, RefreshCw};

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
    let tab_state = use_context::<TabState>();
    let display_name = tab_state.tabs.read()
        .iter()
        .find(|t| t.client_hwid.as_deref() == Some(hwid.as_str()))
        .map(|t| {
            let user = t.client_username.as_deref().unwrap_or("Unknown");
            let host = t.client_hostname.as_deref().unwrap_or("Unknown");
            format!("{}@{}", user, host)
        })
        .unwrap_or_else(|| hwid.chars().take(8).collect::<String>());

    let mut active_tab = use_signal(|| Tab::Processes);
    
    // Data state
    let mut processes = use_signal(Vec::<ProcessInfo>::new);
    let mut performance = use_signal(|| None::<PerformanceInfo>);
    let mut network = use_signal(|| None::<NetworkInfo>);
    let mut connections = use_signal(Vec::<TcpConnectionInfo>::new);
    let mut performance_history = use_signal(Vec::<PerformanceInfo>::new);
    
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
                    tracing::info!("TaskManager: Polling results from URL: {}", url);
                    match client.get(&url).send().await {
                        Ok(resp) => {
                            let status = resp.status();
                            if !status.is_success() {
                                tracing::error!("TaskManager: API returned error status: {}", status);
                                continue;
                            }
                            match resp.json::<Vec<TaskResult>>().await {
                                Ok(results) => {
                                    if !results.is_empty() {
                                        tracing::info!("TaskManager: Received {} results", results.len());
                                    }
                                    for result in results {
                                        if result.id > *last_result_id.peek() {
                                            last_result_id.set(result.id);
                                        }

                                        if let Some(data) = &result.data {
                                            match serde_json::from_value::<TaskManagerResponse>(data.clone()) {
                                                Ok(task_resp) => {
                                                    tracing::info!("TaskManager: Successfully deserialized result ID {}", result.id);
                                                    match task_resp {
                                                        TaskManagerResponse::ProcessList(list) => {
                                                            tracing::info!("TaskManager: Set {} processes", list.len());
                                                            processes.set(list);
                                                        }
                                                        TaskManagerResponse::Performance(perf) => {
                                                            tracing::info!("TaskManager: Set PerformanceInfo: CPU={:.1}%", perf.cpu_usage_total);
                                                            performance.set(Some(perf));
                                                        }
                                                        TaskManagerResponse::Network(net) => {
                                                            tracing::info!("TaskManager: Set NetworkInfo with {} interfaces", net.interfaces.len());
                                                            network.set(Some(net));
                                                        }
                                                        TaskManagerResponse::Connections(list) => {
                                                            tracing::info!("TaskManager: Set {} connections", list.len());
                                                            connections.set(list);
                                                        }
                                                        TaskManagerResponse::Killed { success, error } => {
                                                            if !success {
                                                                tracing::error!("Failed to kill process: {:?}", error);
                                                            } else {
                                                                tracing::info!("Process killed successfully");
                                                            }
                                                        }
                                                        TaskManagerResponse::Error(err) => {
                                                            tracing::error!("Task Manager error response: {}", err);
                                                        }
                                                    }
                                                }
                                                Err(e) => {
                                                    tracing::error!("TaskManager: Failed to deserialize TaskManagerResponse from data (ID {}): {:?}. Data value: {:?}", result.id, e, data);
                                                }
                                            }
                                        }
                                    }
                                }
                                Err(e) => {
                                    tracing::error!("TaskManager: Failed to parse results JSON: {:?}", e);
                                }
                            }
                        }
                        Err(e) => {
                            tracing::error!("TaskManager: Failed to send request: {:?}", e);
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
                    tracing::info!("TaskManager: Sending request to client {}: {:?}", hwid, req);
                    match client.post(&url).json(&req).send().await {
                        Ok(resp) => {
                            if !resp.status().is_success() {
                                tracing::error!("TaskManager: Failed to dispatch request: HTTP status {}", resp.status());
                            } else {
                                tracing::info!("TaskManager: Request dispatched successfully");
                            }
                        }
                        Err(e) => {
                            tracing::error!("TaskManager: Failed to send request POST: {:?}", e);
                        }
                    }
                }
            });
        }
    };

    // Track performance history whenever performance updates
    use_effect(move || {
        if let Some(perf) = performance() {
            let mut hist = performance_history.write();
            hist.push(perf);
            if hist.len() > 15 {
                hist.remove(0);
            }
        }
    });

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
            class: "h-full flex flex-col font-['Inter'] text-[var(--text-primary)] bg-transparent",
            
            // Toolbar
            div {
                class: "flex items-center justify-between px-3 py-2 bg-[var(--surface-glass)] border-b border-[var(--border-subtle)]",
                
                // Left Side (Icon + Name + Sub-Tabs)
                div {
                    class: "flex items-center gap-2",
                    Activity { size: 13, style: "color: var(--accent);" }
                    span {
                        class: "text-xs font-medium text-[var(--text-primary)] mr-2",
                        "{display_name}"
                    }
                    
                    div {
                        class: "flex items-center gap-1 bg-[#1a1a1a] rounded px-1 py-0.5 border border-[var(--border-subtle)]",
                        for (tab_val, label) in [
                            (Tab::Processes, "Processes"),
                            (Tab::Performance, "Performance"),
                            (Tab::Network, "Network"),
                            (Tab::Connections, "Connections"),
                        ] {
                            button {
                                class: if active_tab() == tab_val {
                                    "text-[10px] font-mono text-[var(--accent)] bg-[var(--surface-hover)] border-none px-2 py-0.5 rounded cursor-pointer transition-colors"
                                } else {
                                    "text-[10px] font-mono text-[var(--text-secondary)] hover:text-[var(--accent)] bg-transparent border-none px-2 py-0.5 cursor-pointer transition-colors"
                                },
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
                                "{label}"
                            }
                        }
                    }
                }
                
                // Right Side (Controls)
                div {
                    class: "flex items-center gap-1",
                    button {
                        class: "flex items-center justify-center w-7 h-7 rounded transition-colors bg-transparent border-none outline-none cursor-pointer text-[var(--text-secondary)] hover:bg-[var(--surface-hover)] hover:text-[var(--accent)]",
                        title: "Refresh",
                        onclick: {
                            let request_data_for_refresh = request_data.clone();
                            move |_| {
                                let req_clone = request_data_for_refresh.clone();
                                match active_tab() {
                                    Tab::Processes => req_clone(TaskManagerRequest::GetProcesses),
                                    Tab::Performance => req_clone(TaskManagerRequest::GetPerformance),
                                    Tab::Network => req_clone(TaskManagerRequest::GetNetwork),
                                    Tab::Connections => req_clone(TaskManagerRequest::GetConnections),
                                }
                            }
                        },
                        RefreshCw { size: 13 }
                    }
                }
            }
            
            // Main Content Area
            div {
                class: "flex-1 flex flex-col bg-[#0a0a0f] overflow-hidden",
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
                        PerformanceTab { 
                            performance: performance(),
                            history: performance_history()
                        }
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
