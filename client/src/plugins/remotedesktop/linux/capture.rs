#![cfg(target_os = "linux")]
#![allow(non_upper_case_globals)]

use anyhow::Result;
use std::sync::{Arc, Mutex, Condvar};
use std::sync::atomic::Ordering;
use crate::plugins::remotedesktop::RemoteDesktopState;
use super::CaptureBackend;

// FFI Declarations for System V Shared Memory
extern "C" {
    fn shmget(key: i32, size: usize, shmflg: i32) -> i32;
    fn shmat(shmid: i32, shmaddr: *const std::ffi::c_void, shmflg: i32) -> *mut std::ffi::c_void;
    fn shmdt(shmaddr: *const std::ffi::c_void) -> i32;
    fn shmctl(shmid: i32, cmd: i32, buf: *mut std::ffi::c_void) -> i32;
}

const IPC_PRIVATE: i32 = 0;
const IPC_CREAT: i32 = 512; // 0o1000 in octal
const IPC_RMID: i32 = 0;

pub struct X11Buffer {
    pub shmid: i32,
    pub shmaddr: *mut std::ffi::c_void,
    pub ximage: *mut x11_dl::xlib::XImage,
    pub pixel_ptr: *mut u8,
    pub is_shm: bool,
    pub width: u32,
    pub height: u32,
}

unsafe impl Send for X11Buffer {}
unsafe impl Sync for X11Buffer {}

pub struct X11SharedState {
    pub display: *mut x11_dl::xlib::Display,
    pub root: x11_dl::xlib::Window,
    pub buffers: [Option<X11Buffer>; 2],
    pub monitor_left: i32,
    pub monitor_top: i32,
    pub physical_w: u32,
    pub physical_h: u32,
    
    // Control flags
    pub capture_requested: bool,
    pub frame_ready: bool,
    pub stop_requested: bool,
    
    // Ping-pong buffer indices
    pub back_idx: usize,
    pub front_idx: usize,
}

unsafe impl Send for X11SharedState {}
unsafe impl Sync for X11SharedState {}

pub struct X11CaptureShared {
    pub state: Mutex<X11SharedState>,
    pub condvar: Condvar,
}

pub struct X11Capture {
    pub shared: Arc<X11CaptureShared>,
    pub worker_thread: Option<std::thread::JoinHandle<()>>,
}

unsafe impl Send for X11Capture {}
unsafe impl Sync for X11Capture {}

impl X11Capture {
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
            anyhow::bail!("X11Capture: stop requested during wait");
        }
        
        let back_idx = state.back_idx;
        let pixel_ptr = match &state.buffers[back_idx] {
            Some(b) => b.pixel_ptr as *mut std::ffi::c_void,
            None => anyhow::bail!("X11Capture wait: back buffer was None"),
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
            Some(b) => b.pixel_ptr as *mut std::ffi::c_void,
            None => std::ptr::null_mut(),
        }
    }
    
    pub fn width(&self) -> u32 {
        self.shared.state.lock().unwrap().physical_w
    }
    
    pub fn height(&self) -> u32 {
        self.shared.state.lock().unwrap().physical_h
    }
}

impl Drop for X11Capture {
    fn drop(&mut self) {
        tracing::info!("X11Capture: cleaning up resources and joining background thread");
        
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
        if let Ok(xlib) = x11_dl::xlib::Xlib::open() {
            if let Ok(xshm) = x11_dl::xshm::XShm::open() {
                unsafe {
                    for i in 0..2 {
                        if let Some(buf) = state.buffers[i].take() {
                            cleanup_buffer(&xlib, &xshm, state.display, buf);
                        }
                    }
                }
            }
        }
        
        unsafe {
            if !state.display.is_null() {
                if let Ok(xlib) = x11_dl::xlib::Xlib::open() {
                    (xlib.XCloseDisplay)(state.display);
                }
            }
        }
        tracing::info!("X11Capture: resources cleaned up successfully");
    }
}

