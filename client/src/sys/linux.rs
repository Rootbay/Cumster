use shared::models::client::{ClientInfo, DiskInfo, NetworkInfo};
use std::sync::{Mutex, OnceLock};
use sysinfo::System;

static OS_VERSION: OnceLock<String> = OnceLock::new();
static SYSTEM: OnceLock<Mutex<System>> = OnceLock::new();

fn get_os_version() -> String {
    System::long_os_version().unwrap_or_else(|| "Linux (Unknown Version)".to_string())
}

fn get_locale() -> String {
    std::env::var("LANG")
        .unwrap_or_else(|_| "en_US.UTF-8".to_string())
}

pub fn get_fallback_country() -> String {
    let locale = get_locale();
    if let Some(pos) = locale.find('_') {
        let country = &locale[pos + 1..];
        let end = country.find('.').unwrap_or(country.len());
        let country = country[..end].to_uppercase();
        if country.len() == 2 {
            return country;
        }
    }
    "US".to_string()
}

pub fn prewarm_cache() {
    OS_VERSION.get_or_init(get_os_version);
    let sys_lock = SYSTEM.get_or_init(|| Mutex::new(System::new()));
    if let Ok(mut sys) = sys_lock.lock() {
        sys.refresh_memory();
        sys.refresh_cpu_usage();
    }
}

pub fn gather_info() -> ClientInfo {
    let sys_lock = SYSTEM.get_or_init(|| Mutex::new(System::new()));
    let mut sys = sys_lock.lock().unwrap_or_else(|e| e.into_inner());
    sys.refresh_memory();
    sys.refresh_cpu_usage();

    let hostname = System::host_name().unwrap_or_else(|| "Linux-Host".to_string());
    let os_version = OS_VERSION.get_or_init(get_os_version).clone();
    let hotfixes = Vec::new(); // Not applicable on Linux
    let gpu_name = None;
    let antivirus = None; // Standard AV services list not applicable on Linux

    let username = std::env::var("USER")
        .or_else(|_| std::env::var("USERNAME"))
        .unwrap_or_else(|_| "Unknown".to_string());

    let total_memory = sys.total_memory();
    let ram_usage = sys.used_memory();
    let cpu_usage = sys.global_cpu_info().cpu_usage();
    let cpus = sys.cpus();
    let cpu_brand = cpus.first().map_or("UnknownCPU", sysinfo::Cpu::brand);
    let cpu_cores = cpus.len();
    let uptime = sysinfo::System::uptime();
    let last_boot = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
        .saturating_sub(uptime);

    let is_admin = is_elevated();
    let active_window = None;
    let domain = "Workgroup".to_string();
    let arch = std::env::consts::ARCH.to_string();
    let locale = get_locale();

    let disks: Vec<DiskInfo> = sysinfo::Disks::new_with_refreshed_list()
        .iter()
        .map(|d| DiskInfo {
            name: d.name().to_string_lossy().into_owned(),
            file_system: d.file_system().to_string_lossy().into_owned(),
            total_space: d.total_space(),
            available_space: d.available_space(),
            is_removable: d.is_removable(),
        })
        .collect();

    let networks: Vec<NetworkInfo> = sysinfo::Networks::new_with_refreshed_list()
        .iter()
        .map(|(name, data)| NetworkInfo {
            name: name.clone(),
            mac_address: data.mac_address().to_string(),
        })
        .collect();

    let hwid_raw = format!(
        "{}-{}-{}-{}",
        hostname,
        os_version,
        total_memory,
        cpu_brand
    );
    let hash = blake3::hash(hwid_raw.as_bytes());
    let hwid = hash.to_hex().to_string()[..16].to_uppercase();

    ClientInfo {
        hwid,
        hostname,
        domain,
        os_version,
        username,
        cpu_name: cpu_brand.to_string(),
        cpu_cores,
        cpu_usage,
        total_memory,
        ram_usage,
        gpu_name,
        disks,
        networks,
        uptime,
        is_admin,
        active_window,
        ip_address: None,
        geo_location: None,
        isp: None,
        timezone: None,
        arch,
        last_boot,
        hotfixes,
        locale,
        antivirus,
        ping: None,
        version: Some(env!("CARGO_PKG_VERSION").to_string()),
        group: Some("Default".to_string()),
        country_code: Some(get_fallback_country()),
        last_seen: None,
        recent_windows: None,
        installed_programs: None,
        default_browser: None,
        sleep_interval: None,
    }
}

pub fn gather_heartbeat(hwid: String) -> shared::models::client::HeartbeatData {
    static SYS: std::sync::OnceLock<std::sync::Mutex<sysinfo::System>> = std::sync::OnceLock::new();
    let mut sys = SYS.get_or_init(|| {
        let mut s = sysinfo::System::new();
        s.refresh_cpu_usage();
        std::sync::Mutex::new(s)
    }).lock().unwrap_or_else(|e| e.into_inner());

    sys.refresh_memory();
    sys.refresh_cpu_usage();
    
    let cpu_usage = sys.global_cpu_info().cpu_usage();
    let ram_usage = sys.used_memory();

    shared::models::client::HeartbeatData {
        hwid,
        cpu_usage,
        ram_usage,
        active_window: None,
        recent_windows: None,
    }
}

pub static SLEEP_PAUSE: Mutex<()> = Mutex::new(());

pub fn start_window_watcher() {
    // Stub for Linux window watching
}

fn is_elevated() -> bool {
    // In Unix, UID 0 signifies elevated root privileges
    unsafe { libc::geteuid() == 0 }
}
