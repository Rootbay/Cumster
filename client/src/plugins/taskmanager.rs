use crate::plugins::Plugin;
use anyhow::Result;
use async_trait::async_trait;
use shared::models::taskmanager::{
    NetworkInfo, NetworkInterfaceInfo, PerformanceInfo, ProcessInfo, TaskManagerRequest,
    TaskManagerResponse, TcpConnectionInfo, TcpState,
};
use shared::protocol::command::ACTION_TASK_MANAGER;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use sysinfo::{CpuRefreshKind, ProcessRefreshKind, System, Users};

struct CachedData {
    last_refresh: Option<Instant>,
    processes: Vec<ProcessInfo>,
    performance: Option<PerformanceInfo>,
}

pub struct TaskManagerPlugin {
    system: Arc<Mutex<System>>,
    #[allow(dead_code)]
    users: Arc<Mutex<Users>>,
    #[allow(dead_code)]
    user_cache: Arc<Mutex<HashMap<sysinfo::Uid, String>>>,
    process_cache: Arc<Mutex<CachedData>>,
    #[allow(dead_code)]
    last_user_refresh: Arc<Mutex<Option<Instant>>>,
}

impl Default for TaskManagerPlugin {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskManagerPlugin {
    #[must_use]
    pub fn new() -> Self {
        // Initialize systems with Cpu and Process specs
        let mut sys = System::new_with_specifics(
            sysinfo::RefreshKind::new()
                .with_cpu(CpuRefreshKind::new().with_cpu_usage())
                .with_processes(
                    ProcessRefreshKind::new()
                        .with_user(sysinfo::UpdateKind::Always)
                        .with_cpu()
                        .with_memory(),
                ),
        );
        
        // Initial synchronous refresh to set up CPU deltas and populate cache
        sys.refresh_processes();
        sys.refresh_cpu();
        sys.refresh_memory();

        let users = Users::new_with_refreshed_list();
        let mut user_cache = HashMap::new();
        let mut processes = Vec::new();

        for (pid, process) in sys.processes() {
            let user_name = if let Some(uid) = process.user_id() {
                if let Some(user) = users.get_user_by_id(uid) {
                    let name = user.name().to_string();
                    user_cache.insert(uid.clone(), name.clone());
                    name
                } else {
                    "Unknown".to_string()
                }
            } else {
                "Unknown".to_string()
            };

            processes.push(ProcessInfo {
                pid: pid.as_u32(),
                parent_pid: process.parent().map(|p| p.as_u32()),
                exe_path: process.exe().map(|e| e.to_string_lossy().into_owned()),
                cmdline: process.cmd().to_vec(),
                name: process.name().to_string(),
                cpu_usage: process.cpu_usage(),
                memory_bytes: process.memory(),
                user: user_name,
            });
        }

        let cpu_usage_total = sys.global_cpu_info().cpu_usage();
        let perf_info = PerformanceInfo {
            cpu_usage_total,
            memory_total_bytes: sys.total_memory(),
            memory_used_bytes: sys.used_memory(),
            swap_total_bytes: sys.total_swap(),
            swap_used_bytes: sys.used_swap(),
        };

        let system_clone = Arc::new(Mutex::new(sys));
        let users_clone = Arc::new(Mutex::new(users));
        let user_cache_clone = Arc::new(Mutex::new(user_cache));
        let process_cache_clone = Arc::new(Mutex::new(CachedData {
            last_refresh: Some(Instant::now()),
            processes,
            performance: Some(perf_info),
        }));
        let last_user_refresh = Arc::new(Mutex::new(Some(Instant::now())));

        let plugin = Self {
            system: system_clone.clone(),
            users: users_clone.clone(),
            user_cache: user_cache_clone.clone(),
            process_cache: process_cache_clone.clone(),
            last_user_refresh: last_user_refresh.clone(),
        };

        // Spawn a background monitoring thread to continually refresh process lists and performance data
        let system_bg = system_clone.clone();
        let users_bg = users_clone.clone();
        let user_cache_bg = user_cache_clone.clone();
        let process_cache_bg = process_cache_clone.clone();
        let last_user_refresh_bg = last_user_refresh.clone();

        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(2)).await;

                let system_bg = system_bg.clone();
                let users_bg = users_bg.clone();
                let user_cache_bg = user_cache_bg.clone();
                let process_cache_bg = process_cache_bg.clone();
                let last_user_refresh_bg = last_user_refresh_bg.clone();

