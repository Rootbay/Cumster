use anyhow::Result;
use std::sync::atomic::Ordering;
use shared::protocol::response::{ClientResponse, ResponseStatus};
use shared::models::remotedesktop::RemoteDesktopResponse;
use tokio::sync::mpsc;

#[cfg(windows)]
use windows::Win32::Foundation::{HWND, LPARAM, BOOL, TRUE, HANDLE, CloseHandle};
#[cfg(windows)]
use windows::Win32::UI::Shell::ITaskbarList;

#[cfg(windows)]
pub struct JobGuard {
    pub handle: Option<HANDLE>,
    pub terminate_on_drop: bool,
}

#[cfg(windows)]
impl Drop for JobGuard {
    fn drop(&mut self) {
        if let Some(h) = self.handle {
            unsafe {
                if self.terminate_on_drop {
                    tracing::info!("JobGuard: Automatically terminating process tree in job");
                    let _ = windows::Win32::System::JobObjects::TerminateJobObject(h, 0);
                }
                let _ = CloseHandle(h);
            }
        }
    }
}

#[cfg(windows)]
pub struct IsolationContext<'a> {
    pub target_pid: Option<u32>,
    pub target_exe: Option<String>,
    pub sys: &'a sysinfo::System,
    pub taskbar: Option<ITaskbarList>,
    pub found_main_hwnd: Option<HWND>,
    pub target_width: u32,
    pub target_height: u32,
}

#[cfg(windows)]
pub fn is_descendant_of(child_pid: u32, target_pid: u32, sys: &sysinfo::System) -> bool {
    if child_pid == target_pid {
        return true;
    }
    let mut current_pid = child_pid;
    while let Some(proc) = sys.process(sysinfo::Pid::from_u32(current_pid)) {
        if let Some(parent_pid) = proc.parent() {
            let p_pid = parent_pid.as_u32();
            if p_pid == target_pid {
                return true;
            }
            if p_pid == current_pid || p_pid == 0 {
                break;
            }
            current_pid = p_pid;
        } else {
            break;
        }
    }
    false
}

#[cfg(windows)]
pub fn matches_exe_name(pid: u32, target_exe: &str, sys: &sysinfo::System) -> bool {
    if let Some(proc) = sys.process(sysinfo::Pid::from_u32(pid)) {
        let proc_name = proc.name().to_lowercase();
        let matches_name = proc_name.contains(target_exe) || target_exe.contains(&proc_name);
        if !matches_name {
            return false;
        }

        // If it's a common browser/app we isolate, require our unique profile suffix in its command line
        let name_lower = proc_name.to_lowercase();
        if name_lower.contains("chrome") || name_lower.contains("msedge") || name_lower.contains("brave") || name_lower.contains("discord") || name_lower.contains("firefox") {
            let cmd = proc.cmd();
            let has_custom_profile = cmd.iter().any(|arg| arg.contains("cumster_avnc"));
            if !has_custom_profile {
                return false;
            }
        }
        true
    } else {
        false
    }
}

