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
use std::sync::atomic::{AtomicBool, Ordering};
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
    /// Flag to signal the background loop to stay alive. Reset after 60s of inactivity.
    monitoring_active: Arc<AtomicBool>,
    /// Whether the background loop task has been spawned.
    loop_spawned: Arc<AtomicBool>,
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
            monitoring_active: Arc::new(AtomicBool::new(false)),
            loop_spawned: Arc::new(AtomicBool::new(false)),
        };

        // Background loop is now lazily started via ensure_monitoring_active()

        plugin
    }

    /// Lazily starts the background monitoring loop if not already running.
    /// The loop auto-stops after 60 seconds of inactivity (no new requests).
    fn ensure_monitoring_active(&self) {
        self.monitoring_active.store(true, Ordering::SeqCst);
        
        // Only spawn the loop once; it will exit and reset loop_spawned when inactive
        if self.loop_spawned.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
            let system_bg = self.system.clone();
            let users_bg = self.users.clone();
            let user_cache_bg = self.user_cache.clone();
            let process_cache_bg = self.process_cache.clone();
            let last_user_refresh_bg = self.last_user_refresh.clone();
            let active_flag = self.monitoring_active.clone();
            let loop_spawned_flag = self.loop_spawned.clone();

            tokio::spawn(async move {
                let mut idle_ticks = 0u32;
                loop {
                    tokio::time::sleep(Duration::from_secs(2)).await;
                    
                    // Check if anyone is still requesting data
                    if active_flag.compare_exchange(true, false, Ordering::SeqCst, Ordering::SeqCst).is_ok() {
                        idle_ticks = 0; // Reset idle counter — we got a request
                    } else {
                        idle_ticks += 1;
                        if idle_ticks >= 30 { // 30 * 2s = 60s of no requests
                            tracing::debug!("TaskManagerPlugin: no requests for 60s, stopping background refresh");
                            loop_spawned_flag.store(false, Ordering::SeqCst);
                            break;
                        }
                    }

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

                        let (raw_processes, perf_info) = {
                            let mut sys = system_bg.lock().unwrap_or_else(|e| e.into_inner());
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

                        let mut users_list = users_bg.lock().unwrap_or_else(|e| e.into_inner());
                        let mut uc = user_cache_bg.lock().unwrap_or_else(|e| e.into_inner());

                        let mut missing_uids = std::collections::HashSet::new();
                        for proc in &raw_processes {
                            if let Some(uid) = &proc.user_id
                                && !uc.contains_key(uid) {
                                    missing_uids.insert(uid.clone());
                                }
                        }

                        if !missing_uids.is_empty() {
                            let mut last_refresh = last_user_refresh_bg.lock().unwrap_or_else(|e| e.into_inner());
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

                        let mut cache = process_cache_bg.lock().unwrap_or_else(|e| e.into_inner());
                        cache.last_refresh = Some(Instant::now());
                        cache.processes = processes;
                        cache.performance = Some(perf_info);
                    }).await;
                }
            });
        }
    }

    async fn handle_request(&self, req: TaskManagerRequest) -> Result<TaskManagerResponse> {
        // Signal the background loop to keep running (or lazy-start it)
        self.ensure_monitoring_active();
        tracing::info!("TaskManagerPlugin: handle_request received request: {:?}", req);
        match req {
            TaskManagerRequest::GetProcesses => {
                let processes = {
                    let cache = self.process_cache.lock().unwrap_or_else(|e| e.into_inner());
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

                    let mut sys = system.lock().unwrap_or_else(|e| e.into_inner());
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
                    let cache = self.process_cache.lock().unwrap_or_else(|e| e.into_inner());
                    cache.performance.clone()
                };
                
                if let Some(perf) = perf_opt {
                    Ok(TaskManagerResponse::Performance(perf))
                } else {
                    let system = self.system.clone();
                    let perf_result = tokio::task::spawn_blocking(move || {
                        let mut sys = system.lock().unwrap_or_else(|e| e.into_inner());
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
                        let ips = adapter_ips
                            .get(&mac_clean)
                            .or_else(|| adapter_ips.get(interface_name))
                            .cloned()
                            .unwrap_or_else(|| fallback_ips.clone());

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

#[repr(C)]
struct IP_ADAPTER_ADDRESSES {
    alignment: u64,
    next: *mut IP_ADAPTER_ADDRESSES,
    adapter_name: *mut i8,
    first_unicast_address: *mut IP_ADAPTER_UNICAST_ADDRESS,
    first_anycast_address: *mut std::ffi::c_void,
    first_multicast_address: *mut std::ffi::c_void,
    first_dns_server_address: *mut std::ffi::c_void,
    dns_suffix: *mut u16,
    description: *mut u16,
    friendly_name: *mut u16,
    physical_address: [u8; 8],
    physical_address_length: u32,
}

#[repr(C)]
struct IP_ADAPTER_UNICAST_ADDRESS {
    alignment: u64,
    next: *mut IP_ADAPTER_UNICAST_ADDRESS,
    address: SOCKET_ADDRESS,
}

#[repr(C)]
struct SOCKET_ADDRESS {
    lp_sockaddr: *mut sockaddr,
    i_sockaddr_length: i32,
}

#[repr(C)]
struct sockaddr {
    sa_family: u16,
    sa_data: [i8; 14],
}

#[repr(C)]
struct sockaddr_in {
    sin_family: u16,
    sin_port: u16,
    sin_addr: in_addr,
    sin_zero: [i8; 8],
}

#[repr(C)]
struct in_addr {
    s_addr: u32,
}

#[repr(C)]
struct sockaddr_in6 {
    sin6_family: u16,
    sin6_port: u16,
    sin6_flowinfo: u32,
    sin6_addr: in6_addr,
    sin6_scope_id: u32,
}

#[repr(C)]
struct in6_addr {
    s6_addr: [u8; 16],
}

unsafe fn sockaddr_to_ip(lp_sockaddr: *mut sockaddr) -> Option<String> {
    if lp_sockaddr.is_null() {
        return None;
    }
    let family = unsafe { (*lp_sockaddr).sa_family };
    if family == 2 { // AF_INET (IPv4)
        let addr_in = lp_sockaddr as *const sockaddr_in;
        let bytes = unsafe { (*addr_in).sin_addr.s_addr.to_ne_bytes() };
        Some(format!("{}.{}.{}.{}", bytes[0], bytes[1], bytes[2], bytes[3]))
    } else if family == 23 { // AF_INET6 (IPv6)
        let addr_in6 = lp_sockaddr as *const sockaddr_in6;
        let bytes = unsafe { (*addr_in6).sin6_addr.s6_addr };
        let mut parts = Vec::new();
        for chunk in bytes.chunks(2) {
            parts.push(format!("{:x}", ((chunk[0] as u16) << 8) | chunk[1] as u16));
        }
        Some(parts.join(":"))
    } else {
        None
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
        #[link(name = "iphlpapi")]
        unsafe extern "system" {
            fn GetAdaptersAddresses(
                family: u32,
                flags: u32,
                reserved: *mut std::ffi::c_void,
                addresses: *mut std::ffi::c_void,
                size: *mut u32,
            ) -> u32;
        }

        let mut size = 15000u32;
        let mut buf = vec![0u8; size as usize];
        let mut ret = unsafe {
            GetAdaptersAddresses(
                0, // AF_UNSPEC (IPv4 and IPv6)
                0, // GAA_FLAG_DEFAULT
                std::ptr::null_mut(),
                buf.as_mut_ptr() as *mut std::ffi::c_void,
                &mut size,
            )
        };

        if ret == 111 { // ERROR_BUFFER_OVERFLOW
            buf.resize(size as usize, 0);
            ret = unsafe {
                GetAdaptersAddresses(
                    0,
                    0,
                    std::ptr::null_mut(),
                    buf.as_mut_ptr() as *mut std::ffi::c_void,
                    &mut size,
                )
            };
        }

        if ret == 0 { // NO_ERROR
            let mut curr = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES;
            while !curr.is_null() {
                unsafe {
                    let phys_len = (*curr).physical_address_length as usize;
                    if phys_len > 0 {
                        let phys_addr = (*curr).physical_address;
                        let mac_bytes = &phys_addr[..phys_len.min(8)];
                        let mac_str = mac_bytes
                            .iter()
                            .map(|b| format!("{:02x}", b))
                            .collect::<Vec<String>>()
                            .join(":");
                        
                        let mut ips = Vec::new();
                        let mut unicast = (*curr).first_unicast_address;
                        while !unicast.is_null() {
                            let sockaddr_ptr = (*unicast).address.lp_sockaddr;
                            if let Some(ip) = sockaddr_to_ip(sockaddr_ptr) {
                                ips.push(ip);
                            }
                            unicast = (*unicast).next;
                        }

                        if !ips.is_empty() {
                            map.insert(mac_str.to_lowercase(), ips);
                        }
                    }
                    curr = (*curr).next;
                }
            }
        }
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        use std::ffi::CStr;
        let mut interface_ips: HashMap<String, Vec<String>> = HashMap::new();
        let mut interface_macs: HashMap<String, String> = HashMap::new();

        let mut ifaddr: *mut libc::ifaddrs = std::ptr::null_mut();
        if unsafe { libc::getifaddrs(&mut ifaddr) } == 0 {
            let mut curr = ifaddr;
            while !curr.is_null() {
                unsafe {
                    if !(*curr).ifa_name.is_null() && !(*curr).ifa_addr.is_null() {
                        if let Ok(name_str) = CStr::from_ptr((*curr).ifa_name).to_str() {
                            let name = name_str.to_string();
                            let family = (*(*curr).ifa_addr).sa_family as i32;
                            
                            if family == libc::AF_INET {
                                let addr_in = (*curr).ifa_addr as *const libc::sockaddr_in;
                                let bytes = (*addr_in).sin_addr.s_addr.to_ne_bytes();
                                let ip = format!("{}.{}.{}.{}", bytes[0], bytes[1], bytes[2], bytes[3]);
                                interface_ips.entry(name).or_default().push(ip);
                            } else if family == libc::AF_INET6 {
                                let addr_in6 = (*curr).ifa_addr as *const libc::sockaddr_in6;
                                let bytes = (*addr_in6).sin6_addr.s6_addr;
                                let mut parts = Vec::new();
                                for chunk in bytes.chunks(2) {
                                    parts.push(format!("{:x}", ((chunk[0] as u16) << 8) | chunk[1] as u16));
                                }
                                let ip = parts.join(":");
                                interface_ips.entry(name).or_default().push(ip);
                            } else {
                                #[cfg(target_os = "linux")]
                                if family == libc::AF_PACKET {
                                    let sockaddr_ll = (*curr).ifa_addr as *const libc::sockaddr_ll;
                                    let halen = (*sockaddr_ll).sll_halen as usize;
                                    if halen == 6 {
                                        let addr = (*sockaddr_ll).sll_addr;
                                        let mac = format!(
                                            "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
                                            addr[0], addr[1], addr[2], addr[3], addr[4], addr[5]
                                        );
                                        interface_macs.insert(name, mac.to_lowercase());
                                    }
                                }
                                
                                #[cfg(target_os = "macos")]
                                if family == libc::AF_LINK {
                                    let sdl = (*curr).ifa_addr as *const libc::sockaddr_dl;
                                    let sdl_alen = (*sdl).sdl_alen as usize;
                                    let sdl_nlen = (*sdl).sdl_nlen as usize;
                                    if sdl_alen == 6 {
                                        let data_ptr = (*sdl).sdl_data.as_ptr() as *const u8;
                                        let mac_bytes = std::slice::from_raw_parts(data_ptr.add(sdl_nlen), sdl_alen);
                                        let mac = format!(
                                            "{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
                                            mac_bytes[0], mac_bytes[1], mac_bytes[2], mac_bytes[3], mac_bytes[4], mac_bytes[5]
                                        );
                                        interface_macs.insert(name, mac.to_lowercase());
                                    }
                                }
                            }
                        }
                    }
                    curr = (*curr).ifa_next;
                }
            }
            unsafe { libc::freeifaddrs(ifaddr) };
        }

        for (name, ips) in interface_ips {
            if let Some(mac) = interface_macs.get(&name) {
                map.insert(mac.clone(), ips.clone());
            }
            map.insert(name, ips);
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
