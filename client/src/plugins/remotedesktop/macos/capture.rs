#![cfg(target_os = "macos")]

use anyhow::Result;
use std::sync::{Arc, Mutex, Condvar};
use std::sync::atomic::Ordering;
use crate::plugins::remotedesktop::RemoteDesktopState;
use screencapturekit::prelude::*;
use screencapturekit::cv::{CVPixelBufferLockFlags};

pub type CGDirectDisplayID = u32;
pub type CGError = i32;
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

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    pub fn CGMainDisplayID() -> CGDirectDisplayID;
    
    pub fn CGGetActiveDisplayList(
        max_displays: u32,
        active_displays: *mut CGDirectDisplayID,
        display_count: *mut u32,
    ) -> CGError;
    
    pub fn CGDisplayBounds(display: CGDirectDisplayID) -> CGRect;
    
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
    pub stream: Option<SCStream>,
}

unsafe impl Send for MacosCapture {}
unsafe impl Sync for MacosCapture {}

struct SCKitOutputHandler {
    shared: Arc<MacosCaptureShared>,
    state_arc: Arc<RemoteDesktopState>,
}

impl SCStreamOutputTrait for SCKitOutputHandler {
    fn did_output_sample_buffer(&self, sample: CMSampleBuffer, of_type: SCStreamOutputType) {
        if of_type != SCStreamOutputType::Screen {
            return;
        }

        let mut state = self.shared.state.lock().unwrap();
        if state.stop_requested {
            return;
        }

        if state.capture_requested {
            if let Some(pixel_buffer) = sample.image_buffer() {
                if let Ok(guard) = pixel_buffer.lock(CVPixelBufferLockFlags::READ_ONLY) {
                    let back_idx = state.back_idx;
                    if let Some(buffer) = &mut state.buffers[back_idx] {
                        let src = guard.as_slice();
                        let dest = &mut buffer.data;
                        let row_len = (state.physical_w * 4) as usize;
                        let bytes_per_row = guard.bytes_per_row() as usize;

                        for r in 0..state.physical_h as usize {
                            let src_offset = r * bytes_per_row;
                            let dest_offset = r * row_len;
                            if src_offset + row_len <= src.len() && dest_offset + row_len <= dest.len() {
                                dest[dest_offset..dest_offset + row_len].copy_from_slice(&src[src_offset..src_offset + row_len]);
                            }
                        }

                        // Premium Dynamic Cursor Blending
                        let show_cursor = self.state_arc.cursor_visible.load(Ordering::Acquire);
                        let event = unsafe { CGEventCreate(std::ptr::null_mut()) };
                        if !event.is_null() {
                            let cursor_pos = unsafe { CGEventGetLocation(event) };
                            unsafe { CFRelease(event) };

                            self.state_arc.cursor_x.store((cursor_pos.x * 65536.0) as u32, Ordering::Release);
                            self.state_arc.cursor_y.store((cursor_pos.y * 65536.0) as u32, Ordering::Release);
                            self.state_arc.cursor_visible.store(true, Ordering::Release);

                            if show_cursor {
                                let cx = cursor_pos.x as i32 - state.monitor_left;
                                let cy = cursor_pos.y as i32 - state.monitor_top;

                                // standard 12x20 arrow cursor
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

                                for y in 0..20 {
                                    let dest_y = cy + y;
                                    if dest_y < 0 || dest_y >= state.physical_h as i32 {
                                        continue;
                                    }
                                    for x in 0..12 {
                                        let dest_x = cx + x;
                                        if dest_x < 0 || dest_x >= state.physical_w as i32 {
                                            continue;
                                        }

                                        let color_type = CURSOR_MASK[y as usize][x as usize];
                                        if color_type > 0 {
                                            let dest_offset = ((dest_y * state.physical_w as i32 + dest_x) * 4) as usize;
                                            if color_type == 1 {
                                                dest[dest_offset] = 0;     // B
                                                dest[dest_offset + 1] = 0; // G
                                                dest[dest_offset + 2] = 0; // R
                                            } else {
                                                dest[dest_offset] = 255;     // B
                                                dest[dest_offset + 1] = 255; // G
                                                dest[dest_offset + 2] = 255; // R
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        state.frame_ready = true;
                        state.capture_requested = false;
                        self.shared.condvar.notify_all();
                    }
                }
            }
        }
    }
}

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
        tracing::info!("MacosCapture: cleaning up resources and stopping stream");
        
        {
            let mut state = self.shared.state.lock().unwrap();
            state.stop_requested = true;
            state.capture_requested = false;
            self.shared.condvar.notify_all();
        }
        
        if let Some(mut s) = self.stream.take() {
            let _ = s.stop_capture();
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
    
    // Set up ScreenCaptureKit Stream
    let content = SCShareableContent::get().map_err(|e| anyhow::anyhow!("SCShareableContent::get failed: {:?}", e))?;
    let displays = content.displays();
    let display = displays.iter().find(|d| d.display_id() == display_id)
        .or_else(|| displays.first())
        .ok_or_else(|| anyhow::anyhow!("No displays found for ScreenCaptureKit"))?;

    let filter = SCContentFilter::create()
        .with_display(display)
        .build();

    let config = SCStreamConfiguration::new()
        .with_width(physical_w)
        .with_height(physical_h)
        .with_pixel_format(PixelFormat::BGRA)
        .with_captures_audio(false);

    let mut stream = SCStream::new(&filter, &config);
    let handler = SCKitOutputHandler {
        shared: shared.clone(),
        state_arc: state_arc.clone(),
    };
    
    stream.add_output_handler(handler, SCStreamOutputType::Screen);
    stream.start_capture().map_err(|e| anyhow::anyhow!("start_capture failed: {:?}", e))?;
    
    Ok(MacosCapture {
        shared,
        stream: Some(stream),
    })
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
