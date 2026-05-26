import os

filepath = r"c:\Users\hellich\Desktop\Cumster\client\src\plugins\remotedesktop\capture\mod.rs"

with open(filepath, "r", encoding="utf-8") as f:
    content = f.read()

# Replace spawn_isolated_app block
old_spawn_block = """    let mut target_pid: Option<u32> = None;
    let mut avnc_profile_dir: Option<std::path::PathBuf> = None;
    #[cfg(windows)]
    if let Some(ref raw_path) = app_path {
        if !raw_path.trim().is_empty() {
            match avnc::spawn_isolated_app(raw_path, &mut job_guard) {
                Ok((pid, profile_dir)) => {
                    target_pid = Some(pid);
                    avnc_profile_dir = Some(profile_dir);
                }
                Err(e) => {
                    tracing::error!("aVNC: Failed to spawn '{}': {}", raw_path, e);
                }
            }
        }
    }"""

new_spawn_block = """    let mut target_pid: Option<u32> = None;
    let mut avnc_profile_dir: Option<std::path::PathBuf> = None;
    #[cfg(windows)]
    let mut avnc_desktop: Option<avnc::VirtualDesktop> = None;
    #[cfg(windows)]
    if let Some(ref raw_path) = app_path {
        if !raw_path.trim().is_empty() {
            let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
            let desktop_name = format!("avnc_{}", ts);
            if let Ok(desktop) = avnc::VirtualDesktop::create(&desktop_name) {
                if let Ok(_) = desktop.switch_thread() {
                    avnc_desktop = Some(desktop);
                }
            }
            let desktop_name_opt = avnc_desktop.as_ref().map(|d| d.name.as_str());
            match avnc::spawn_isolated_app(raw_path, &mut job_guard, desktop_name_opt) {
                Ok((pid, profile_dir)) => {
                    target_pid = Some(pid);
                    avnc_profile_dir = Some(profile_dir);
                }
                Err(e) => {
                    tracing::error!("aVNC: Failed to spawn '{}': {}", raw_path, e);
                }
            }
        }
    }"""

content = content.replace(old_spawn_block, new_spawn_block)

# Replace find_target_window block
old_find_target = """    #[cfg(windows)]
    if is_avnc {
        match avnc::find_target_window(
            &app_path,
            target_pid,
            action_width,
            action_height,
            &mut sys,
            &taskbar_instance,
            &state,
            &tx,
        ) {
            Ok(Some((hwnd, exe))) => {
                target_hwnd = Some(hwnd);
                target_exe = exe;
            }
            Ok(None) => {
                return Ok(());
            }
            Err(e) => {
                tracing::error!("aVNC error in finding target window: {}", e);
                return Ok(());
            }
        }
    }"""

new_find_target = """    #[cfg(windows)]
    if is_avnc {
        // We just use the desktop window since we are on the isolated virtual desktop
        unsafe {
            use windows::Win32::UI::WindowsAndMessaging::GetDesktopWindow;
            let hwnd = GetDesktopWindow();
            target_hwnd = Some(hwnd);
            state.target_hwnd.store(hwnd.0 as usize, Ordering::Release);
        }
    }"""

content = content.replace(old_find_target, new_find_target)

# Replace the avnc window bounds in GDI capture
old_bounds = """            if is_avnc {
                let hwnd = target_hwnd.unwrap();
                let mut rect = windows::Win32::Foundation::RECT::default();
                unsafe {
                    let _ = windows::Win32::UI::WindowsAndMessaging::GetWindowRect(hwnd, &mut rect);
                }
                local_physical_w = ((rect.right - rect.left) as u32) & !1;
                local_physical_h = ((rect.bottom - rect.top) as u32) & !1;
                tracing::info!("aVNC GDI: Initial target window rect: {:?}, size: {}x{}", rect, local_physical_w, local_physical_h);
            } else {"""

new_bounds = """            if is_avnc {
                let hwnd = target_hwnd.unwrap();
                let mut rect = windows::Win32::Foundation::RECT::default();
                unsafe {
                    let _ = windows::Win32::UI::WindowsAndMessaging::GetWindowRect(hwnd, &mut rect);
                }
                local_physical_w = ((rect.right - rect.left) as u32) & !1;
                local_physical_h = ((rect.bottom - rect.top) as u32) & !1;
                tracing::info!("aVNC GDI: Initial target window rect: {:?}, size: {}x{}", rect, local_physical_w, local_physical_h);
            } else {"""

# Replace `enforce_isolation` in the loop
old_enforce = """                if frame_count % 60 == 0 {
                    // Periodically enforce style, off-screen position, and taskbar removal for ALL windows in target process tree
                    avnc::enforce_isolation(
                        target_pid,
                        &target_exe,
                        &mut sys,
                        &taskbar_instance,
                        action_width,
                        action_height,
                    );
                }"""
new_enforce = """                // We no longer need to enforce isolation since it's on a virtual desktop"""
content = content.replace(old_enforce, new_enforce)

# Replace PrintWindow usage inside capture loop
old_printwindow = """                          if is_avnc {
                              #[link(name = "user32")]
                              unsafe extern "system" {
                                  fn PrintWindow(
                                      hwnd: windows::Win32::Foundation::HWND,
                                      hdcBlt: windows::Win32::Graphics::Gdi::HDC,
                                      nFlags: u32,
                                  ) -> windows::Win32::Foundation::BOOL;
                              }
                              // PW_RENDERFULLCONTENT = 2
                              if PrintWindow(*hwnd, *hdc_mem, 2).as_bool() {
                                  capture_ok = true;
                              }
                          }"""
new_printwindow = """                          // On a virtual desktop, BitBlt is perfectly fine and faster than PrintWindow"""
content = content.replace(old_printwindow, new_printwindow)

with open(filepath, "w", encoding="utf-8") as f:
    f.write(content)

print("capture/mod.rs updated.")
