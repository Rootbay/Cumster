use anyhow::Result;

#[cfg(windows)]
use windows::Win32::System::StationsAndDesktops::{HDESK, CreateDesktopW, CloseDesktop, SetThreadDesktop, GetThreadDesktop, DESKTOP_CONTROL_FLAGS};
#[cfg(windows)]
use windows::core::{PCWSTR, HSTRING};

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
            let original_hdesk = GetThreadDesktop(GetCurrentThreadId())
                .map_err(|e| anyhow::anyhow!("GetThreadDesktop failed: {}", e))?;
            
            let hstring = HSTRING::from(name);
            let hdesk = CreateDesktopW(
                &hstring,
                PCWSTR::null(),
                None,
                DESKTOP_CONTROL_FLAGS(0),
                0x01FF | 0x000F0000, // DESKTOP_ALL_ACCESS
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

    pub fn cleanup_processes(&self) {
        unsafe {
            use windows::Win32::System::StationsAndDesktops::EnumDesktopWindows;
            use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
            use windows::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};
            use windows::Win32::Foundation::{HWND, LPARAM, BOOL, TRUE, CloseHandle};

            unsafe extern "system" fn kill_enum_func(hwnd: HWND, lparam: LPARAM) -> BOOL {
                let mut pid = 0;
                let _ = GetWindowThreadProcessId(hwnd, Some(&mut pid));
                if pid != 0 && pid != std::process::id() {
                    crate::debug_log::log_debug(&format!("VirtualDesktop::cleanup_processes: Terminating process on desktop (PID: {})", pid));
                    if let Ok(h_process) = OpenProcess(PROCESS_TERMINATE, BOOL(0), pid) {
                        let _ = TerminateProcess(h_process, 0);
                        let _ = CloseHandle(h_process);
                    }
                }
                TRUE
            }

            crate::debug_log::log_debug(&format!("VirtualDesktop::cleanup_processes: Cleaning up all window processes on desktop '{}'", self.name));
            let _ = EnumDesktopWindows(self.hdesk, Some(kill_enum_func), LPARAM(0));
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