                let _ = tokio::task::spawn_blocking(move || {
                    struct RawProcessData {
                        pid: u32,
                        parent_pid: Option<u32>,
                        exe_path: Option<String>,
                        cmdline: Vec<String>,
                        name: String,
                        cpu_usage: f32,
                        memory_bytes: u64,
                        user_id: Option<sysinfo::Uid>,
                    }

                    // 1. Lock and refresh System
                    let (raw_processes, perf_info) = {
                        let mut sys = system_bg.lock().unwrap();
                        let refresh_kind = ProcessRefreshKind::new()
                            .with_user(sysinfo::UpdateKind::Always)
                            .with_cpu()
                            .with_memory();
                        sys.refresh_processes_specifics(refresh_kind);
                        sys.refresh_cpu();
                        sys.refresh_memory();

                        let raw = sys.processes()
                            .iter()
                            .map(|(pid, process)| RawProcessData {
                                pid: pid.as_u32(),
                                parent_pid: process.parent().map(|p| p.as_u32()),
                                exe_path: process.exe().map(|e| e.to_string_lossy().into_owned()),
                                cmdline: process.cmd().to_vec(),
                                name: process.name().to_string(),
                                cpu_usage: process.cpu_usage(),
                                memory_bytes: process.memory(),
                                user_id: process.user_id().cloned(),
                            })
                            .collect::<Vec<_>>();

                        let cpu_usage_total = sys.global_cpu_info().cpu_usage();
                        let perf = PerformanceInfo {
                            cpu_usage_total,
                            memory_total_bytes: sys.total_memory(),
                            memory_used_bytes: sys.used_memory(),
                            swap_total_bytes: sys.total_swap(),
                            swap_used_bytes: sys.used_swap(),
                        };

                        (raw, perf)
                    };

                    // 2. Perform user list queries and username lookups outside the system lock
                    let mut users_list = users_bg.lock().unwrap();
                    let mut uc = user_cache_bg.lock().unwrap();

                    // Pre-scan for missing user IDs
                    let mut missing_uids = std::collections::HashSet::new();
                    for proc in &raw_processes {
                        if let Some(uid) = &proc.user_id {
                            if !uc.contains_key(uid) {
                                missing_uids.insert(uid.clone());
                            }
                        }
                    }

                    if !missing_uids.is_empty() {
                        let mut last_refresh = last_user_refresh_bg.lock().unwrap();
                        let should_refresh = last_refresh
                            .map(|inst| inst.elapsed() > Duration::from_secs(30))
                            .unwrap_or(true);
                        if should_refresh {
                            users_list.refresh_list();
                            *last_refresh = Some(Instant::now());
                        }
                    }

                    let mut processes = Vec::new();
                    for proc in raw_processes {
                        let user_name = if let Some(uid) = &proc.user_id {
                            if let Some(cached_name) = uc.get(uid) {
                                cached_name.clone()
                            } else if let Some(user) = users_list.get_user_by_id(uid) {
                                let name = user.name().to_string();
                                uc.insert(uid.clone(), name.clone());
                                name
                            } else {
                                "Unknown".to_string()
                            }
                        } else {
                            "Unknown".to_string()
                        };

                        processes.push(ProcessInfo {
                            pid: proc.pid,
                            parent_pid: proc.parent_pid,
                            exe_path: proc.exe_path,
                            cmdline: proc.cmdline,
                            name: proc.name,
                            cpu_usage: proc.cpu_usage,
                            memory_bytes: proc.memory_bytes,
                            user: user_name,
                        });
                    }

                    let mut cache = process_cache_bg.lock().unwrap();
                    cache.last_refresh = Some(Instant::now());
                    cache.processes = processes;
                    cache.performance = Some(perf_info);
                }).await;
            }
        });

        plugin
    }

    async fn handle_request(&self, req: TaskManagerRequest) -> Result<TaskManagerResponse> {
        match req {
            TaskManagerRequest::GetProcesses => {
                let processes = {
                    let cache = self.process_cache.lock().unwrap();
                    cache.processes.clone()
                };
                Ok(TaskManagerResponse::ProcessList(processes))
            }
            TaskManagerRequest::KillProcess { pid } => {
                let system = self.system.clone();
                let result = tokio::task::spawn_blocking(move || {
                    let self_pid = std::process::id();
                    
                    // Critical safety checks: block killing critical PIDs or client itself
                    if pid == 0 || pid == 1 || pid == self_pid {
                        return TaskManagerResponse::Killed {
                            success: false,
                            error: Some("Access denied: Terminating system idle, init, or the agent process itself is forbidden.".to_string()),
                        };
                    }

                    // Try to enable SeDebugPrivilege on Windows to escalate privileges
                    #[cfg(target_os = "windows")]
                    let _privilege_enabled = try_enable_debug_privilege();

                    let mut sys = system.lock().unwrap();
                    let sys_pid = sysinfo::Pid::from_u32(pid);
                    sys.refresh_process(sys_pid);
                    
                    if let Some(process) = sys.process(sys_pid) {
                        let proc_name = process.name().to_lowercase();
                        let protected_names = [
                            "csrss.exe", "lsass.exe", "smss.exe", "wininit.exe", 
                            "services.exe", "winlogon.exe", "init", "systemd"
                        ];
                        if protected_names.iter().any(|&name| proc_name.contains(name)) {
                            return TaskManagerResponse::Killed {
                                success: false,
                                error: Some(format!("Access denied: Terminating critical system process '{}' is forbidden.", process.name())),
                            };
                        }
                        
                        let success = process.kill();
                        let error = if success {
                            None
                        } else {
                            Some("Process termination failed: protected, or access denied".to_string())
                        };
                        TaskManagerResponse::Killed { success, error }
                    } else {
                        TaskManagerResponse::Killed {
                            success: false,
                            error: Some("Process not found".to_string()),
                        }
                    }
                })
                .await;

                match result {
                    Ok(resp) => Ok(resp),
                    Err(join_err) => Err(anyhow::anyhow!("Blocking task thread crashed during process kill: {}", join_err)),
                }
            }
            TaskManagerRequest::GetPerformance => {
                let perf_opt = {
                    let cache = self.process_cache.lock().unwrap();
                    cache.performance.clone()
                };
                
                if let Some(perf) = perf_opt {
                    Ok(TaskManagerResponse::Performance(perf))
                } else {
                    let system = self.system.clone();
                    let perf_result = tokio::task::spawn_blocking(move || {
                        let mut sys = system.lock().unwrap();
                        sys.refresh_cpu();
                        sys.refresh_memory();

                        let cpu_usage_total = sys.global_cpu_info().cpu_usage();

                        PerformanceInfo {
                            cpu_usage_total,
                            memory_total_bytes: sys.total_memory(),
                            memory_used_bytes: sys.used_memory(),
                            swap_total_bytes: sys.total_swap(),
                            swap_used_bytes: sys.used_swap(),
                        }
                    })
                    .await;

                    match perf_result {
                        Ok(info) => Ok(TaskManagerResponse::Performance(info)),
                        Err(join_err) => Err(anyhow::anyhow!("Blocking task thread crashed during performance query: {}", join_err)),
                    }
                }
            }
            TaskManagerRequest::GetNetwork => {
                let net_result = tokio::task::spawn_blocking(move || {
                    let networks = sysinfo::Networks::new_with_refreshed_list();
                    let adapter_ips = get_adapter_ips();
                    let mut interfaces = Vec::new();
                    
                    let fallback_ips = adapter_ips.get("fallback").cloned().unwrap_or_default();

                    for (interface_name, data) in networks.iter() {
                        let mac_clean = data.mac_address().to_string().replace("-", ":").to_lowercase();
                        let ips = adapter_ips.get(&mac_clean).cloned().unwrap_or_else(|| fallback_ips.clone());

                        interfaces.push(NetworkInterfaceInfo {
                            name: interface_name.clone(),
                            mac: data.mac_address().to_string(),
                            ip_addresses: ips,
                            bytes_received: data.total_received(),
                            bytes_transmitted: data.total_transmitted(),
                        });
                    }
                    interfaces
                })
                .await;

                match net_result {
                    Ok(interfaces) => Ok(TaskManagerResponse::Network(NetworkInfo { interfaces })),
                    Err(join_err) => Err(anyhow::anyhow!("Blocking task thread crashed during network query: {}", join_err)),
                }
            }
            TaskManagerRequest::GetConnections => {
                let conns_result = tokio::task::spawn_blocking(move || {
                    let mut conns = Vec::new();
                    let af_flags =
                        netstat2::AddressFamilyFlags::IPV4 | netstat2::AddressFamilyFlags::IPV6;
                    let proto_flags = netstat2::ProtocolFlags::TCP;

                    let sockets = netstat2::get_sockets_info(af_flags, proto_flags)
                        .map_err(|e| anyhow::anyhow!("Failed to query socket info: {}", e))?;

                    for socket in sockets {
                        if let netstat2::ProtocolSocketInfo::Tcp(tcp_info) =
                            socket.protocol_socket_info
                        {
                            let mapped_state = match tcp_info.state {
                                netstat2::TcpState::Established => TcpState::Established,
                                netstat2::TcpState::SynSent => TcpState::SynSent,
                                netstat2::TcpState::SynReceived => TcpState::SynReceived,
                                netstat2::TcpState::FinWait1 => TcpState::FinWait1,
                                netstat2::TcpState::FinWait2 => TcpState::FinWait2,
                                netstat2::TcpState::TimeWait => TcpState::TimeWait,
                                netstat2::TcpState::Closed => TcpState::Closed,
                                netstat2::TcpState::CloseWait => TcpState::CloseWait,
                                netstat2::TcpState::LastAck => TcpState::LastAck,
                                netstat2::TcpState::Listen => TcpState::Listen,
                                netstat2::TcpState::Closing => TcpState::Closing,
                                _ => TcpState::Unknown,
                            };

                            conns.push(TcpConnectionInfo {
                                local_ip: tcp_info.local_addr,
                                local_port: tcp_info.local_port,
                                remote_ip: tcp_info.remote_addr,
                                remote_port: tcp_info.remote_port,
                                state: mapped_state,
                                pid: socket.associated_pids.first().copied(),
                            });
                        }
                    }
                    Ok(conns)
                })
                .await;

                match conns_result {
                    Ok(Ok(conns)) => Ok(TaskManagerResponse::Connections(conns)),
                    Ok(Err(e)) => Err(e),
                    Err(join_err) => Err(anyhow::anyhow!("Blocking task thread crashed: {}", join_err)),
                }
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
            let response = match bincode::deserialize::<TaskManagerRequest>(payload) {
                Ok(req) => match self.handle_request(req).await {
                    Ok(resp) => resp,
                    Err(e) => TaskManagerResponse::Error(e.to_string()),
                },
                Err(e) => {
                    tracing::error!("Failed to parse TaskManagerRequest: {}", e);
                    TaskManagerResponse::Error(e.to_string())
                }
            };
            let encoded = bincode::serialize(&response)?;
            Ok(Some(encoded))
        } else {
            Ok(None)
        }
    }
}

