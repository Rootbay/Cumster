import os

filepath = r"c:\Users\hellich\Desktop\Cumster\client\src\plugins\remotedesktop\capture\mod.rs"

with open(filepath, "r", encoding="utf-8") as f:
    content = f.read()

# We want to replace everything between `let _ = timeBeginPeriod(1); }` and `let mut target_hwnd...`
start_marker = "    #[cfg(windows)]\n    let _com_guard = COMGuard::new();"
end_marker = "let mut target_hwnd: Option<windows::Win32::Foundation::HWND> = None;"

start_idx = content.find(start_marker)
end_idx = content.find(end_marker)

if start_idx != -1 and end_idx != -1:
    new_block = """    #[cfg(windows)]
    let mut avnc_desktop: Option<avnc::VirtualDesktop> = None;
    
    #[cfg(windows)]
    if is_avnc {
        let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let desktop_name = format!("avnc_{}", ts);
        if let Ok(desktop) = avnc::VirtualDesktop::create(&desktop_name) {
            if let Ok(_) = desktop.switch_thread() {
                avnc_desktop = Some(desktop);
            } else {
                tracing::error!("aVNC: Failed to switch thread to virtual desktop!");
            }
        } else {
            tracing::error!("aVNC: Failed to create virtual desktop!");
        }
    }

    #[cfg(windows)]
    let _com_guard = COMGuard::new();

    #[cfg(windows)]
    let mut job_guard = avnc::JobGuard {
        handle: None,
        terminate_on_drop: true,
    };
    #[cfg(windows)]
    if is_avnc {
        unsafe {
            if let Ok(job) = windows::Win32::System::JobObjects::CreateJobObjectW(None, None) {
                job_guard.handle = Some(job);
            }
        }
    }

    #[cfg(windows)]
    if let Some(ref raw_path) = app_path {
        if !raw_path.trim().is_empty() {
            let desktop_name_opt = avnc_desktop.as_ref().map(|d| d.name.as_str());
            match avnc::spawn_isolated_app(raw_path, &mut job_guard, desktop_name_opt) {
                Ok((pid, profile_dir)) => {
                    // target_pid = Some(pid);
                    // avnc_profile_dir = Some(profile_dir);
                }
                Err(e) => {
                    tracing::error!("aVNC: Failed to spawn '{}': {}", raw_path, e);
                }
            }
        }
    }

    """
    content = content[:start_idx] + new_block + content[end_idx:]

with open(filepath, "w", encoding="utf-8") as f:
    f.write(content)

print("mod.rs updated.")
