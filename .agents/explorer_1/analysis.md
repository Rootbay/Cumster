# Virtual Desktop Window Lookup and Capture Loop Analysis

## Executive Summary
This report analyzes the virtual desktop window lookup, creation, and GDI capture loop in Cumster. We investigate the implementation across `client/src/plugins/avnc/window.rs`, `desktop.rs`, `session.rs`, and `client/src/plugins/remotedesktop/windows/capture.rs`. 

Our findings identify a critical gap in desktop thread synchronization for the GDI capture worker thread, along with false-positive successes in `BitBlt` copying blank/black pixels under background desktops. We present a precise, robust strategy to standardize `BitBlt` capture via `GetWindowDC` as the primary capture routine, switch worker threads to the target window's virtual desktop, and implement `PrintWindow` as a secondary fallback to guarantee 30+ FPS streaming and avoid black screens.

---

## 1. Architectural & Implementation Analysis

### A. Virtual Desktop Management (`desktop.rs`)
The `VirtualDesktop` struct handles Win32 virtual desktops for application isolation:
* **Creation**: Calls `CreateDesktopW` with `DESKTOP_ALL_ACCESS` permission flags.
* **Thread Desktop Swapping**: `switch_thread()` calls `SetThreadDesktop(self.hdesk)` to attach the calling thread to the newly created virtual desktop.
* **Cleanup & Drop**: The `Drop` implementation safely calls `SetThreadDesktop` to restore the thread to the original desktop and invokes `CloseDesktop` to release OS resources.

### B. Window Lookup (`window.rs` & `session.rs`)
* **Process Spawning**: `spawn_isolated_app` (in `mod.rs`) spawns target applications (browsers, Discord, etc.) inside the virtual desktop with parent process spoofing (pretending to be `explorer.exe`) and command-line spoofing.
* **Lookup**: `find_avnc_window` runs `EnumWindows` on a thread that has swapped its desktop context to the virtual desktop. This is critical because `EnumWindows` only enumerates windows residing on the calling thread's active desktop.
* **Matching**: It filters top-level windows based on visibility, size (>100x100 pixels), and PID ancestor-descendant matching (using dynamic system calls to `NtQuerySystemInformation` to build a process descendant tree).

### C. Capture Routine (`capture.rs` & `mod.rs`)
* The remote desktop plugin spawns a capture loop thread, initializes GDI capture (`init_gdi`), and spawns an asynchronous GDI worker thread `gdi_worker_thread_loop`.
* Inside `capture_gdi_frame`, when `is_window_capture` is enabled:
  ```rust
  if BitBlt(hdc_mem, 0, 0, physical_w as i32, physical_h as i32, hdc_screen, src_x, src_y, SRCCOPY).is_err() {
      // PrintWindow fallback
  }
  ```
  If `BitBlt` fails, it falls back to `PrintWindow(hwnd, hdc_mem, 2)` (using `PW_RENDERFULLCONTENT`).

---

## 2. Identified Root Causes of Black Screens & 0 FPS Streaming Failures

During our read-only investigation, we identified the following critical vulnerabilities:

### Critical Vulnerability 1: GDI Worker Thread Desktop Mismatch (Primary Cause)
* **Observation**: `AvncSession::establish` switches the parent capture thread to the virtual desktop. However, `init_gdi` spawns a *new* worker thread `gdi_worker_thread_loop` via `std::thread::spawn`.
* **Issue**: In Windows, GDI and User handles (`HWND`, `HDC`) are tied to specific desktops. New threads inherit the default desktop of the parent process, not the virtual desktop. Because the background GDI capture worker thread never calls `SetThreadDesktop` to switch to the virtual desktop, any GDI operations (such as `BitBlt` or `PrintWindow`) on the target window's `HDC` fail silently or return completely empty (black/zeroed) frames.

### Critical Vulnerability 2: `BitBlt` False-Positive Success on Empty Frames
* **Observation**: `capture_gdi_frame` only triggers the `PrintWindow` fallback if `BitBlt` returns an `Err`.
* **Issue**: Under Win32 GDI, `BitBlt` from `GetWindowDC` returns success (`Ok(())` / `TRUE`) even if it copies empty, black, or transparent pixels (e.g., when DWM composition is suspended on a background virtual desktop, or before the window has completed its first software render paint). Because `BitBlt` reports success, the `PrintWindow` fallback is never triggered, trapping the streaming pipeline in a 0 FPS/black screen loop.

### Critical Vulnerability 3: DWM Composition Suspending under Inactive Desktops
* **Observation**: When a virtual desktop is in the background (not active on the physical monitor), DWM stops composing hardware-accelerated windows.
* **Issue**: If hardware acceleration remains active on the target window, both `BitBlt` and `PrintWindow` will capture black frames.
* **Resolution**: The project correctly mitigates this by passing command-line parameters (like `--disable-gpu`) or writing browser profiles to disable hardware acceleration. Software-rasterized windows draw to GDI backing stores, making them captureable by `BitBlt` even in the background, provided the thread is on the correct desktop.

---

## 3. Precise Stabilization & Optimization Strategy

To resolve the identified vulnerabilities and achieve robust, 30+ FPS capture on background virtual desktops, we propose the following four-stage strategy:

### Stage 1: Asynchronous Worker Thread Desktop Synchronization
Ensure the background capture thread is joined to the target window's desktop. This can be resolved dynamically inside the worker thread by retrieving the thread ID and desktop associated with the target window.