unsafe fn cleanup_buffer(
    xlib: &x11_dl::xlib::Xlib,
    xshm: &x11_dl::xshm::XShm,
    display: *mut x11_dl::xlib::Display,
    buf: X11Buffer,
) {
    if buf.is_shm {
        if !buf.ximage.is_null() {
            let shminfo = &*(buf.ximage as *const x11_dl::xlib::XImage as *const x11_dl::xshm::XShmSegmentInfo);
            (xshm.XShmDetach)(display, shminfo as *const _ as *mut _);
            (xlib.XDestroyImage)(buf.ximage);
        }
        if !buf.shmaddr.is_null() {
            shmdt(buf.shmaddr);
        }
        if buf.shmid >= 0 {
            shmctl(buf.shmid, IPC_RMID, std::ptr::null_mut());
        }
    } else {
        if !buf.ximage.is_null() {
            (xlib.XDestroyImage)(buf.ximage);
        } else if !buf.pixel_ptr.is_null() {
            let _ = Vec::from_raw_parts(buf.pixel_ptr, (buf.width * buf.height * 4) as usize, (buf.width * buf.height * 4) as usize);
        }
    }
}

pub fn init_x11(
    state_arc: Arc<RemoteDesktopState>,
    monitor_left: i32,
    monitor_top: i32,
    physical_w: u32,
    physical_h: u32,
) -> Result<CaptureBackend> {
    let xlib = x11_dl::xlib::Xlib::open().map_err(|e| anyhow::anyhow!("Failed to load Xlib: {:?}", e))?;
    let xshm = x11_dl::xshm::XShm::open().ok();
    
    unsafe {
        let display = (xlib.XOpenDisplay)(std::ptr::null());
        if display.is_null() {
            anyhow::bail!("XOpenDisplay failed");
        }
        
        let screen = (xlib.XDefaultScreen)(display);
        let root = (xlib.XRootWindow)(display, screen);
        let visual = (xlib.XDefaultVisual)(display, screen);
        let depth = (xlib.XDefaultDepth)(display, screen);
        
        // Determine whether XShm is supported by X server
        let mut has_shm = false;
        if let Some(ref h_shm) = xshm {
            let mut major = 0;
            let mut minor = 0;
            let mut pixmaps = 0;
            if (h_shm.XShmQueryVersion)(display, &mut major, &mut minor, &mut pixmaps) != 0 {
                has_shm = true;
            }
        }
        
        let mut buffers: [Option<X11Buffer>; 2] = [None, None];
        
        for i in 0..2 {
            let mut shmid = -1;
            let mut shmaddr: *mut std::ffi::c_void = std::ptr::null_mut();
            let mut ximage: *mut x11_dl::xlib::XImage = std::ptr::null_mut();
            let mut pixel_ptr: *mut u8 = std::ptr::null_mut();
            let mut buffer_is_shm = false;
            
            if has_shm {
                if let Some(ref shm_api) = xshm {
                    // Create XShm Image
                    let size = (physical_w * physical_h * 4) as usize;
                    shmid = shmget(IPC_PRIVATE, size, IPC_CREAT | 0o600);
                    if shmid >= 0 {
                        shmaddr = shmat(shmid, std::ptr::null(), 0);
                        if shmaddr != usize::MAX as *mut std::ffi::c_void {
                            let mut shminfo = Box::new(x11_dl::xshm::XShmSegmentInfo::default());
                            shminfo.shmid = shmid;
                            shminfo.shmaddr = shmaddr as *mut _;
                            shminfo.readOnly = 0;
                            
                            ximage = (shm_api.XShmCreateImage)(
                                display,
                                visual,
                                depth as u32,
                                x11_dl::xlib::ZPixmap,
                                std::ptr::null_mut(),
                                &mut *shminfo as *mut _ as *mut _,
                                physical_w,
                                physical_h,
                            );
                            
                            if !ximage.is_null() {
                                // Direct pixel pointer mapping
                                pixel_ptr = (*ximage).data as *mut u8;
                                
                                if (shm_api.XShmAttach)(display, &mut *shminfo as *mut _ as *mut _) != 0 {
                                    // Successfully attached XShm segment
                                    Box::into_raw(shminfo); // Prevent drop of ShmSegmentInfo
                                    buffer_is_shm = true;
                                } else {
                                    (xlib.XDestroyImage)(ximage);
                                    ximage = std::ptr::null_mut();
                                    shmdt(shmaddr);
                                    shmaddr = std::ptr::null_mut();
                                    shmctl(shmid, IPC_RMID, std::ptr::null_mut());
                                    shmid = -1;
                                }
                            } else {
                                shmdt(shmaddr);
                                shmaddr = std::ptr::null_mut();
                                shmctl(shmid, IPC_RMID, std::ptr::null_mut());
                                shmid = -1;
                            }
                        } else {
                            shmaddr = std::ptr::null_mut();
                            shmctl(shmid, IPC_RMID, std::ptr::null_mut());
                            shmid = -1;
                        }
                    }
                }
            }
            
            if !buffer_is_shm {
                // Fallback to standard standard image buffer
                let mut data_vec = vec![0u8; (physical_w * physical_h * 4) as usize];
                pixel_ptr = data_vec.as_mut_ptr();
                
                ximage = (xlib.XCreateImage)(
                    display,
                    visual,
                    depth as u32,
                    x11_dl::xlib::ZPixmap,
                    0,
                    pixel_ptr as *mut _,
                    physical_w,
                    physical_h,
                    32,
                    0,
                );
                
                if ximage.is_null() {
                    (xlib.XCloseDisplay)(display);
                    anyhow::bail!("XCreateImage failed");
                }
                std::mem::forget(data_vec); // Let standard image manage pixel memory
            }
            
            buffers[i] = Some(X11Buffer {
                shmid,
                shmaddr,
                ximage,
                pixel_ptr,
                is_shm: buffer_is_shm,
                width: physical_w,
                height: physical_h,
            });
        }
        
        let shared = Arc::new(X11CaptureShared {
            state: Mutex::new(X11SharedState {
                display,
                root,
                buffers,
                monitor_left,
                monitor_top,
                physical_w,
                physical_h,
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
            x11_worker_thread_loop(shared_clone, state_arc);
        });
        
        Ok(CaptureBackend::X11(X11Capture {
            shared,
            worker_thread: Some(worker_thread),
        }))
    }
}

fn x11_worker_thread_loop(shared: Arc<X11CaptureShared>, state_arc: Arc<RemoteDesktopState>) {
    let xlib = match x11_dl::xlib::Xlib::open() {
        Ok(l) => l,
        Err(e) => {
            tracing::error!("Failed to load Xlib in background worker: {:?}", e);
            return;
        }
    };
    let xshm = x11_dl::xshm::XShm::open().ok();
    let xfixes = x11_dl::xfixes::XFixes::open().ok();
    
    loop {
        let mut state = shared.state.lock().unwrap();
        while !state.capture_requested && !state.stop_requested {
            state = shared.condvar.wait(state).unwrap();
        }
        
        if state.stop_requested {
            break;
        }
        
        let display = state.display;
        let root = state.root;
        let back_idx = state.back_idx;
        
        let buffer = match &state.buffers[back_idx] {
            Some(b) => b,
            None => {
                state.capture_requested = false;
                shared.condvar.notify_all();
                continue;
            }
        };
        
        let ximage = buffer.ximage;
        let pixel_ptr = buffer.pixel_ptr;
        let is_shm = buffer.is_shm;
        let monitor_left = state.monitor_left;
        let monitor_top = state.monitor_top;
        let physical_w = state.physical_w;
        let physical_h = state.physical_h;
        
        drop(state);
        
        let result = capture_x11_frame(
            &xlib,
            &xshm,
            &xfixes,
            display,
            root,
            ximage,
            pixel_ptr,
            is_shm,
            monitor_left,
            monitor_top,
            physical_w,
            physical_h,
            &state_arc,
        );
        
        let mut state = shared.state.lock().unwrap();
        state.capture_requested = false;
        if result.is_ok() {
            state.frame_ready = true;
        } else {
            state.frame_ready = false;
        }
        shared.condvar.notify_all();
    }
    tracing::info!("X11Capture background thread ended");
}

fn capture_x11_frame(
    xlib: &x11_dl::xlib::Xlib,
    xshm: &Option<x11_dl::xshm::XShm>,
    xfixes: &Option<x11_dl::xfixes::XFixes>,
    display: *mut x11_dl::xlib::Display,
    root: x11_dl::xlib::Window,
    ximage: *mut x11_dl::xlib::XImage,
    pixel_ptr: *mut u8,
    is_shm: bool,
    monitor_left: i32,
    monitor_top: i32,
    physical_w: u32,
    physical_h: u32,
    state: &RemoteDesktopState,
) -> Result<()> {
    unsafe {
        if is_shm {
            if let Some(ref shm_api) = xshm {
                if (shm_api.XShmGetImage)(display, root, ximage, monitor_left, monitor_top, x11_dl::xlib::AllPlanes) == 0 {
                    anyhow::bail!("XShmGetImage failed");
                }
            } else {
                anyhow::bail!("XShm unavailable");
            }
        } else {
            let img = (xlib.XGetImage)(
                display,
                root,
                monitor_left,
                monitor_top,
                physical_w,
                physical_h,
                x11_dl::xlib::AllPlanes,
                x11_dl::xlib::ZPixmap,
            );
            if img.is_null() {
                anyhow::bail!("XGetImage failed");
            }
            
            // Copy pixels into our buffer
            let size = (physical_w * physical_h * 4) as usize;
            std::ptr::copy_nonoverlapping((*img).data as *const u8, pixel_ptr, size);
            (xlib.XDestroyImage)(img);
        }
        
        // Dynamic Cursor Blending using XFixes extension
        if let Some(ref fixes_api) = xfixes {
            let cursor_img = (fixes_api.XFixesGetCursorImage)(display);
            if !cursor_img.is_null() {
                let show_cursor = state.cursor_visible.load(Ordering::Acquire);
                
                // Track cursor coordinates globally in state
                state.cursor_x.store((*cursor_img).x as u32, Ordering::Release);
                state.cursor_y.store((*cursor_img).y as u32, Ordering::Release);
                state.cursor_visible.store(true, Ordering::Release);
                
                if show_cursor {
                    let cursor_x = (*cursor_img).x as i32;
                    let cursor_y = (*cursor_img).y as i32;
                    let cursor_w = (*cursor_img).width as i32;
                    let cursor_h = (*cursor_img).height as i32;
                    let cursor_xhot = (*cursor_img).xhot as i32;
                    let cursor_yhot = (*cursor_img).yhot as i32;
                    let cursor_pixels = (*cursor_img).pixels;
                    
                    let bgra_buffer = std::slice::from_raw_parts_mut(pixel_ptr, (physical_w * physical_h * 4) as usize);
                    let cx = cursor_x - cursor_xhot - monitor_left;
                    let cy = cursor_y - cursor_yhot - monitor_top;
                    
                    for y in 0..cursor_h {
                        let dest_y = cy + y;
                        if dest_y < 0 || dest_y >= physical_h as i32 {
                            continue;
                        }
                        for x in 0..cursor_w {
                            let dest_x = cx + x;
                            if dest_x < 0 || dest_x >= physical_w as i32 {
                                continue;
                            }
                            
                            let cursor_offset = (y * cursor_w + x) as usize;
                            // Each pixel value in the fixes_api.pixels is c_ulong (which is 64-bit on x64 Linux)
                            let pixel_val = *cursor_pixels.add(cursor_offset) as u64;
                            let alpha = (pixel_val >> 24) & 0xff;
                            if alpha > 0 {
                                let r = (pixel_val >> 16) & 0xff;
                                let g = (pixel_val >> 8) & 0xff;
                                let b = pixel_val & 0xff;
                                
                                let dest_offset = ((dest_y * physical_w as i32 + dest_x) * 4) as usize;
                                let dest_b = bgra_buffer[dest_offset] as u64;
                                let dest_g = bgra_buffer[dest_offset + 1] as u64;
                                let dest_r = bgra_buffer[dest_offset + 2] as u64;
                                
                                // Precise fixed-point integer division: (val * 0x8081) >> 23 is equal to val / 255
                                bgra_buffer[dest_offset] = (((b * alpha + dest_b * (255 - alpha)) * 0x8081) >> 23) as u8;
                                bgra_buffer[dest_offset + 1] = (((g * alpha + dest_g * (255 - alpha)) * 0x8081) >> 23) as u8;
                                bgra_buffer[dest_offset + 2] = (((r * alpha + dest_r * (255 - alpha)) * 0x8081) >> 23) as u8;
                                bgra_buffer[dest_offset + 3] = 255;
                            }
                        }
                    }
                }
                
                (xlib.XFree)(cursor_img as *mut _);
            }
        }
    }
    Ok(())
}

pub fn enumerate_monitors() -> Result<Vec<shared::models::remotedesktop::MonitorInfo>> {
    let xlib = x11_dl::xlib::Xlib::open().map_err(|e| anyhow::anyhow!("Xlib load error: {:?}", e))?;
    unsafe {
        let display = (xlib.XOpenDisplay)(std::ptr::null());
        if display.is_null() {
            anyhow::bail!("XOpenDisplay failed");
        }
        let screen = (xlib.XDefaultScreen)(display);
        let root = (xlib.XRootWindow)(display, screen);

        let mut monitors_vec = Vec::new();

        // Attempt to load Xrandr dynamically for multi-monitor support
        if let Ok(xrandr) = x11_dl::xrandr::Xrandr::open() {
            let mut nmonitors = 0;
            // XRRGetMonitors is available in RandR 1.5+
            let monitors_ptr = (xrandr.XRRGetMonitors)(display, root, 1, &mut nmonitors);
            if !monitors_ptr.is_null() && nmonitors > 0 {
                let monitors_slice = std::slice::from_raw_parts(monitors_ptr, nmonitors as usize);
                for (i, monitor) in monitors_slice.iter().enumerate() {
                    let name_atom = monitor.name;
                    let mut name_str = format!("Monitor #{}", i);
                    if name_atom != 0 {
                        let atom_name_ptr = (xlib.XGetAtomName)(display, name_atom);
                        if !atom_name_ptr.is_null() {
                            if let Ok(c_str) = std::ffi::CStr::from_ptr(atom_name_ptr).to_str() {
                                name_str = c_str.to_string();
                            }
                            (xlib.XFree)(atom_name_ptr.cast());
                        }
                    }

                    monitors_vec.push(shared::models::remotedesktop::MonitorInfo {
                        id: i as u8,
                        name: name_str,
                        left: monitor.x as i32,
                        top: monitor.y as i32,
                        width: monitor.width as u16,
                        height: monitor.height as u16,
                        is_primary: monitor.primary != 0,
                    });
                }
                (xrandr.XRRFreeMonitors)(monitors_ptr);
            }
        }

        (xlib.XCloseDisplay)(display);

        if monitors_vec.is_empty() {
            // Fallback to default screen if Xrandr query returned nothing or failed
            unsafe {
                let display = (xlib.XOpenDisplay)(std::ptr::null());
                if display.is_null() {
                    anyhow::bail!("XOpenDisplay failed in fallback");
                }
                let screen = (xlib.XDefaultScreen)(display);
                let w = (xlib.XDisplayWidth)(display, screen) as u16;
                let h = (xlib.XDisplayHeight)(display, screen) as u16;
                (xlib.XCloseDisplay)(display);

                Ok(vec![shared::models::remotedesktop::MonitorInfo {
                    id: 0,
                    name: "Default Linux Screen".to_string(),
                    left: 0,
                    top: 0,
                    width: w,
                    height: h,
                    is_primary: true,
                }])
            }
        } else {
            Ok(monitors_vec)
        }
    }
}
