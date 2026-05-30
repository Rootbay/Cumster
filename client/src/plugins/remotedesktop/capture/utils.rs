
#[cfg(windows)]
pub struct COMGuard;

#[cfg(windows)]
impl Default for COMGuard {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(windows)]
impl COMGuard {
    pub fn new() -> Self {
        unsafe {
            let _ = windows::Win32::System::Com::CoInitializeEx(
                None,
                windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
            );
        }
        COMGuard
    }
}

#[cfg(windows)]
impl Drop for COMGuard {
    fn drop(&mut self) {
        unsafe {
            windows::Win32::System::Com::CoUninitialize();
        }
    }
}


/// Map quality slider (0-51 QP-like) to a target bitrate in bits/sec.
/// 0 = highest quality (high bitrate), 51 = lowest (low bitrate).
pub fn quality_to_bitrate(quality: u8, width: i32, height: i32) -> u32 {
    let pixels = f64::from(width * height);
    // Base bitrate: ~8 Mbps for 1080p at quality 23 (medium)
    let base_bps = pixels * 3.8; // ~3.8 bits per pixel at medium quality
    // Exponential scaling: quality 0 → 4x base, quality 51 → 0.02x base
    let scale = 4.0 * (0.9_f64).powf(f64::from(quality));
    (base_bps * scale) as u32
}

pub fn get_screen_dimensions() -> (i32, i32) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{
            GetSystemMetrics, SM_CXSCREEN, SM_CXVIRTUALSCREEN, SM_CYSCREEN, SM_CYVIRTUALSCREEN,
        };
        unsafe {
            // Try virtual screen (all monitors) first, fall back to primary
            let vw = GetSystemMetrics(SM_CXVIRTUALSCREEN);
            let vh = GetSystemMetrics(SM_CYVIRTUALSCREEN);
            if vw > 0 && vh > 0 {
                (vw, vh)
            } else {
                (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN))
            }
        }
    }
    #[cfg(not(windows))]
    {
        (1920, 1080)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MonitorRect {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

#[cfg(windows)]
pub fn get_gdi_monitor_rects() -> Vec<MonitorRect> {
    use windows::Win32::Graphics::Gdi::{
        EnumDisplayMonitors, GetMonitorInfoW, MONITORINFO, HDC, HMONITOR,
    };
    use windows::Win32::Foundation::{RECT, LPARAM, BOOL, TRUE};

    struct EnumContext {
        rects: Vec<MonitorRect>,
    }
    
    unsafe extern "system" fn monitor_enum_callback(
        h_monitor: HMONITOR,
        _hdc: HDC,
        _rect: *mut RECT,
        l_param: LPARAM,
    ) -> BOOL {
        unsafe {
            let context = &mut *(l_param.0 as *mut EnumContext);
            let mut info = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                rcMonitor: windows::Win32::Foundation::RECT::default(),
                rcWork: windows::Win32::Foundation::RECT::default(),
                dwFlags: 0,
            };
            if GetMonitorInfoW(h_monitor, &mut info).as_bool() {
                let rect = info.rcMonitor;
                context.rects.push(MonitorRect {
                    left: rect.left,
                    top: rect.top,
                    width: rect.right - rect.left,
                    height: rect.bottom - rect.top,
                });
            }
        }
        TRUE
    }

    let mut context = EnumContext { rects: Vec::new() };
    unsafe {
        let _ = EnumDisplayMonitors(
            HDC::default(),
            None,
            Some(monitor_enum_callback),
            LPARAM(&mut context as *mut EnumContext as isize),
        );
    }
    
    context.rects
}
