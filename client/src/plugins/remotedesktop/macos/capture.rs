#![cfg(target_os = "macos")]

use anyhow::Result;
use std::sync::{Arc, Mutex, Condvar};
use std::sync::atomic::Ordering;
use crate::plugins::remotedesktop::RemoteDesktopState;

pub type CGDirectDisplayID = u32;
pub type CGError = i32;
pub type CGImageRef = *mut std::ffi::c_void;
pub type CGContextRef = *mut std::ffi::c_void;
pub type CGColorSpaceRef = *mut std::ffi::c_void;
pub type CFStringRef = *mut std::ffi::c_void;
pub type CGEventRef = *mut std::ffi::c_void;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CGPoint {
    pub x: f64,
    pub y: f64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CGSize {
    pub width: f64,
    pub height: f64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CGRect {
    pub origin: CGPoint,
    pub size: CGSize,
}

pub const kCGColorSpaceSRGB: &[u8] = b"kCGColorSpaceSRGB\0";

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    pub fn CGMainDisplayID() -> CGDirectDisplayID;
    
    pub fn CGGetActiveDisplayList(
        max_displays: u32,
        active_displays: *mut CGDirectDisplayID,
        display_count: *mut u32,
    ) -> CGError;
    
    pub fn CGDisplayCreateImage(display: CGDirectDisplayID) -> CGImageRef;
    
    pub fn CGDisplayBounds(display: CGDirectDisplayID) -> CGRect;
    
    pub fn CGImageRelease(image: CGImageRef);
    
    pub fn CGColorSpaceCreateWithName(name: CFStringRef) -> CGColorSpaceRef;
    
    pub fn CGColorSpaceRelease(space: CGColorSpaceRef);
    
    pub fn CGBitmapContextCreate(
        data: *mut std::ffi::c_void,
        width: usize,
        height: usize,
        bitsPerComponent: usize,
        bytesPerRow: usize,
        space: CGColorSpaceRef,
        bitmapInfo: u32,
    ) -> CGContextRef;
    
    pub fn CGContextDrawImage(c: CGContextRef, rect: CGRect, image: CGImageRef);
    
    pub fn CGContextRelease(c: CGContextRef);
    
    pub fn CGEventCreate(source: *mut std::ffi::c_void) -> CGEventRef;
    
    pub fn CGEventGetLocation(event: CGEventRef) -> CGPoint;
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    pub fn CFRelease(cf: *mut std::ffi::c_void);
}

pub struct MacosBuffer {
    pub pixel_ptr: *mut u8,
    pub data: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

unsafe impl Send for MacosBuffer {}
unsafe impl Sync for MacosBuffer {}

pub struct MacosSharedState {
    pub display_id: u32,
    pub buffers: [Option<MacosBuffer>; 2],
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

unsafe impl Send for MacosSharedState {}
unsafe impl Sync for MacosSharedState {}

pub struct MacosCaptureShared {
    pub state: Mutex<MacosSharedState>,
    pub condvar: Condvar,
}

pub struct MacosCapture {
    pub shared: Arc<MacosCaptureShared>,
    pub worker_thread: Option<std::thread::JoinHandle<()>>,
}

unsafe impl Send for MacosCapture {}
unsafe impl Sync for MacosCapture {}

impl MacosCapture {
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
            anyhow::bail!("MacosCapture: stop requested during wait");
        }
        
        let back_idx = state.back_idx;
        let pixel_ptr = match &state.buffers[back_idx] {
            Some(b) => b.pixel_ptr as *mut std::ffi::c_void,
            None => anyhow::bail!("MacosCapture wait: back buffer was None"),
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

impl Drop for MacosCapture {
    fn drop(&mut self) {
        tracing::info!("MacosCapture: cleaning up resources and joining background thread");
        
        {
            let mut state = self.shared.state.lock().unwrap();
            state.stop_requested = true;
            state.capture_requested = false;
            self.shared.condvar.notify_all();
        }
        
        if let Some(handle) = self.worker_thread.take() {
            let _ = handle.join();
        }
        
        tracing::info!("MacosCapture: resources cleaned up successfully");
    }
}

pub fn init_macos(
    state_arc: Arc<RemoteDesktopState>,
    selected_idx: u8,
    monitor_left: i32,
    monitor_top: i32,
    physical_w: u32,
    physical_h: u32,
) -> Result<MacosCapture> {
    let mut display_ids = [0u32; 32];
    let mut count = 0;
    let display_id = unsafe {
        let err = CGGetActiveDisplayList(32, display_ids.as_mut_ptr(), &mut count);
        if err == 0 && (selected_idx as usize) < count as usize {
            display_ids[selected_idx as usize]
        } else {
            CGMainDisplayID()
        }
    };
    
    let mut buffers: [Option<MacosBuffer>; 2] = [None, None];
    
    for i in 0..2 {
        let size = (physical_w * physical_h * 4) as usize;
        let mut data = vec![0u8; size];
        let pixel_ptr = data.as_mut_ptr();
        
        buffers[i] = Some(MacosBuffer {
            pixel_ptr,
            data,
            width: physical_w,
            height: physical_h,
        });
    }
    
    let shared = Arc::new(MacosCaptureShared {
        state: Mutex::new(MacosSharedState {
            display_id,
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
        macos_worker_thread_loop(shared_clone, state_arc);
    });
    
    Ok(MacosCapture {
        shared,
        worker_thread: Some(worker_thread),
    })
}

fn macos_worker_thread_loop(shared: Arc<MacosCaptureShared>, state_arc: Arc<RemoteDesktopState>) {
    loop {
        let mut state = shared.state.lock().unwrap();
        while !state.capture_requested && !state.stop_requested {
            state = shared.condvar.wait(state).unwrap();
        }
        
        if state.stop_requested {
            break;
        }
        
        let display_id = state.display_id;
        let back_idx = state.back_idx;
        
        let buffer = match &state.buffers[back_idx] {
            Some(b) => b,
            None => {
                state.capture_requested = false;
                shared.condvar.notify_all();
                continue;
            }
        };
        
        let pixel_ptr = buffer.pixel_ptr;
        let monitor_left = state.monitor_left;
        let monitor_top = state.monitor_top;
        let physical_w = state.physical_w;
        let physical_h = state.physical_h;
        
        drop(state);
        
        let result = capture_macos_frame(
            display_id,
            pixel_ptr,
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
    tracing::info!("MacosCapture background thread ended");
}

fn capture_macos_frame(
    display_id: u32,
    pixel_ptr: *mut u8,
    monitor_left: i32,
    monitor_top: i32,
    physical_w: u32,
    physical_h: u32,
    state: &RemoteDesktopState,
) -> Result<()> {
    unsafe {
        // 1. Capture the screen image
        let image = CGDisplayCreateImage(display_id);
        if image.is_null() {
            anyhow::bail!("CGDisplayCreateImage failed");
        }
        
        // 2. Draw into our bitmap context to convert/scale to BGRA
        let color_space = CGColorSpaceCreateWithName(kCGColorSpaceSRGB.as_ptr().cast());
        let context = CGBitmapContextCreate(
            pixel_ptr as *mut _,
            physical_w as usize,
            physical_h as usize,
            8,
            (physical_w * 4) as usize,
            color_space,
            8198, // kCGImageAlphaNoneSkipFirst | kCGBitmapByteOrder32Little (BGRA)
        );
        
        if context.is_null() {
            CGImageRelease(image);
            if !color_space.is_null() {
                CGColorSpaceRelease(color_space);
            }
            anyhow::bail!("CGBitmapContextCreate failed");
        }
        
        let rect = CGRect {
            origin: CGPoint { x: 0.0, y: 0.0 },
            size: CGSize {
                width: physical_w as f64,
                height: physical_h as f64,
            },
        };
        
        CGContextDrawImage(context, rect, image);
        
        // Cleanup context & image resources
        CGContextRelease(context);
        CGImageRelease(image);
        if !color_space.is_null() {
            CGColorSpaceRelease(color_space);
        }
        
        // 3. Premium Dynamic Cursor Blending
        let show_cursor = state.cursor_visible.load(Ordering::Acquire);
        
        let event = CGEventCreate(std::ptr::null_mut());
        if !event.is_null() {
            let cursor_pos = CGEventGetLocation(event);
            CFRelease(event);
            
            // Track cursor coordinates globally in state
            state.cursor_x.store((cursor_pos.x * 65536.0) as u32, Ordering::Release);
            state.cursor_y.store((cursor_pos.y * 65536.0) as u32, Ordering::Release);
            state.cursor_visible.store(true, Ordering::Release);
            
            if show_cursor {
                let cx = cursor_pos.x as i32 - monitor_left;
                let cy = cursor_pos.y as i32 - monitor_top;
                
                // standard 12x20 arrow cursor
                // 1 = black, 2 = white, 0 = transparent
                const CURSOR_MASK: [[u8; 12]; 20] = [
                    [1,1,0,0,0,0,0,0,0,0,0,0],
                    [1,2,1,0,0,0,0,0,0,0,0,0],
                    [1,2,2,1,0,0,0,0,0,0,0,0],
                    [1,2,2,2,1,0,0,0,0,0,0,0],
                    [1,2,2,2,2,1,0,0,0,0,0,0],
                    [1,2,2,2,2,2,1,0,0,0,0,0],
                    [1,2,2,2,2,2,2,1,0,0,0,0],
                    [1,2,2,2,2,2,2,2,1,0,0,0],
                    [1,2,2,2,2,2,2,2,2,1,0,0],
                    [1,2,2,2,2,2,2,2,2,2,1,0],
                    [1,2,2,2,2,2,1,1,1,1,1,1],
                    [1,2,2,1,2,2,1,0,0,0,0,0],
                    [1,2,1,0,1,2,2,1,0,0,0,0],
                    [1,1,0,0,1,2,2,1,0,0,0,0],
                    [0,0,0,0,0,1,2,2,1,0,0,0],
                    [0,0,0,0,0,1,2,2,1,0,0,0],
                    [0,0,0,0,0,0,1,2,2,1,0,0],
                    [0,0,0,0,0,0,1,2,2,1,0,0],
                    [0,0,0,0,0,0,0,1,1,0,0,0],
                    [0,0,0,0,0,0,0,0,0,0,0,0],
                ];
                
                let bgra_buffer = std::slice::from_raw_parts_mut(pixel_ptr, (physical_w * physical_h * 4) as usize);
                
                for y in 0..20 {
                    let dest_y = cy + y;
                    if dest_y < 0 || dest_y >= physical_h as i32 {
                        continue;
                    }
                    for x in 0..12 {
                        let dest_x = cx + x;
                        if dest_x < 0 || dest_x >= physical_w as i32 {
                            continue;
                        }
                        
                        let color_type = CURSOR_MASK[y as usize][x as usize];
                        if color_type > 0 {
                            let dest_offset = ((dest_y * physical_w as i32 + dest_x) * 4) as usize;
                            if color_type == 1 {
                                bgra_buffer[dest_offset] = 0;     // B
                                bgra_buffer[dest_offset + 1] = 0; // G
                                bgra_buffer[dest_offset + 2] = 0; // R
                            } else {
                                bgra_buffer[dest_offset] = 255;     // B
                                bgra_buffer[dest_offset + 1] = 255; // G
                                bgra_buffer[dest_offset + 2] = 255; // R
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

pub fn enumerate_monitors() -> Result<Vec<shared::models::remotedesktop::MonitorInfo>> {
    let mut display_ids = [0u32; 32];
    let mut count = 0;
    unsafe {
        let err = CGGetActiveDisplayList(32, display_ids.as_mut_ptr(), &mut count);
        if err != 0 {
            anyhow::bail!("CGGetActiveDisplayList failed: {}", err);
        }
    }
    
    let mut monitors = Vec::new();
    let main_id = unsafe { CGMainDisplayID() };
    
    for i in 0..count as usize {
        let id = display_ids[i];
        let bounds = unsafe { CGDisplayBounds(id) };
        let name = format!("Mac Monitor #{} (ID: {})", i, id);
        
        monitors.push(shared::models::remotedesktop::MonitorInfo {
            id: i as u8,
            name,
            left: bounds.origin.x as i32,
            top: bounds.origin.y as i32,
            width: bounds.size.width as u16,
            height: bounds.size.height as u16,
            is_primary: id == main_id,
        });
    }
    
    Ok(monitors)
}
