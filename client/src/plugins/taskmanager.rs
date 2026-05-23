use crate::plugins::Plugin;
use anyhow::Result;
use async_trait::async_trait;
use shared::models::taskmanager::{
    NetworkInfo, NetworkInterfaceInfo, PerformanceInfo, ProcessInfo, TaskManagerRequest,
    TaskManagerResponse, TcpConnectionInfo,
};
use shared::protocol::command::ACTION_TASK_MANAGER;
use std::sync::Arc;
use sysinfo::{Networks, System, Users};
use tokio::sync::Mutex;

pub struct TaskManagerPlugin {
    system: Arc<Mutex<System>>,
    networks: Arc<Mutex<Networks>>,
    users: Arc<Mutex<Users>>,
}

impl Default for TaskManagerPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskManagerPlugin {
    #[must_use]
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();
        let nets = Networks::new_with_refreshed_list();
        let users = Users::new_with_refreshed_list();
        Self {
            system: Arc::new(Mutex::new(sys)),
            networks: Arc::new(Mutex::new(nets)),
            users: Arc::new(Mutex::new(users)),
        }
    }

    async fn handle_request(&self, req: TaskManagerRequest) -> Result<TaskManagerResponse> {
        let mut sys = self.system.lock().await;

        match req {
            TaskManagerRequest::GetProcesses => {
                sys.refresh_processes();

                let mut users = self.users.lock().await;
                users.refresh_list();

                let mut processes = Vec::new();
                for (pid, process) in sys.processes() {
                    let user_name = if let Some(uid) = process.user_id() {
                        if let Some(user) = users.get_user_by_id(uid) {
                            user.name().to_string()
                        } else {
                            "Unknown".to_string()
                        }
                    } else {
                        "Unknown".to_string()
                    };

                    processes.push(ProcessInfo {
                        pid: pid.as_u32(),
                        name: process.name().to_string(),
                        cpu_usage: process.cpu_usage(),
                        memory_bytes: process.memory(),
                        user: user_name,
                    });
                }
                Ok(TaskManagerResponse::ProcessList(processes))
            }
            TaskManagerRequest::KillProcess { pid } => {
                sys.refresh_processes();
                let success = if let Some(process) = sys.process(sysinfo::Pid::from_u32(pid)) {
                    process.kill()
                } else {
                    false
                };

                let error = if success {
                    None
                } else {
                    Some("Process not found or access denied".to_string())
                };

                Ok(TaskManagerResponse::Killed { success, error })
            }
            TaskManagerRequest::GetPerformance => {
                sys.refresh_cpu();
                sys.refresh_memory();

                let cpu_usage_total = sys.global_cpu_info().cpu_usage();

                Ok(TaskManagerResponse::Performance(PerformanceInfo {
                    cpu_usage_total,
                    memory_total_bytes: sys.total_memory(),
                    memory_used_bytes: sys.used_memory(),
                    swap_total_bytes: sys.total_swap(),
                    swap_used_bytes: sys.used_swap(),
                }))
            }
            TaskManagerRequest::GetNetwork => {
                let mut networks = self.networks.lock().await;
                networks.refresh_list();
                networks.refresh();

                let mut interfaces = Vec::new();
                for (interface_name, data) in networks.iter() {
                    interfaces.push(NetworkInterfaceInfo {
                        name: interface_name.clone(),
                        mac: data.mac_address().to_string(),
                        bytes_received: data.total_received(),
                        bytes_transmitted: data.total_transmitted(),
                    });
                }

                Ok(TaskManagerResponse::Network(NetworkInfo { interfaces }))
            }
            TaskManagerRequest::GetConnections => {
                let conns = tokio::task::spawn_blocking(move || {
                    let mut conns = Vec::new();
                    let af_flags =
                        netstat2::AddressFamilyFlags::IPV4 | netstat2::AddressFamilyFlags::IPV6;
                    let proto_flags = netstat2::ProtocolFlags::TCP;

                    if let Ok(sockets) = netstat2::get_sockets_info(af_flags, proto_flags) {
                        for socket in sockets {
                            if let netstat2::ProtocolSocketInfo::Tcp(tcp_info) =
                                socket.protocol_socket_info
                            {
                                let state_str = format!("{:?}", tcp_info.state).to_uppercase();
                                conns.push(TcpConnectionInfo {
                                    local_ip: tcp_info.local_addr.to_string(),
                                    local_port: tcp_info.local_port,
                                    remote_ip: tcp_info.remote_addr.to_string(),
                                    remote_port: tcp_info.remote_port,
                                    state: state_str,
                                    pid: socket.associated_pids.first().copied(),
                                });
                            }
                        }
                    }
                    conns
                })
                .await?;

                Ok(TaskManagerResponse::Connections(conns))
            }
        }
    }
}

#[async_trait]
impl Plugin for TaskManagerPlugin {
    fn id(&self) -> u16 {
        5
    }

    fn name(&self) -> &'static str {
        "taskmanager"
    }

    async fn handle_message(&self, action_id: u16, payload: &[u8]) -> Result<Option<Vec<u8>>> {
        if action_id == ACTION_TASK_MANAGER {
            match bincode::deserialize::<TaskManagerRequest>(payload) {
                Ok(req) => {
                    let response = self.handle_request(req).await?;
                    let encoded = bincode::serialize(&response)?;
                    Ok(Some(encoded))
                }
                Err(e) => {
                    tracing::error!("Failed to parse TaskManagerRequest: {}", e);
                    let resp = TaskManagerResponse::Error(e.to_string());
                    Ok(Some(bincode::serialize(&resp)?))
                }
            }
        } else {
            Ok(None)
        }
    }
}