#[cfg(windows)]
pub unsafe extern "system" fn isolate_windows_callback(
    hwnd: HWND,
    lparam: LPARAM,
) -> BOOL {
    unsafe {
        let ctx = &mut *(lparam.0 as *mut IsolationContext);
        use windows::Win32::UI::WindowsAndMessaging::{
            GetWindowThreadProcessId, IsWindowVisible, GetWindowLongPtrW, SetWindowLongPtrW,
            GWL_EXSTYLE, WS_EX_TOOLWINDOW, WS_EX_APPWINDOW, SetWindowPos, SWP_NOSIZE, SWP_NOZORDER,
            SWP_NOACTIVATE, SWP_FRAMECHANGED, GetWindowTextW, WS_EX_NOACTIVATE,
        };

        if !IsWindowVisible(hwnd).as_bool() {
            return TRUE;
        }

        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));

        if pid != 0 {
            let mut matched = false;
            if let Some(t_pid) = ctx.target_pid {
                if is_descendant_of(pid, t_pid, ctx.sys) {
                    matched = true;
                }
            }
            if !matched {
                if let Some(ref target_exe) = ctx.target_exe {
                    if matches_exe_name(pid, target_exe, ctx.sys) {
                        matched = true;
                    }
                }
            }

            if matched {
                // Enforce toolwindow and strip appwindow styles to dynamically hide from taskbar & alt-tab
                // Also prevent window activation via WS_EX_NOACTIVATE
                let curr_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
                let target_style = (curr_style & !(WS_EX_APPWINDOW.0 as isize)) | (WS_EX_TOOLWINDOW.0 as isize) | (WS_EX_NOACTIVATE.0 as isize);
                if curr_style != target_style {
                    let _ = SetWindowLongPtrW(hwnd, GWL_EXSTYLE, target_style);
                }

                // Force position offscreen and set size natively to target width/height if specified
                let (w, h) = (ctx.target_width, ctx.target_height);
                let flags = if w > 0 && h > 0 {
                    SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED
                } else {
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED
                };

                let _ = SetWindowPos(
                    hwnd,
                    HWND::default(),
                    30000,
                    30000,
                    w as i32,
                    h as i32,
                    flags,
                );

                // Call DeleteTab to remove it from the taskbar dynamically
                if let Some(ref tb) = ctx.taskbar {
                    let _ = tb.DeleteTab(hwnd);
                }

                // Identify the main application window (which must have a non-empty title)
                if ctx.found_main_hwnd.is_none() {
                    let mut title_buf = [0u16; 512];
                    let len = GetWindowTextW(hwnd, &mut title_buf);
                    if len > 0 {
                        ctx.found_main_hwnd = Some(hwnd);
                    }
                }
            }
        }
        TRUE
    }
}

pub fn expand_env_vars(path: &str) -> String {
    let mut result = String::new();
    let mut chars = path.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '%' {
            let mut var_name = String::new();
            let mut found_closing = false;
            while let Some(&next_c) = chars.peek() {
                if next_c == '%' {
                    chars.next();
                    found_closing = true;
                    break;
                } else if next_c == '\\' || next_c == '/' {
                    break;
                } else {
                    var_name.push(chars.next().unwrap());
                }
            }
            if found_closing && !var_name.is_empty() {
                if let Ok(val) = std::env::var(&var_name) {
                    result.push_str(&val);
                } else {
                    result.push('%');
                    result.push_str(&var_name);
                    result.push('%');
                }
            } else {
                result.push('%');
                result.push_str(&var_name);
            }
        } else {
            result.push(c);
        }
    }
    result
}

pub fn parse_command_line(cmdline: &str) -> (String, Vec<String>) {
    let cmdline = cmdline.trim();
    if cmdline.is_empty() {
        return (String::new(), Vec::new());
    }

    let mut program = String::new();
    let mut args = Vec::new();
    let mut chars = cmdline.chars().peekable();
    
    // First, extract the program path.
    if cmdline.starts_with('"') {
        chars.next(); // skip opening quote
        while let Some(&c) = chars.peek() {
            if c == '"' {
                chars.next();
                break;
            }
            program.push(chars.next().unwrap());
        }
    } else {
        let cmdline_lower = cmdline.to_lowercase();
        if let Some(exe_idx) = cmdline_lower.find(".exe") {
            let end_idx = exe_idx + 4;
            if end_idx == cmdline.len() || cmdline.chars().nth(end_idx) == Some(' ') {
                program = cmdline[..end_idx].to_string();
                for _ in 0..end_idx {
                    chars.next();
                }
            } else {
                while let Some(&c) = chars.peek() {
                    if c == ' ' {
                        break;
                    }
                    program.push(chars.next().unwrap());
                }
            }
        } else {
            while let Some(&c) = chars.peek() {
                if c == ' ' {
                    break;
                }
                program.push(chars.next().unwrap());
            }
        }
    }

    // Now parse the arguments.
    let mut current_arg = String::new();
    let mut in_quotes = false;
    let mut escaping = false;

    while let Some(c) = chars.next() {
        if escaping {
            current_arg.push(c);
            escaping = false;
        } else if c == '\\' {
            if chars.peek() == Some(&'"') {
                escaping = true;
            } else {
                current_arg.push(c);
            }
        } else if c == '"' {
            in_quotes = !in_quotes;
        } else if c == ' ' && !in_quotes {
            if !current_arg.is_empty() {
                args.push(current_arg.clone());
                current_arg.clear();
            }
        } else {
            current_arg.push(c);
        }
    }

    if !current_arg.is_empty() {
        args.push(current_arg);
    }

    (program, args)
}

