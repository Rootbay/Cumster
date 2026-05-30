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
    #[cfg(target_os = "macos")]
    {
        type CGDirectDisplayID = u32;
        #[repr(C)]
        struct CGPoint {
            x: f64,
            y: f64,
        }
        #[repr(C)]
        struct CGSize {
            width: f64,
            height: f64,
        }
        #[repr(C)]
        struct CGRect {
            origin: CGPoint,
            size: CGSize,
        }
        #[link(name = "CoreGraphics", kind = "framework")]
        extern "C" {
            fn CGMainDisplayID() -> CGDirectDisplayID;
            fn CGDisplayBounds(display: CGDirectDisplayID) -> CGRect;
        }
        unsafe {
            let bounds = CGDisplayBounds(CGMainDisplayID());
            (bounds.size.width as i32, bounds.size.height as i32)
        }
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        (1920, 1080)
    }
}