**Proposed Change in `gdi_worker_thread_loop` (`capture.rs`):**
```rust
fn gdi_worker_thread_loop(shared: Arc<GdiCaptureShared>, state_arc: Arc<RemoteDesktopState>) {
    // 1. Resolve target window
    let hwnd = {
        let state = shared.state.lock().unwrap();
        state.hwnd
    };

    // 2. Synchronize thread desktop context to the target window's desktop
    let thread_id = unsafe { windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId(hwnd, None) };
    if thread_id != 0 {
        if let Ok(hdesk) = unsafe { windows::Win32::System::StationsAndDesktops::GetThreadDesktop(thread_id) } {
            if let Err(e) = unsafe { windows::Win32::System::StationsAndDesktops::SetThreadDesktop(hdesk) } {
                tracing::error!("GdiCapture worker: SetThreadDesktop failed: {}", e);
            } else {
                tracing::info!("GdiCapture worker: Switched thread desktop successfully to target window's desktop");
            }
        }
    }

    // 3. Continue with the standard frame capture loop...
    loop {
        // ...
```

---

### Stage 2: Standardize `BitBlt` as the Primary Capture Method
With desktop synchronization active, software-rendered window surfaces can be blitted directly and efficiently. `BitBlt` from `GetWindowDC` must remain the primary capture routine as it is highly optimized, avoids DWM rendering overhead, and operates at minimal CPU cost compared to `PrintWindow`.

---

### Stage 3: Reserving `PrintWindow` as a Secondary Fallback
`PrintWindow` should be reserved strictly as a secondary fallback. It must be triggered under two conditions:
1. `BitBlt` returns an error (e.g. invalid DC or handle error).
2. `BitBlt` succeeds but produces a blank/black frame (all zero pixels), indicating DWM or GDI backing store composition issues.

Using `PrintWindow` with `nFlags = 2` (`PW_RENDERFULLCONTENT`) forces the target window to redraw its backing store into our memory DC.

---

### Stage 4: Blank-Frame Detection and Fallback Trigger
To detect false-positive `BitBlt` successes on empty/black screens, we can implement a fast blank-frame detection routine. 

**Implementation Details:**
1. Pass the back buffer's `pixel_ptr` down into `capture_gdi_frame`.
2. After a successful `BitBlt`, check if the frame is completely empty (all pixels are 0x00000000 or 0xFF000000). To avoid performance overhead, we can inspect a fast stride-based sample of pixels, or check the first and last blocks of the buffer.
3. If the frame is blank, immediately fall back to `PrintWindow(hwnd, hdc_mem, 2)`.

**Proposed Code Structure in `capture.rs`:**
```rust
pub fn capture_gdi_frame(
    hwnd: windows::Win32::Foundation::HWND,
    hdc_screen: windows::Win32::Graphics::Gdi::HDC,
    hdc_mem: windows::Win32::Graphics::Gdi::HDC,
    pixel_ptr: *mut std::ffi::c_void, // Add pixel pointer to check memory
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
        let mut blit_successful = false;
        
        if is_window_capture {
            // Attempt primary high-performance BitBlt
            if BitBlt(
                hdc_mem,
                0,
                0,
                physical_w as i32,
                physical_h as i32,
                hdc_screen,
                src_x,
                src_y,
                SRCCOPY,
            ).is_ok() {
                // Verify the buffer is not completely empty (blank frame detection)
                if !pixel_ptr.is_null() {
                    let total_bytes = (physical_w * physical_h * 4) as usize;
                    let pixels = std::slice::from_raw_parts(pixel_ptr as *const u32, total_bytes / 4);
                    
                    // Fast sample check: if top-left, center, and bottom-right are all zero, perform full/stride scan
                    if pixels[0] == 0 && pixels[pixels.len() / 2] == 0 && pixels[pixels.len() - 1] == 0 {
                        // Check if the entire frame is indeed blank
                        let is_blank = pixels.iter().all(|&p| p == 0 || p == 0xFF000000);
                        if !is_blank {
                            blit_successful = true;
                        }
                    } else {
                        blit_successful = true;
                    }
                } else {
                    blit_successful = true;
                }
            }

            // If BitBlt failed or returned a blank frame, trigger secondary PrintWindow fallback
            if !blit_successful {
                #[link(name = "user32")]
                unsafe extern "system" {
                    fn PrintWindow(
                        hwnd: windows::Win32::Foundation::HWND,
                        hdcBlt: windows::Win32::Graphics::Gdi::HDC,
                        nFlags: u32,
                    ) -> windows::Win32::Foundation::BOOL;
                }
                
                // PW_RENDERFULLCONTENT = 2 forces full redraw (direct software compositing)
                if !PrintWindow(hwnd, hdc_mem, 2).as_bool() {
                    tracing::warn!("PrintWindow fallback failed on target window capture");
                } else {
                    tracing::info!("Successfully used PrintWindow fallback for background virtual desktop window");
                }
            }
        } else {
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
        
        // ... (Cursor Drawing Logic)
    }
    Ok(())
}
```

---

## 4. Verification and Testing Methodology

To verify that these changes successfully prevent black screens and stabilize the capture loop:
1. **Desktop Thread Verification**: Compile the binary, connect to the server, and spawn an isolated application (aVNC session). Verify in the logs that the background thread successfully prints `"GdiCapture worker: Switched thread desktop successfully to target window's desktop"`.
2. **Background Capture Integrity**: Minimize the application or switch virtual desktops so that it is in the background. Verify that the stream remains active and responsive at 30 FPS without black screens.
3. **Blank-Frame Recovery**: Artificially inject a mock blank frame into `BitBlt` and confirm in logs that the print output `"Successfully used PrintWindow fallback..."` is printed, verifying recovery logic.