#[cfg(target_os = "windows")]
fn try_enable_debug_privilege() -> bool {
    use windows::Win32::Foundation::{HANDLE, LUID, CloseHandle};
    use windows::Win32::Security::{
        AdjustTokenPrivileges, LookupPrivilegeValueW, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES,
        TOKEN_QUERY, LUID_AND_ATTRIBUTES, SE_PRIVILEGE_ENABLED,
    };
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    unsafe {
        let mut token: HANDLE = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut luid = LUID::default();
        let name: Vec<u16> = "SeDebugPrivilege\0".encode_utf16().collect();
        if LookupPrivilegeValueW(None, windows::core::PCWSTR(name.as_ptr()), &mut luid).is_err() {
            let _ = CloseHandle(token);
            return false;
        }
        let tp = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            Privileges: [LUID_AND_ATTRIBUTES {
                Luid: luid,
                Attributes: SE_PRIVILEGE_ENABLED,
            }],
        };
        let success = AdjustTokenPrivileges(token, false, Some(&tp), 0, None, None).is_ok();
        let _ = CloseHandle(token);
        success
    }
}

fn get_adapter_ips() -> std::collections::HashMap<String, Vec<String>> {
    use std::collections::HashMap;
    let mut map = HashMap::new();

    // Smart cross-platform fallback using UDP routing table lookup
    let mut fallback_ips = Vec::new();
    if let Some(ip) = get_primary_local_ip() {
        fallback_ips.push(ip);
    }
    // Also use the hostname resolution as an additional fallback
    if let Ok(hostname) = std::env::var("COMPUTERNAME").or_else(|_| std::env::var("HOSTNAME")) {
        use std::net::ToSocketAddrs;
        if let Ok(addrs) = (hostname.as_str(), 0).to_socket_addrs() {
            for addr in addrs {
                fallback_ips.push(addr.ip().to_string());
            }
        }
    }
    fallback_ips.sort();
    fallback_ips.dedup();

    #[cfg(target_os = "windows")]
    {
        // Try WMI query first
        if let Ok(com_con) = wmi::COMLibrary::new() {
            if let Ok(wmi_con) = wmi::WMIConnection::new(com_con) {
                #[derive(serde::Deserialize, Debug)]
                #[serde(rename_all = "PascalCase")]
                #[allow(non_camel_case_types)]
                struct Win32_NetworkAdapterConfiguration {
                    #[serde(rename = "MACAddress")]
                    mac_address: Option<String>,
                    #[serde(rename = "IPAddress")]
                    ip_address: Option<Vec<String>>,
                }

                if let Ok(results) = wmi_con.raw_query::<Win32_NetworkAdapterConfiguration>(
                    "SELECT MACAddress, IPAddress FROM Win32_NetworkAdapterConfiguration WHERE IPEnabled = True"
                ) {
                    for config in results {
                        if let (Some(mac), Some(ips)) = (config.mac_address, config.ip_address) {
                            let mac_clean = mac.replace("-", ":").to_lowercase();
                            map.insert(mac_clean, ips);
                        }
                    }
                }
            }
        }
    }

    map.insert("fallback".to_string(), fallback_ips);
    map
}

fn get_primary_local_ip() -> Option<String> {
    use std::net::UdpSocket;
    let socket = UdpSocket::bind("0.0.0.0:0").ok()?;
    socket.connect("8.8.8.8:80").ok()?;
    socket.local_addr().ok().map(|addr| addr.ip().to_string())
}