pub fn find_latest_discord_exe() -> Option<String> {
    let local_appdata = std::env::var("LOCALAPPDATA").ok()?;
    let discord_dir = std::path::Path::new(&local_appdata).join("Discord");
    if !discord_dir.exists() {
        return None;
    }

    let mut latest_ver: Option<Vec<u32>> = None;
    let mut latest_path = None;

    if let Ok(entries) = std::fs::read_dir(discord_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    if name.starts_with("app-") {
                        let ver_str = &name[4..];
                        let ver_parts: Vec<u32> = ver_str
                            .split('.')
                            .map(|s| s.parse::<u32>().unwrap_or(0))
                            .collect();
                        if latest_ver.is_none() || ver_parts > *latest_ver.as_ref().unwrap() {
                            let exe_path = path.join("Discord.exe");
                            if exe_path.exists() {
                                latest_ver = Some(ver_parts);
                                latest_path = Some(exe_path.to_string_lossy().to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    latest_path
}

#[cfg(windows)]
pub fn find_browser_in_registry(exe_name: &str) -> Option<String> {
    use winreg::{RegKey, enums::{HKEY_LOCAL_MACHINE, HKEY_CURRENT_USER, KEY_READ}};
    
    let path = format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\{}", exe_name);
    
    // 1. Try HKEY_CURRENT_USER first (user-local installation)
    if let Ok(hkcu) = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(&path, KEY_READ) {
        if let Ok(val) = hkcu.get_value::<String, _>("") {
            let cleaned = val.trim_matches('"').to_string();
            if std::path::Path::new(&cleaned).exists() {
                return Some(cleaned);
            }
        }
    }
    
    // 2. Try HKEY_LOCAL_MACHINE next (system-wide installation)
    if let Ok(hklm) = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey_with_flags(&path, KEY_READ) {
        if let Ok(val) = hklm.get_value::<String, _>("") {
            let cleaned = val.trim_matches('"').to_string();
            if std::path::Path::new(&cleaned).exists() {
                return Some(cleaned);
            }
        }
    }
    
    None
}

#[cfg(windows)]
pub fn resolve_browser_path(program: &str) -> String {
    let prog_lower = program.to_lowercase();
    
    // If the path already exists directly, return it
    if std::path::Path::new(program).exists() {
        return program.to_string();
    }
    
    let prog_clean = program.trim_matches('"');
    if std::path::Path::new(prog_clean).exists() {
        return prog_clean.to_string();
    }
    
    let (exe_name, common_paths) = if prog_lower.contains("chrome") {
        let local_appdata = std::env::var("LOCALAPPDATA").unwrap_or_default();
        let program_files = std::env::var("ProgramFiles").unwrap_or_else(|_| "C:\\Program Files".to_string());
        let program_files_x86 = std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| "C:\\Program Files (x86)".to_string());
        (
            "chrome.exe",
            vec![
                format!(r"{}\Google\Chrome\Application\chrome.exe", program_files),
                format!(r"{}\Google\Chrome\Application\chrome.exe", program_files_x86),
                format!(r"{}\Google\Chrome\Application\chrome.exe", local_appdata),
            ]
        )
    } else if prog_lower.contains("msedge") || prog_lower.contains("edge") {
        let program_files = std::env::var("ProgramFiles").unwrap_or_else(|_| "C:\\Program Files".to_string());
        let program_files_x86 = std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| "C:\\Program Files (x86)".to_string());
        (
            "msedge.exe",
            vec![
                format!(r"{}\Microsoft\Edge\Application\msedge.exe", program_files_x86),
                format!(r"{}\Microsoft\Edge\Application\msedge.exe", program_files),
            ]
        )
    } else if prog_lower.contains("brave") {
        let local_appdata = std::env::var("LOCALAPPDATA").unwrap_or_default();
        let program_files = std::env::var("ProgramFiles").unwrap_or_else(|_| "C:\\Program Files".to_string());
        (
            "brave.exe",
            vec![
                format!(r"{}\BraveSoftware\Brave-Browser\Application\brave.exe", program_files),
                format!(r"{}\BraveSoftware\Brave-Browser\Application\brave.exe", local_appdata),
            ]
        )
    } else if prog_lower.contains("firefox") {
        let program_files = std::env::var("ProgramFiles").unwrap_or_else(|_| "C:\\Program Files".to_string());
        let program_files_x86 = std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| "C:\\Program Files (x86)".to_string());
        (
            "firefox.exe",
            vec![
                format!(r"{}\Mozilla Firefox\firefox.exe", program_files),
                format!(r"{}\Mozilla Firefox\firefox.exe", program_files_x86),
            ]
        )
    } else {
        return program.to_string();
    };
    
    // 1. Try registry lookup
    if let Some(reg_path) = find_browser_in_registry(exe_name) {
        tracing::info!("aVNC Registry Lookup: Resolved '{}' via App Paths to '{}'", program, reg_path);
        return reg_path;
    }
    
    // 2. Try common installation paths
    for path in common_paths {
        if std::path::Path::new(&path).exists() {
            tracing::info!("aVNC Registry Lookup: Resolved '{}' via well-known path to '{}'", program, path);
            return path;
        }
    }
    
    program.to_string()
}

pub fn cleanup_old_profiles() {
    if let Ok(local_appdata) = std::env::var("LOCALAPPDATA") {
        let path = std::path::Path::new(&local_appdata);
        if let Ok(entries) = std::fs::read_dir(path) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                        if name.starts_with("cumster_avnc_") {
                            let _ = std::fs::remove_dir_all(&p);
                        }
                    }
                }
            }
        }
    }
}

