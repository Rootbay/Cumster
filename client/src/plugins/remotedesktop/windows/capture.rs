#![cfg(windows)]

use anyhow::Result;
use std::sync::{Arc, Mutex, Condvar};
use std::sync::atomic::Ordering;
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorInfo, DrawIconEx, CURSORINFO, CURSOR_SHOWING, DI_NORMAL, GetDesktopWindow,
};
use crate::plugins::remotedesktop::RemoteDesktopState;
use super::CaptureBackend;

pub struct COMGuard;

impl Default for COMGuard {
    fn default() -> Self {
        Self::new()
    }
}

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

impl Drop for COMGuard {
    fn drop(&mut self) {
        unsafe {
            windows::Win32::System::Com::CoUninitialize();
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MonitorRect {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
}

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

pub struct GdiBuffer {
    pub hdc_mem: windows::Win32::Graphics::Gdi::HDC,
    pub hbm: windows::Win32::Graphics::Gdi::HBITMAP,
    pub old_bm: windows::Win32::Graphics::Gdi::HGDIOBJ,
    pub pixel_ptr: *mut std::ffi::c_void,
}

unsafe impl Send for GdiBuffer {}
unsafe impl Sync for GdiBuffer {}

pub struct GdiSharedState {
    pub hwnd: windows::Win32::Foundation::HWND,
    pub hdc_screen: windows::Win32::Graphics::Gdi::HDC,
    pub buffers: [Option<GdiBuffer>; 2],
    pub physical_w: u32,
    pub physical_h: u32,
    pub is_window_capture: bool,
    pub monitor_left: i32,
    pub monitor_top: i32,
    
    // Control flags
    pub capture_requested: bool,
    pub frame_ready: bool,
    pub stop_requested: bool,
    
    // Ping-pong buffer indices
    pub back_idx: usize,
    pub front_idx: usize,
}

pub struct GdiCaptureShared {
    pub state: Mutex<GdiSharedState>,
    pub condvar: Condvar,
}

pub struct GdiCapture {
    pub shared: Arc<GdiCaptureShared>,
    pub worker_thread: Option<std::thread::JoinHandle<()>>,
}

unsafe impl Send for GdiCapture {}
unsafe impl Sync for GdiCapture {}

impl GdiCapture {
    pub fn capture_async_trigger(&self) {
        let mut state = self.shared.state.lock().unwrap();
        if !state.capture_requested {
            state.capture_requested = true;
            state.frame_ready = false;
            self.shared.condvar.notify_all();
        }
    }
    
    pub fn capture_async_wait(&self) -> Result<*mut std::ffi::c_void> {
        let mut state = self.shared.state.lock().unwrap();
        while !state.frame_ready && !state.stop_requested {
            state = self.shared.condvar.wait(state).unwrap();
        }
        
        if state.stop_requested {
            anyhow::bail!("GdiCapture: stop requested during wait");
        }
        
        let back_idx = state.back_idx;
        let pixel_ptr = match &state.buffers[back_idx] {
            Some(b) => b.pixel_ptr,
            None => anyhow::bail!("GdiCapture wait: back buffer was None"),
        };
        
        // Swap front and back buffers
        state.front_idx = back_idx;
        state.back_idx = 1 - back_idx;
        state.frame_ready = false;
        
        Ok(pixel_ptr)
    }
    
    pub fn get_front_pixel_ptr(&self) -> *mut std::ffi::c_void {
        let state = self.shared.state.lock().unwrap();
        match &state.buffers[state.front_idx] {
            Some(b) => b.pixel_ptr,
            None => std::ptr::null_mut(),
        }
    }
    
    pub fn resize(&self, new_w: u32, new_h: u32) -> bool {
        let mut state = self.shared.state.lock().unwrap();
        while state.capture_requested {
            state = self.shared.condvar.wait(state).unwrap();
        }
        
        use windows::Win32::Graphics::Gdi::{
            DeleteDC, DeleteObject, SelectObject, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, BITMAPINFO,
            BITMAPINFOHEADER, RGBQUAD, BI_RGB,
        };
        
        unsafe {
            for i in 0..2 {
                if let Some(buf) = state.buffers[i].take() {
                    SelectObject(buf.hdc_mem, buf.old_bm);
                    let _ = DeleteObject(buf.hbm);
                    let _ = DeleteDC(buf.hdc_mem);
                }
            }
            
            let bmi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: new_w as i32,
                    biHeight: -(new_h as i32),
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    biSizeImage: 0,
                    biXPelsPerMeter: 0,
                    biYPelsPerMeter: 0,
                    biClrUsed: 0,
                    biClrImportant: 0,
                },
                bmiColors: [RGBQUAD::default()],
            };
            
            for i in 0..2 {
                let hdc_mem = CreateCompatibleDC(state.hdc_screen);
                if hdc_mem.is_invalid() {
                    tracing::error!("GdiCapture resize: CreateCompatibleDC failed");
                    return false;
                }
                
                let mut pixel_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
                let hbm = match CreateDIBSection(
                    state.hdc_screen,
                    &bmi,
                    DIB_RGB_COLORS,
                    &mut pixel_ptr,
                    windows::Win32::Foundation::HANDLE::default(),
                    0,
                ) {
                    Ok(h) if !h.is_invalid() && !pixel_ptr.is_null() => h,
                    _ => {
                        let _ = DeleteDC(hdc_mem);
                        tracing::error!("GdiCapture resize: CreateDIBSection failed");
                        return false;
                    }
                };
                
                let old_bm = SelectObject(hdc_mem, hbm);
                state.buffers[i] = Some(GdiBuffer {
                    hdc_mem,
                    hbm,
                    old_bm,
                    pixel_ptr,
                });
            }
            
            state.physical_w = new_w;
            state.physical_h = new_h;
            state.capture_requested = false;
            state.frame_ready = false;
        }
        true
    }

    pub fn width(&self) -> u32 {
        self.shared.state.lock().unwrap().physical_w
    }
    
    pub fn height(&self) -> u32 {
        self.shared.state.lock().unwrap().physical_h
    }
    
    pub fn monitor_left(&self) -> i32 {
        self.shared.state.lock().unwrap().monitor_left
    }
    
    pub fn monitor_top(&self) -> i32 {
        self.shared.state.lock().unwrap().monitor_top
    }
    
    pub fn is_window_capture(&self) -> bool {
        self.shared.state.lock().unwrap().is_window_capture
    }
    
    pub fn hwnd(&self) -> windows::Win32::Foundation::HWND {
        self.shared.state.lock().unwrap().hwnd
    }
    
    pub fn hdc_screen(&self) -> windows::Win32::Graphics::Gdi::HDC {
        self.shared.state.lock().unwrap().hdc_screen
    }
}

impl Drop for GdiCapture {
    fn drop(&mut self) {
        tracing::info!("GdiCapture: cleaning up resources and joining background thread");
        
        {
            let mut state = self.shared.state.lock().unwrap();
            state.stop_requested = true;
            state.capture_requested = false;
            self.shared.condvar.notify_all();
        }
        
        if let Some(handle) = self.worker_thread.take() {
            let _ = handle.join();
        }
        
        let mut state = self.shared.state.lock().unwrap();
        use windows::Win32::Graphics::Gdi::{DeleteDC, DeleteObject, ReleaseDC, SelectObject};
        unsafe {
            for i in 0..2 {
                if let Some(buf) = state.buffers[i].take() {
                    SelectObject(buf.hdc_mem, buf.old_bm);
                    let _ = DeleteObject(buf.hbm);
                    let _ = DeleteDC(buf.hdc_mem);
                }
            }
            ReleaseDC(state.hwnd, state.hdc_screen);
        }
        tracing::info!("GdiCapture: Win32 GDI resources cleaned up successfully");
    }
}

pub fn init_gdi(
    state_arc: Arc<RemoteDesktopState>,
    is_window_capture: bool,
    target_window: Option<windows::Win32::Foundation::HWND>,
    monitor_left: i32,
    monitor_top: i32,
    physical_w: u32,
    physical_h: u32,
) -> Result<CaptureBackend> {
    use windows::Win32::Graphics::Gdi::{
        GetDC, CreateCompatibleDC, CreateDIBSection, DeleteDC, SelectObject, DeleteObject,
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, RGBQUAD, DIB_RGB_COLORS,
    };

    unsafe {
        let target_hwnd_capture = if is_window_capture {
            target_window.ok_or_else(|| anyhow::anyhow!("Target HWND not specified"))?
        } else {
            GetDesktopWindow()
        };
        let hdc_screen = if is_window_capture {
            windows::Win32::Graphics::Gdi::GetWindowDC(target_hwnd_capture)
        } else {
            GetDC(target_hwnd_capture)
        };
        if hdc_screen.is_invalid() {
            anyhow::bail!("GetDC/GetWindowDC failed");
        }
        
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: physical_w as i32,
                biHeight: -(physical_h as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [RGBQUAD::default()],
        };
        
        let mut buffers: [Option<GdiBuffer>; 2] = [None, None];
        
        for i in 0..2 {
            let hdc_mem = CreateCompatibleDC(hdc_screen);
            if hdc_mem.is_invalid() {
                if i == 1 {
                    if let Some(buf) = buffers[0].take() {
                        SelectObject(buf.hdc_mem, buf.old_bm);
                        let _ = DeleteObject(buf.hbm);
                        let _ = DeleteDC(buf.hdc_mem);
                    }
                }
                windows::Win32::Graphics::Gdi::ReleaseDC(target_hwnd_capture, hdc_screen);
                anyhow::bail!("CreateCompatibleDC failed");
            }
            
            let mut pixel_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
            let hbm = match CreateDIBSection(
                hdc_screen,
                &bmi,
                DIB_RGB_COLORS,
                &mut pixel_ptr,
                windows::Win32::Foundation::HANDLE::default(),
                0,
            ) {
                Ok(h) if !h.is_invalid() && !pixel_ptr.is_null() => h,
                _ => {
                    let _ = DeleteDC(hdc_mem);
                    if i == 1 {
                        if let Some(buf) = buffers[0].take() {
                            SelectObject(buf.hdc_mem, buf.old_bm);
                            let _ = DeleteObject(buf.hbm);
                            let _ = DeleteDC(buf.hdc_mem);
                        }
                    }
                    windows::Win32::Graphics::Gdi::ReleaseDC(target_hwnd_capture, hdc_screen);
                    anyhow::bail!("CreateDIBSection failed");
                }
            };
            
            let old_bm = SelectObject(hdc_mem, hbm);
            buffers[i] = Some(GdiBuffer {
                hdc_mem,
                hbm,
                old_bm,
                pixel_ptr,
            });
        }
        
        let shared = Arc::new(GdiCaptureShared {
            state: Mutex::new(GdiSharedState {
                hwnd: target_hwnd_capture,
                hdc_screen,
                buffers,
                physical_w,
                physical_h,
                is_window_capture,
                monitor_left,
                monitor_top,
                capture_requested: false,
                frame_ready: false,
                stop_requested: false,
                back_idx: 0,
                front_idx: 0,
            }),
            condvar: Condvar::new(),
        });
        
        let shared_clone = shared.clone();
        let worker_thread = std::thread::spawn(move || {
            gdi_worker_thread_loop(shared_clone, state_arc);
        });
        
        Ok(CaptureBackend::Gdi(GdiCapture {
            shared,
            worker_thread: Some(worker_thread),
        }))
    }
}

fn gdi_worker_thread_loop(shared: Arc<GdiCaptureShared>, state_arc: Arc<RemoteDesktopState>) {
    loop {
        let mut state = shared.state.lock().unwrap();
        while !state.capture_requested && !state.stop_requested {
            state = shared.condvar.wait(state).unwrap();
        }
        
        if state.stop_requested {
            break;
        }
        
        let hwnd = state.hwnd;
        let hdc_screen = state.hdc_screen;
        
        let buffer = match &state.buffers[state.back_idx] {
            Some(b) => b,
            None => {
                state.capture_requested = false;
                shared.condvar.notify_all();
                continue;
            }
        };
        let hdc_mem = buffer.hdc_mem;
        let monitor_left = state.monitor_left;
        let monitor_top = state.monitor_top;
        let physical_w = state.physical_w;
        let physical_h = state.physical_h;
        let is_window_capture = state.is_window_capture;
        
        drop(state);
        
        let result = capture_gdi_frame(
            hwnd,
            hdc_screen,
            hdc_mem,
            monitor_left,
            monitor_top,
            physical_w,
            physical_h,
            is_window_capture,
            &state_arc,
        );
        
        let mut state = shared.state.lock().unwrap();
        state.capture_requested = false;
        if result.is_ok() {
            state.frame_ready = true;
        } else {
            tracing::warn!("GDI background capture error: {:?}", result.err());
            state.frame_ready = false;
        }
        shared.condvar.notify_all();
    }
    tracing::info!("GdiCapture background thread ended");
}

pub fn recreate_gdi_dib(
    hdc_screen: windows::Win32::Graphics::Gdi::HDC,
    hdc_mem: windows::Win32::Graphics::Gdi::HDC,
    hbm: &mut windows::Win32::Graphics::Gdi::HBITMAP,
    old_bm: &mut windows::Win32::Graphics::Gdi::HGDIOBJ,
    pixel_ptr: &mut *mut std::ffi::c_void,
    curr_w: u32,
    curr_h: u32,
) -> bool {
    use windows::Win32::Graphics::Gdi::{
        SelectObject, DeleteObject, CreateDIBSection, DIB_RGB_COLORS, BITMAPINFO,
        BITMAPINFOHEADER, RGBQUAD, BI_RGB,
    };
    
    unsafe {
        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: curr_w as i32,
                biHeight: -(curr_h as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [RGBQUAD::default()],
        };
        let mut new_pixel_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
        match CreateDIBSection(
            hdc_screen,
            &bmi,
            DIB_RGB_COLORS,
            &mut new_pixel_ptr,
            windows::Win32::Foundation::HANDLE::default(),
            0,
        ) {
            Ok(new_hbm) if !new_hbm.is_invalid() && !new_pixel_ptr.is_null() => {
                SelectObject(hdc_mem, *old_bm);
                let _ = DeleteObject(*hbm);
                
                *hbm = new_hbm;
                *pixel_ptr = new_pixel_ptr;
                *old_bm = SelectObject(hdc_mem, *hbm);
                true
            }
            err => {
                tracing::error!("Recreating DIB section failed: {:?}", err);
                false
            }
        }
    }
}

pub fn capture_gdi_frame(
    hwnd: windows::Win32::Foundation::HWND,
    hdc_screen: windows::Win32::Graphics::Gdi::HDC,
    hdc_mem: windows::Win32::Graphics::Gdi::HDC,
    monitor_left: i32,
    monitor_top: i32,
    physical_w: u32,
    physical_h: u32,
    is_window_capture: bool,
    state: &RemoteDesktopState,
) -> Result<()> {
    use windows::Win32::Graphics::Gdi::{BitBlt, SRCCOPY};
    
    let (src_x, src_y) = if is_window_capture {
        (0, 0)
    } else {
        (monitor_left, monitor_top)
    };

    unsafe {
        let mut capture_ok = false;
        if is_window_capture {
            #[link(name = "user32")]
            unsafe extern "system" {
                fn PrintWindow(
                    hwnd: windows::Win32::Foundation::HWND,
                    hdcBlt: windows::Win32::Graphics::Gdi::HDC,
                    nFlags: u32,
                ) -> windows::Win32::Foundation::BOOL;
            }
            if PrintWindow(hwnd, hdc_mem, 2).as_bool() {
                capture_ok = true;
            } else {
                tracing::warn!("PrintWindow failed on target window capture");
            }
        }

        if !capture_ok {
            BitBlt(
                hdc_mem,
                0,
                0,
                physical_w as i32,
                physical_h as i32,
                hdc_screen,
                src_x,
                src_y,
                SRCCOPY,
            )?;
        }
        
        // Draw GDI cursor if visible
        if is_window_capture {
            if state.cursor_visible.load(Ordering::Acquire) {
                let mut cursor_info = CURSORINFO::default();
                cursor_info.cbSize = std::mem::size_of::<CURSORINFO>() as u32;
                let h_cursor = if GetCursorInfo(&raw mut cursor_info).is_ok()
                    && cursor_info.flags == CURSOR_SHOWING
                {
                    cursor_info.hCursor
                } else {
                    windows::Win32::UI::WindowsAndMessaging::LoadCursorW(
                        None,
                        windows::Win32::UI::WindowsAndMessaging::IDC_ARROW,
                    )
                    .unwrap_or_default()
                };
                if h_cursor.0 != 0 {
                    let virt_x = (f64::from(state.cursor_x.load(Ordering::Acquire)) / 65536.0 * f64::from(physical_w)) as i32;
                    let virt_y = (f64::from(state.cursor_y.load(Ordering::Acquire)) / 65536.0 * f64::from(physical_h)) as i32;
                    let _ = DrawIconEx(
                        hdc_mem,
                        virt_x,
                        virt_y,
                        h_cursor,
                        0,
                        0,
                        0,
                        windows::Win32::Graphics::Gdi::HBRUSH::default(),
                        DI_NORMAL,
                    );
                }
            }
        } else {
            let mut cursor_info = CURSORINFO::default();
            cursor_info.cbSize = std::mem::size_of::<CURSORINFO>() as u32;
            if GetCursorInfo(&raw mut cursor_info).is_ok()
                && cursor_info.flags == CURSOR_SHOWING
            {
                let _ = DrawIconEx(
                    hdc_mem,
                    cursor_info.ptScreenPos.x - monitor_left,
                    cursor_info.ptScreenPos.y - monitor_top,
                    cursor_info.hCursor,
                    0,
                    0,
                    0,
                    windows::Win32::Graphics::Gdi::HBRUSH::default(),
                    DI_NORMAL,
                );
            }
        }
    }
    Ok(())
}
