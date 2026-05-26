import os

filepath = r"c:\Users\hellich\Desktop\Cumster\client\src\plugins\avnc\mod.rs"

with open(filepath, "r", encoding="utf-8") as f:
    lines = f.readlines()

out = []
skip = False
for i, line in enumerate(lines):
    if line.startswith("pub struct IsolationContext<'a> {"):
        skip = True
        
    if skip and line.startswith("pub fn expand_env_vars("):
        skip = False

    if line.startswith("pub fn find_target_window("):
        skip = True
        
    if skip and line.startswith("#[cfg(test)]"):
        skip = False

    if not skip:
        out.append(line)

new_content = "".join(out)

# Now we have stripped IsolationContext, is_descendant_of, matches_exe_name, isolate_windows_callback, find_target_window, enforce_isolation
# We need to modify spawn_isolated_app
# It's currently using std::process::Command. We need to replace it.

spawn_start = new_content.find("pub fn spawn_isolated_app(")
spawn_end = new_content.find("Ok((pid, avnc_profile_dir))", spawn_start)
spawn_end = new_content.find("}", spawn_end) + 1

original_spawn = new_content[spawn_start:spawn_end]

virtual_desktop_code = """
#[cfg(windows)]
use windows::Win32::System::StationsAndDesktops::{HDESK, CreateDesktopW, CloseDesktop, SetThreadDesktop, DESKTOP_ALL_ACCESS, GetThreadDesktop};
#[cfg(windows)]
use windows::core::{PCWSTR, HSTRING, PWSTR};

#[cfg(windows)]
pub struct VirtualDesktop {
    pub hdesk: HDESK,
    pub name: String,
    pub original_hdesk: HDESK,
}

#[cfg(windows)]
impl VirtualDesktop {
    pub fn create(name: &str) -> Result<Self> {
        unsafe {
            use windows::Win32::System::Threading::GetCurrentThreadId;
            let original_hdesk = GetThreadDesktop(GetCurrentThreadId());
            
            let hstring = HSTRING::from(name);
            let hdesk = CreateDesktopW(
                &hstring,
                PCWSTR::null(),
                PCWSTR::null(),
                0,
                DESKTOP_ALL_ACCESS.0,
                None,
            ).map_err(|e| anyhow::anyhow!("CreateDesktopW failed: {}", e))?;
            
            Ok(Self { hdesk, name: name.to_string(), original_hdesk })
        }
    }

    pub fn switch_thread(&self) -> Result<()> {
        unsafe {
            SetThreadDesktop(self.hdesk).map_err(|e| anyhow::anyhow!("SetThreadDesktop failed: {}", e))?;
            Ok(())
        }
    }
}

#[cfg(windows)]
impl Drop for VirtualDesktop {
    fn drop(&mut self) {
        unsafe {
            let _ = SetThreadDesktop(self.original_hdesk);
            let _ = CloseDesktop(self.hdesk);
        }
    }
}

fn create_env_block(appdata: &str) -> Vec<u16> {
    let mut vars: Vec<(String, String)> = std::env::vars().collect();
    let mut found = false;
    for (k, v) in vars.iter_mut() {
        if k.eq_ignore_ascii_case("APPDATA") {
            *v = appdata.to_string();
            found = true;
            break;
        }
    }
    if !found {
        vars.push(("APPDATA".to_string(), appdata.to_string()));
    }
    
    // Windows requires the environment block to be sorted alphabetically by key (case-insensitively)
    vars.sort_by(|a, b| a.0.to_uppercase().cmp(&b.0.to_uppercase()));
    
    let mut block = Vec::new();
    for (k, v) in vars {
        let entry = format!("{}={}", k, v);
        block.extend(entry.encode_utf16());
        block.push(0);
    }
    block.push(0);
    block
}

#[cfg(windows)]
pub fn spawn_isolated_app(
    raw_path: &str,
    job_guard: &mut JobGuard,
    desktop_name: Option<&str>,
) -> Result<(u32, std::path::PathBuf)> {
"""