#[cfg(windows)]
pub fn spawn_isolated_app(
    raw_path: &str,
    job_guard: &mut JobGuard,
) -> Result<(u32, std::path::PathBuf)> {
    cleanup_old_profiles();

    let expanded_cmdline = expand_env_vars(raw_path);
    let (mut program, mut args) = parse_command_line(&expanded_cmdline);

    // Intercept Discord launcher to run the direct executable with a custom user data directory
    if program.to_lowercase().contains("discord\\update.exe") {
        if let Some(real_discord) = find_latest_discord_exe() {
            tracing::info!("aVNC: Intercepted Discord launcher, resolved to direct exe: '{}'", real_discord);
            program = real_discord;
            args = Vec::new(); // Clear launcher arguments
        }
    }

    let resolved_program = resolve_browser_path(&program);
    tracing::info!("aVNC: Spawning isolated program: '{}' (resolved from '{}') with args {:?}", resolved_program, program, args);

    let local_appdata = std::env::var("LOCALAPPDATA")
        .unwrap_or_else(|_| std::env::temp_dir().to_string_lossy().to_string());
    
    // Generate a unique timestamp-based profile directory to prevent concurrent session conflicts
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let avnc_profile_dir = std::path::PathBuf::from(local_appdata).join(format!("cumster_avnc_{}", ts));
    let avnc_appdata = avnc_profile_dir.join("Roaming");
    let avnc_localappdata = avnc_profile_dir.join("Local");
    let _ = std::fs::create_dir_all(&avnc_appdata);
    let _ = std::fs::create_dir_all(&avnc_localappdata);

    let mut cmd = std::process::Command::new(&resolved_program);
    cmd.args(&args);

    // Isolate user profiles by redirecting the standard APPDATA directory
    cmd.env("APPDATA", &avnc_appdata);

    // For common browsers and Discord, also explicitly specify a custom user data directory
    let prog_lower = resolved_program.to_lowercase();
    let is_chromium = prog_lower.contains("chrome") || prog_lower.contains("msedge") || prog_lower.contains("brave");
    
    if is_chromium {
        let user_data = if prog_lower.contains("chrome") {
            avnc_localappdata.join("Google").join("Chrome").join("User Data")
        } else if prog_lower.contains("msedge") {
            avnc_localappdata.join("Microsoft").join("Edge").join("User Data")
        } else {
            avnc_localappdata.join("BraveSoftware").join("Brave-Browser").join("User Data")
        };
        let _ = std::fs::create_dir_all(&user_data);
        cmd.arg(format!("--user-data-dir={}", user_data.to_string_lossy()));
        cmd.arg("--no-first-run");
        cmd.arg("--no-default-browser-check");
        cmd.arg("--disable-gpu");
        cmd.arg("--disable-software-rasterizer");
        cmd.arg("--disable-gpu-compositing");
        cmd.arg("--disable-gpu-rasterization");
        
        // Premium Chromium isolation and performance flags
        cmd.arg("--password-store=basic");
        cmd.arg("--use-mock-keychain");
        cmd.arg("--disable-sync");
        cmd.arg("--disable-background-networking");
        cmd.arg("--disable-component-update");
        cmd.arg("--disable-extensions");
    } else if prog_lower.contains("discord.exe") {
        let user_data = avnc_localappdata.join("Discord").join("User Data");
        let _ = std::fs::create_dir_all(&user_data);
        cmd.arg(format!("--user-data-dir={}", user_data.to_string_lossy()));
        cmd.arg("--disable-gpu");
        cmd.arg("--disable-software-rasterizer");
        cmd.arg("--disable-gpu-compositing");
        cmd.arg("--disable-gpu-rasterization");
    } else if prog_lower.contains("firefox.exe") {
        let user_data = avnc_localappdata.join("Mozilla").join("Firefox").join("Profiles").join("cumster");
        let _ = std::fs::create_dir_all(&user_data);
        cmd.arg("-no-remote");
        cmd.arg("-profile");
        cmd.arg(user_data.to_string_lossy().to_string());
    }

    let child = cmd.spawn()?;
    let pid = child.id();
    tracing::info!("aVNC: Spawning returned PID: {}", pid);

    if let Some(job) = job_guard.handle {
        use std::os::windows::io::AsRawHandle;
        let proc_handle = HANDLE(child.as_raw_handle() as isize);
        unsafe {
            let _ = windows::Win32::System::JobObjects::AssignProcessToJobObject(job, proc_handle);
        }
    }

    Ok((pid, avnc_profile_dir))
}

