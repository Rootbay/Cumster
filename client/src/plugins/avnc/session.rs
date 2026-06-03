use anyhow::Result;
use std::path::PathBuf;

#[cfg(windows)]
use windows::Win32::Foundation::HWND;
#[cfg(windows)]
use super::{VirtualDesktop, JobGuard, find_avnc_window, spawn_isolated_app};

pub struct AvncSession {
    #[cfg(windows)]
    pub hwnd: HWND,
    #[cfg(windows)]
    pub job_guard: JobGuard,
    #[cfg(windows)]
    pub process_handle: Option<windows::Win32::Foundation::HANDLE>,
    pub avnc_profile_dir: Option<PathBuf>,
    #[cfg(windows)]
    pub avnc_desktop: Option<VirtualDesktop>,
}

#[cfg(windows)]
impl AvncSession {
    pub fn establish(app_path: &str, _window_title: &str) -> Result<Self> {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or(std::time::Duration::from_secs(0))
            .as_nanos();
        let desktop_name = format!("avnc_{}", ts);
        
        let mut avnc_desktop: Option<VirtualDesktop> = None;
        if let Ok(desktop) = VirtualDesktop::create(&desktop_name) {
            if let Ok(_) = desktop.switch_thread() {
                avnc_desktop = Some(desktop);
            } else {
                tracing::error!("aVNC: Failed to switch thread to virtual desktop!");
            }
        } else {
            tracing::error!("aVNC: Failed to create virtual desktop!");
        }

        let mut job_guard = JobGuard {
            handle: None,
            terminate_on_drop: true,
        };
        unsafe {
            if let Ok(job) = windows::Win32::System::JobObjects::CreateJobObjectW(None, None) {
                job_guard.handle = Some(job);
            }
        }

        let mut target_pid: Option<u32> = None;
        let mut process_handle: Option<windows::Win32::Foundation::HANDLE> = None;
        let mut avnc_profile_dir: Option<PathBuf> = None;

        if !app_path.trim().is_empty() {
            let desktop_name_opt = avnc_desktop.as_ref().map(|d| d.name.as_str());
            match spawn_isolated_app(app_path, &mut job_guard, desktop_name_opt) {
                Ok((pid, handle, profile_dir)) => {
                    target_pid = Some(pid);
                    process_handle = Some(handle);
                    avnc_profile_dir = Some(profile_dir);
                }
                Err(e) => {
                    tracing::error!("aVNC: Failed to spawn '{}': {}", app_path, e);
                }
            }
        }

        let hwnd = find_avnc_window(target_pid).ok_or_else(|| {
            anyhow::anyhow!("aVNC: Specific application window not found (timeout)")
        })?;

        Ok(Self {
            hwnd,
            job_guard,
            process_handle,
            avnc_profile_dir,
            avnc_desktop,
        })
    }

    pub fn hwnd_raw(&self) -> usize {
        self.hwnd.0 as usize
    }
}

#[cfg(windows)]
impl Drop for AvncSession {
    fn drop(&mut self) {
        use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE, IsWindow};
        unsafe {
            if IsWindow(self.hwnd).as_bool() {
                tracing::info!("aVNC Cleanup: Sending WM_CLOSE to target window {:?}", self.hwnd);
                let _ = PostMessageW(
                    self.hwnd,
                    WM_CLOSE,
                    windows::Win32::Foundation::WPARAM(0),
                    windows::Win32::Foundation::LPARAM(0),
                );

                if let Some(h_process) = self.process_handle {
                    use windows::Win32::System::Threading::{WaitForSingleObject};
                    tracing::info!("aVNC Cleanup: Waiting up to 1500ms for target process to exit gracefully");
                    let _ = WaitForSingleObject(h_process, 1500);
                } else {
                    std::thread::sleep(std::time::Duration::from_millis(500));
                }
            }
        }

        // Close the process handle if open
        if let Some(h_process) = self.process_handle {
            unsafe {
                let _ = windows::Win32::Foundation::CloseHandle(h_process);
            }
        }

        // Terminate all processes running on the virtual desktop before cleanup
        if let Some(ref desktop) = self.avnc_desktop {
            desktop.cleanup_processes();
        }

        // Explicitly terminate all processes in the job object to ensure they release files
        if let Some(h) = self.job_guard.handle {
            unsafe {
                tracing::info!("aVNC Cleanup: Terminating job process tree to release files");
                let _ = windows::Win32::System::JobObjects::TerminateJobObject(h, 0);
            }
            // Wait another 200ms for OS to release file handles
            std::thread::sleep(std::time::Duration::from_millis(200));
        }

        // We preserve the persistent profile directory to keep cookies, history, and logins saved.
        if let Some(ref _profile_dir) = self.avnc_profile_dir {
            tracing::info!("aVNC: Preserving persistent profile directory");
        }
    }
}

// Fallback dummy for non-Windows platforms
#[cfg(not(windows))]
impl AvncSession {
    pub fn establish(_app_path: &str, _window_title: &str) -> Result<Self> {
        anyhow::bail!("aVNC is only supported on Windows")
    }

    pub fn hwnd_raw(&self) -> usize {
        0
    }
}
#[cfg(not(windows))]
impl AvncSession {
    pub fn establish(_app_path: &str, _window_title: &str) -> Result<Self> {
        anyhow::bail!("aVNC is only supported on Windows")
    }

    pub fn hwnd_raw(&self) -> usize {
        0
    }
}
