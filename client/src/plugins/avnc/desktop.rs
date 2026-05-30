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