#[cfg(windows)]
pub fn find_target_window(
    app_path: &Option<String>,
    target_pid: Option<u32>,
    action_width: u32,
    action_height: u32,
    sys: &mut sysinfo::System,
    taskbar: &Option<ITaskbarList>,
    state: &crate::plugins::remotedesktop::RemoteDesktopState,
    tx: &mpsc::Sender<ClientResponse>,
) -> Result<Option<(HWND, Option<String>)>> {
    let mut target_exe = None;
    if let Some(path) = app_path {
        let path_lower = path.to_lowercase();
        if path_lower.contains("discord") {
            target_exe = Some("discord".to_string());
        } else if path_lower.contains("chrome") {
            target_exe = Some("chrome".to_string());
        } else if path_lower.contains("msedge") {
            target_exe = Some("msedge".to_string());
        } else if path_lower.contains("brave") {
            target_exe = Some("brave".to_string());
        } else if path_lower.contains("firefox") {
            target_exe = Some("firefox".to_string());
        } else {
            let expanded = expand_env_vars(path);
            let (program, _) = parse_command_line(&expanded);
            if let Some(filename) = program.split('\\').last() {
                let exe_name = filename.replace(".exe", "").to_lowercase();
                if !exe_name.is_empty() {
                    target_exe = Some(exe_name);
                }
            }
        }
    }

    tracing::info!("aVNC: Searching for window with PID={:?}, exe={:?}", target_pid, target_exe);
    let mut target_hwnd = None;
    for _ in 0..150 {
        sys.refresh_processes();
        let mut ctx = IsolationContext {
            target_pid,
            target_exe: target_exe.clone(),
            sys,
            taskbar: taskbar.clone(),
            found_main_hwnd: None,
            target_width: action_width,
            target_height: action_height,
        };
        unsafe {
            let _ = windows::Win32::UI::WindowsAndMessaging::EnumWindows(
                Some(isolate_windows_callback),
                LPARAM(&mut ctx as *mut IsolationContext as isize),
            );
        }
        if let Some(hwnd) = ctx.found_main_hwnd {
            tracing::info!("aVNC: Found target HWND: {:?}", hwnd);
            target_hwnd = Some(hwnd);
            state.target_hwnd.store(hwnd.0 as usize, Ordering::Release);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    if target_hwnd.is_none() {
        let err_msg = format!("aVNC Error: Target application window not found (PID={:?}, exe={:?})", target_pid, target_exe);
        tracing::error!("{}", err_msg);
        let error_resp = RemoteDesktopResponse::Error { message: err_msg };
        if let Ok(encoded) = bincode::serialize(&error_resp) {
            let _ = tx.blocking_send(ClientResponse {
                origin_plugin_id: shared::protocol::command::PLUGIN_REMOTE_DESKTOP,
                status: ResponseStatus::Error,
                message: None,
                data: Some(encoded),
            });
        }
        return Ok(None);
    }

    Ok(target_hwnd.map(|hwnd| (hwnd, target_exe)))
}

#[cfg(windows)]
pub fn enforce_isolation(
    target_pid: Option<u32>,
    target_exe: &Option<String>,
    sys: &mut sysinfo::System,
    taskbar: &Option<ITaskbarList>,
    action_width: u32,
    action_height: u32,
) {
    sys.refresh_processes();
    let mut ctx = IsolationContext {
        target_pid,
        target_exe: target_exe.clone(),
        sys,
        taskbar: taskbar.clone(),
        found_main_hwnd: None,
        target_width: action_width,
        target_height: action_height,
    };
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::EnumWindows(
            Some(isolate_windows_callback),
            LPARAM(&mut ctx as *mut IsolationContext as isize),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_command_line() {
        let (prog, args) = parse_command_line(r#""C:\Program Files\Google\Chrome\Application\chrome.exe" --arg1 "some value" --arg2"#);
        assert_eq!(prog, r#"C:\Program Files\Google\Chrome\Application\chrome.exe"#);
        assert_eq!(args, vec!["--arg1".to_string(), "some value".to_string(), "--arg2".to_string()]);

        let (prog, args) = parse_command_line(r#"notepad.exe "hello world.txt""#);
        assert_eq!(prog, "notepad.exe");
        assert_eq!(args, vec!["hello world.txt".to_string()]);

        let (prog, args) = parse_command_line(r#"C:\MySpace\app.exe --my-arg="some spaced arg""#);
        assert_eq!(prog, r#"C:\MySpace\app.exe"#);
        assert_eq!(args, vec![r#"--my-arg=some spaced arg"#.to_string()]);
    }
}
