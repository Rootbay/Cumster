#![cfg(windows)]

pub enum CaptureBackend {
    Dxgi(crate::plugins::dxgi_capture::DxgiCapture),
    Gdi {
        hwnd: ::windows::Win32::Foundation::HWND,
        hdc_screen: ::windows::Win32::Graphics::Gdi::HDC,
        hdc_mem: ::windows::Win32::Graphics::Gdi::HDC,
        hbm: ::windows::Win32::Graphics::Gdi::HBITMAP,
        old_bm: ::windows::Win32::Graphics::Gdi::HGDIOBJ,
        pixel_ptr: *mut std::ffi::c_void,
        monitor_left: i32,
        monitor_top: i32,
    },
}

pub struct GdiGridState {
    pub width: usize,
    pub height: usize,
    pub persistent_bgra: Vec<u8>,
    pub prev_hashes: Vec<u64>,
}

pub fn hash_block(bgra: &[u8], w: usize, h: usize, bx: usize, by: usize, block_w: usize, block_h: usize) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    let x_start = bx * 64;
    let y_start = by * 64;
    
    for r in 0..block_h {
        let row_offset = (y_start + r) * w * 4 + x_start * 4;
        let row_slice = &bgra[row_offset..row_offset + block_w * 4];
        
        let chunks = row_slice.chunks_exact(8);
        let remainder = chunks.remainder();
        for chunk in chunks {
            let val = u64::from_ne_bytes(chunk.try_into().unwrap());
            hash ^= val;
            hash = hash.wrapping_mul(0x100000001b3u64);
        }
        if !remainder.is_empty() {
            let mut final_bytes = [0u8; 8];
            final_bytes[..remainder.len()].copy_from_slice(remainder);
            let val = u64::from_ne_bytes(final_bytes);
            hash ^= val;
            hash = hash.wrapping_mul(0x100000001b3u64);
        }
    }
    hash
}

#[derive(Debug, Clone, Copy)]
pub struct MonitorRect {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

pub fn get_gdi_monitor_rects() -> Vec<MonitorRect> {
    use ::windows::Win32::Graphics::Gdi::{
        EnumDisplayMonitors, GetMonitorInfoW, MONITORINFO, HDC, HMONITOR,
    };
    use ::windows::Win32::Foundation::{RECT, LPARAM, BOOL, TRUE};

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
                rcMonitor: ::windows::Win32::Foundation::RECT::default(),
                rcWork: ::windows::Win32::Foundation::RECT::default(),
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
