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
        let mut avnc_profile_dir: Option<PathBuf> = None;

        if !app_path.trim().is_empty() {
            let desktop_name_opt = avnc_desktop.as_ref().map(|d| d.name.as_str());
            match spawn_isolated_app(app_path, &mut job_guard, desktop_name_opt) {
                Ok((pid, profile_dir)) => {
                    target_pid = Some(pid);
                    avnc_profile_dir = Some(profile_dir);
                }
                Err(e) => {
                    tracing::error!("aVNC: Failed to spawn '{}': {}", app_path, e);
                }
            }
        }

        let mut target_hwnd: Option<HWND> = None;
        // Wait for the window to spawn and find it on the virtual desktop
        for _ in 0..100 {
            if let Some(hwnd) = find_avnc_window(target_pid) {
                target_hwnd = Some(hwnd);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }

        let hwnd = target_hwnd.ok_or_else(|| {
            tracing::error!("aVNC: Could not find application window on virtual desktop");
            anyhow::anyhow!("aVNC window not found")
        })?;

        Ok(Self {
            hwnd,
            job_guard,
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
            }
        }

        // Give the application 500ms to save settings, release profiles, and exit gracefully
        std::thread::sleep(std::time::Duration::from_millis(500));

        // Explicitly terminate all processes in the job object to ensure they release files
        if let Some(h) = self.job_guard.handle {
            unsafe {
                tracing::info!("aVNC Cleanup: Terminating job process tree to release files");
                let _ = windows::Win32::System::JobObjects::TerminateJobObject(h, 0);
            }
            // Wait another 200ms for OS to release file handles
            std::thread::sleep(std::time::Duration::from_millis(200));
        }

        // Delete the temporary profile directory to avoid cluttering disk
        if let Some(ref profile_dir) = self.avnc_profile_dir {
            tracing::info!("aVNC Cleanup: Deleting temporary profile directory {:?}", profile_dir);
            for _ in 0..5 {
                if std::fs::remove_dir_all(profile_dir).is_ok() {
                    tracing::info!("aVNC Cleanup: Successfully deleted profile directory");
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(150));
            }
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
