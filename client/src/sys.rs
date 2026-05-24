use shared::models::client::{ClientInfo, DiskInfo, NetworkInfo};
use std::sync::{Mutex, OnceLock};
use sysinfo::System;

static OS_VERSION: OnceLock<String> = OnceLock::new();
static HOTFIXES: OnceLock<Vec<String>> = OnceLock::new();
static GPU_NAME: OnceLock<Option<String>> = OnceLock::new();
static ANTIVIRUS: OnceLock<Option<Vec<String>>> = OnceLock::new();
static SYSTEM: OnceLock<Mutex<System>> = OnceLock::new();

fn get_os_version() -> String {
    let mut os_ver = System::long_os_version().unwrap_or_else(|| "Unknown".to_string());
    let hk_local_machine = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE);
    if let Ok(cur_ver) =
        hk_local_machine.open_subkey("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion")
    {
        let display_version: String = cur_ver.get_value("DisplayVersion").unwrap_or_default();
        let build_num: String = cur_ver.get_value("CurrentBuildNumber").unwrap_or_default();
        if !display_version.is_empty() && !build_num.is_empty() {
            os_ver = format!("{os_ver} {display_version} (Build {build_num})");
        }
    }
    os_ver
}

fn get_hotfixes() -> Vec<String> {
    use serde::Deserialize;
    use wmi::{COMLibrary, WMIConnection};

    #[derive(Deserialize, Debug)]
    #[serde(rename_all = "PascalCase")]
    #[allow(non_camel_case_types)]
    struct Win32_QuickFixEngineering {
        hot_fix_id: String,
    }

    let mut hotfixes = Vec::new();
    if let Ok(com_con) = COMLibrary::new()
        && let Ok(wmi_con) = WMIConnection::new(com_con)
        && let Ok(results) = wmi_con.query::<Win32_QuickFixEngineering>()
    {
        for hf in results {
            hotfixes.push(hf.hot_fix_id);
        }
    }
    hotfixes
}

fn get_gpu() -> Option<String> {
    use serde::Deserialize;
    use wmi::{COMLibrary, WMIConnection};

    #[derive(Deserialize, Debug)]
    #[serde(rename_all = "PascalCase")]
    #[allow(non_camel_case_types)]
    struct Win32_VideoController {
        name: String,
    }

    if let Ok(com_con) = COMLibrary::new()
        && let Ok(wmi_con) = WMIConnection::new(com_con)
        && let Ok(results) = wmi_con.query::<Win32_VideoController>()
        && let Some(gpu) = results.into_iter().next()
    {
        return Some(gpu.name);
    }
    None
}

fn get_antivirus() -> Option<Vec<String>> {
    use serde::Deserialize;
    use wmi::{COMLibrary, WMIConnection};

    #[derive(Deserialize, Debug)]
    #[serde(rename_all = "PascalCase")]
    #[allow(non_camel_case_types)]
    struct AntiVirusProduct {
        display_name: String,
    }

    let mut avs = Vec::new();
    if let Ok(com_con) = COMLibrary::new()
        && let Ok(wmi_con) = WMIConnection::with_namespace_path("ROOT\\SecurityCenter2", com_con)
        && let Ok(results) = wmi_con.query::<AntiVirusProduct>()
    {
        for av in results {
            avs.push(av.display_name);
        }
    }

    if avs.is_empty() { None } else { Some(avs) }
}

fn get_locale() -> String {
    unsafe {
        let mut buf: [u16; 85] = [0; 85];
        let len = windows::Win32::Globalization::GetUserDefaultLocaleName(&mut buf);
        if len > 0 {
            String::from_utf16_lossy(&buf[..(len as usize - 1)])
        } else {
            "Unknown".to_string()
        }
    }
}

fn get_hwid() -> String {
    let hk_local_machine = winreg::RegKey::predef(winreg::enums::HKEY_LOCAL_MACHINE);
    if let Ok(crypt) = hk_local_machine.open_subkey("SOFTWARE\\Microsoft\\Cryptography")
        && let Ok(guid) = crypt.get_value::<String, _>("MachineGuid")
    {
        return guid;
    }
    "Unknown-HWID".to_string()
}

/// Pre-warms the system info static `OnceLock` caches and initial System info
pub fn prewarm_cache() {
    OS_VERSION.get_or_init(get_os_version);
    HOTFIXES.get_or_init(get_hotfixes);
    GPU_NAME.get_or_init(get_gpu);
    ANTIVIRUS.get_or_init(get_antivirus);

    let sys_lock = SYSTEM.get_or_init(|| Mutex::new(System::new()));
    if let Ok(mut sys) = sys_lock.lock() {
        sys.refresh_memory();
        sys.refresh_cpu_usage();
    }
}