# Let's replace the original spawn_isolated_app body
new_spawn_body = """    cleanup_old_profiles();

    let expanded_cmdline = expand_env_vars(raw_path);
    let (mut program, mut args) = parse_command_line(&expanded_cmdline);

    if program.to_lowercase().contains("discord\\\\update.exe") {
        if let Some(real_discord) = find_latest_discord_exe() {
            tracing::info!("aVNC: Intercepted Discord launcher, resolved to direct exe: '{}'", real_discord);
            program = real_discord;
            args = Vec::new();
        }
    }

    let resolved_program = resolve_browser_path(&program);
    tracing::info!("aVNC: Spawning isolated program: '{}' (resolved from '{}') with args {:?}", resolved_program, program, args);

    let local_appdata = std::env::var("LOCALAPPDATA")
        .unwrap_or_else(|_| std::env::temp_dir().to_string_lossy().to_string());
    
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let avnc_profile_dir = std::path::PathBuf::from(local_appdata).join(format!("cumster_avnc_{}", ts));
    let avnc_appdata = avnc_profile_dir.join("Roaming");
    let avnc_localappdata = avnc_profile_dir.join("Local");
    let _ = std::fs::create_dir_all(&avnc_appdata);
    let _ = std::fs::create_dir_all(&avnc_localappdata);

    let mut full_cmdline = format!("\\\"{}\\\"", resolved_program);
    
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
        args.push(format!("--user-data-dir={}", user_data.to_string_lossy()));
        args.push("--no-first-run".to_string());
        args.push("--no-default-browser-check".to_string());
        args.push("--disable-gpu".to_string());
        args.push("--disable-software-rasterizer".to_string());
        args.push("--disable-gpu-compositing".to_string());
        args.push("--disable-gpu-rasterization".to_string());
        args.push("--password-store=basic".to_string());
        args.push("--use-mock-keychain".to_string());
        args.push("--disable-sync".to_string());
        args.push("--disable-background-networking".to_string());
        args.push("--disable-component-update".to_string());
        args.push("--disable-extensions".to_string());
        args.push("--start-maximized".to_string());
    } else if prog_lower.contains("discord.exe") {
        let user_data = avnc_localappdata.join("Discord").join("User Data");
        let _ = std::fs::create_dir_all(&user_data);
        args.push(format!("--user-data-dir={}", user_data.to_string_lossy()));
        args.push("--disable-gpu".to_string());
        args.push("--disable-software-rasterizer".to_string());
        args.push("--disable-gpu-compositing".to_string());
        args.push("--disable-gpu-rasterization".to_string());
    } else if prog_lower.contains("firefox.exe") {
        let user_data = avnc_localappdata.join("Mozilla").join("Firefox").join("Profiles").join("cumster");
        let _ = std::fs::create_dir_all(&user_data);
        args.push("-no-remote".to_string());
        args.push("-profile".to_string());
        args.push(user_data.to_string_lossy().to_string());
    }

    for arg in args {
        full_cmdline.push(' ');
        full_cmdline.push_str(&arg);
    }

    let mut env_block = create_env_block(&avnc_appdata.to_string_lossy());
    let mut cmdline_utf16: Vec<u16> = full_cmdline.encode_utf16().collect();
    cmdline_utf16.push(0);
    
    use windows::Win32::System::Threading::{CreateProcessW, STARTUPINFOW, PROCESS_INFORMATION, NORMAL_PRIORITY_CLASS, STARTF_USESHOWWINDOW, CREATE_UNICODE_ENVIRONMENT};
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWMAXIMIZED;

    let mut si = STARTUPINFOW::default();
    si.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
    si.dwFlags = STARTF_USESHOWWINDOW;
    si.wShowWindow = SW_SHOWMAXIMIZED.0 as u16;
    
    let mut desk_utf16 = Vec::new();
    if let Some(dname) = desktop_name {
        desk_utf16 = format!("{}\\\0", dname).encode_utf16().collect();
        si.lpDesktop = PWSTR(desk_utf16.as_mut_ptr());
    }

    let mut pi = PROCESS_INFORMATION::default();

    unsafe {
        CreateProcessW(
            PCWSTR::null(),
            PWSTR(cmdline_utf16.as_mut_ptr()),
            None,
            None,
            BOOL(0),
            NORMAL_PRIORITY_CLASS | CREATE_UNICODE_ENVIRONMENT,
            Some(env_block.as_mut_ptr() as *const _),
            PCWSTR::null(),
            &si,
            &mut pi,
        ).map_err(|e| anyhow::anyhow!("CreateProcessW failed: {}", e))?;
        
        let _ = CloseHandle(pi.hThread);
        
        if let Some(job) = job_guard.handle {
            let _ = windows::Win32::System::JobObjects::AssignProcessToJobObject(job, pi.hProcess);
        }
        let _ = CloseHandle(pi.hProcess);
    }

    Ok((pi.dwProcessId, avnc_profile_dir))
}
"""

final_content = new_content.replace(original_spawn, virtual_desktop_code + new_spawn_body)

# Also remove ITaskbarList import as it's no longer needed
final_content = final_content.replace("use windows::Win32::UI::Shell::ITaskbarList;\n", "")

with open(filepath, "w", encoding="utf-8") as f:
    f.write(final_content)

print("mod.rs updated.")