/// Gathers the optimal unique system footprint
pub fn gather_info() -> ClientInfo {
    let sys_lock = SYSTEM.get_or_init(|| Mutex::new(System::new()));
    let mut sys = sys_lock.lock().unwrap();
    sys.refresh_memory();
    sys.refresh_cpu_usage();

    let hostname = System::host_name().unwrap_or_else(|| "Unknown".to_string());

    let os_version = OS_VERSION.get_or_init(get_os_version).clone();
    let hotfixes = HOTFIXES.get_or_init(get_hotfixes).clone();
    let gpu_name = GPU_NAME.get_or_init(get_gpu).clone();
    let antivirus = ANTIVIRUS.get_or_init(get_antivirus).clone();

    let username = std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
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

    let is_admin = is_elevated::is_elevated();
    let active_window = get_active_window_title();
    let domain = std::env::var("USERDOMAIN").unwrap_or_else(|_| "Unknown".to_string());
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

    let recent_windows = {
        let mut recent = RECENT_WINDOWS.lock().unwrap();
        if recent.is_empty() {
            None
        } else {
            let drained = recent.clone();
            recent.clear();
            Some(drained)
        }
    };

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
        version: Some(
            option_env!("PE_FILE_VERSION")
                .unwrap_or(env!("CARGO_PKG_VERSION"))
                .to_string(),
        ),
        group: Some(option_env!("C2_GROUP").unwrap_or("Default").to_string()),
        country_code: None,
        last_seen: None,
        recent_windows,
    }
}

pub fn gather_heartbeat(hwid: String) -> shared::models::client::HeartbeatData {
    static SYS: std::sync::OnceLock<std::sync::Mutex<sysinfo::System>> = std::sync::OnceLock::new();
    let mut sys = SYS.get_or_init(|| {
        let mut s = sysinfo::System::new();
        s.refresh_cpu_usage(); // prime the cpu usage
        std::sync::Mutex::new(s)
    }).lock().unwrap();

    sys.refresh_memory();
    sys.refresh_cpu_usage();
    
    let cpu_usage = sys.global_cpu_info().cpu_usage();
    let ram_usage = sys.used_memory();
    
    let active_window = get_active_window_title();
    
    let recent_windows = {
        let mut recent = RECENT_WINDOWS.lock().unwrap();
        if recent.is_empty() {
            None
        } else {
            let drained = recent.clone();
            recent.clear();
            Some(drained)
        }
    };

    shared::models::client::HeartbeatData {
        hwid,
        cpu_usage,
        ram_usage,
        active_window,
        recent_windows,
    }
}

static RECENT_WINDOWS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static LAST_WINDOW_TITLE: Mutex<Option<String>> = Mutex::new(None);

/// Starts a background thread that polls the active window title every 1 second
pub fn start_window_watcher() {
    std::thread::spawn(|| {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(1));
            if let Some(title) = get_active_window_title() {
                let mut last = LAST_WINDOW_TITLE.lock().unwrap();
                if last.as_ref() != Some(&title) {
                    *last = Some(title.clone());

                    let mut recent = RECENT_WINDOWS.lock().unwrap();
                    if !recent.contains(&title) {
                        recent.push(title);
                        if recent.len() > 100 {
                            recent.remove(0); // Cap memory usage
                        }
                    }
                }
            }
        }
    });
}

fn get_active_window_title() -> Option<String> {
    unsafe {
        let hwnd = windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow();
        if hwnd.0 == 0 {
            return None;
        }

        let mut title: [u16; 512] = [0; 512];
        let mut result = 0usize;

        let success = windows::Win32::UI::WindowsAndMessaging::SendMessageTimeoutW(
            hwnd,
            windows::Win32::UI::WindowsAndMessaging::WM_GETTEXT,
            windows::Win32::Foundation::WPARAM(title.len()),
            windows::Win32::Foundation::LPARAM(title.as_mut_ptr() as isize),
            windows::Win32::UI::WindowsAndMessaging::SMTO_ABORTIFHUNG,
            50,
            Some(&mut result),
        );

        if success.0 != 0 && result > 0 {
            let len = result.min(title.len() - 1);
            Some(String::from_utf16_lossy(&title[..len]))
        } else {
            None
        }
    }
}
