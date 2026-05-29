pub mod scale;
pub mod utils;
pub mod backend;

use scale::nearest_neighbor_scale;
use backend::CaptureBackend;
use utils::{COMGuard, quality_to_bitrate, get_screen_dimensions, get_gdi_monitor_rects};

use anyhow::Result;
use shared::models::remotedesktop::RemoteDesktopResponse;
use shared::protocol::response::{ClientResponse, ResponseStatus};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use tokio::sync::mpsc;

#[cfg(windows)]
use windows::Win32::Media::{timeBeginPeriod, timeEndPeriod};
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorInfo, DrawIconEx, CURSORINFO, CURSOR_SHOWING, DI_NORMAL, GetDesktopWindow,
};
use super::RemoteDesktopState;
use super::yuv::Yuv420Planes;
use crate::plugins::avnc;

#[cfg(windows)]
use super::mf_encoder::MfEncoder;

pub fn capture_loop(
    state: Arc<RemoteDesktopState>,
    tx: mpsc::Sender<ClientResponse>,
    monitor_index: u8,
    action_width: u32,
    action_height: u32,
    app_path: Option<String>,
    window_title: Option<String>,
) -> Result<()> {
    let is_avnc = app_path.is_some() || window_title.is_some();

    #[cfg(windows)]
    unsafe {
        let _ = timeBeginPeriod(1);
    }

    #[cfg(windows)]
    let mut avnc_desktop: Option<avnc::VirtualDesktop> = None;
    
    #[cfg(windows)]
    if is_avnc {
        let ts = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or(std::time::Duration::from_secs(0)).as_nanos();
        let desktop_name = format!("avnc_{}", ts);
        if let Ok(desktop) = avnc::VirtualDesktop::create(&desktop_name) {
            if let Ok(_) = desktop.switch_thread() {
                avnc_desktop = Some(desktop);
            } else {
                tracing::error!("aVNC: Failed to switch thread to virtual desktop!");
            }
        } else {
            tracing::error!("aVNC: Failed to create virtual desktop!");
        }
    }

    #[cfg(windows)]
    let _com_guard = COMGuard::new();

    #[cfg(windows)]
    let mut job_guard = avnc::JobGuard {
        handle: None,
        terminate_on_drop: true,
    };
    #[cfg(windows)]
    if is_avnc {
        unsafe {
            if let Ok(job) = windows::Win32::System::JobObjects::CreateJobObjectW(None, None) {
                job_guard.handle = Some(job);
            }
        }
    }

    let mut target_pid: Option<u32> = None;
    let mut avnc_profile_dir: Option<std::path::PathBuf> = None;

    #[cfg(windows)]
    if let Some(ref raw_path) = app_path
        && !raw_path.trim().is_empty() {
            let desktop_name_opt = avnc_desktop.as_ref().map(|d| d.name.as_str());
            match avnc::spawn_isolated_app(raw_path, &mut job_guard, desktop_name_opt) {
                Ok((pid, profile_dir)) => {
                    target_pid = Some(pid);
                    avnc_profile_dir = Some(profile_dir);
                }
                Err(e) => {
                    tracing::error!("aVNC: Failed to spawn '{}': {}", raw_path, e);
                }
            }
        }

    let mut target_hwnd: Option<windows::Win32::Foundation::HWND> = None;
    let _sys = sysinfo::System::new();
    let _target_exe: Option<String> = None;

    #[cfg(windows)]
    if is_avnc {
        // Wait for the window to spawn and find it on the virtual desktop
        for _ in 0..100 {
            if let Some(hwnd) = avnc::find_avnc_window(target_pid) {
                target_hwnd = Some(hwnd);
                state.target_hwnd.store(hwnd.0 as usize, Ordering::Release);
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        if target_hwnd.is_none() {
            tracing::error!("aVNC: Could not find application window on virtual desktop");
            anyhow::bail!("aVNC window not found");
        }
    }

    let mut selected_idx = monitor_index;
    let mut physical_w_i32 = 0;
    let mut physical_h_i32 = 0;

    if !is_avnc {
        let mut populated_state = false;
        if let Ok(monitors) = crate::plugins::dxgi_capture::enumerate_monitors() {
            let selected_monitor = monitors.iter().find(|m| m.id == monitor_index);
            if selected_monitor.is_none() && !monitors.is_empty() {
                tracing::warn!("Selected monitor #{} not found, defaulting to monitor #0", monitor_index);
                selected_idx = 0;
            }
            if let Some(m) = monitors.iter().find(|m| m.id == selected_idx) {
                physical_w_i32 = i32::from(m.width);
                physical_h_i32 = i32::from(m.height);
                state.monitor_left.store(m.left, Ordering::Relaxed);
                state.monitor_top.store(m.top, Ordering::Relaxed);
                state.monitor_width.store(i32::from(m.width), Ordering::Relaxed);
                state.monitor_height.store(i32::from(m.height), Ordering::Relaxed);
                populated_state = true;
            }
        }
        if !populated_state {
            let rects = get_gdi_monitor_rects();
            let safe_idx = if (selected_idx as usize) < rects.len() { selected_idx as usize } else { 0 };
            if let Some(rect) = rects.get(safe_idx) {
                physical_w_i32 = rect.width;
                physical_h_i32 = rect.height;
                state.monitor_left.store(rect.left, Ordering::Relaxed);
                state.monitor_top.store(rect.top, Ordering::Relaxed);
                state.monitor_width.store(rect.width, Ordering::Relaxed);
                state.monitor_height.store(rect.height, Ordering::Relaxed);
            }
        }
    }

    if physical_w_i32 == 0 || physical_h_i32 == 0 {
        let (vw, vh) = get_screen_dimensions();
        physical_w_i32 = vw;
        physical_h_i32 = vh;
    }

    let mut physical_w = (physical_w_i32 as u32) & !1;
    let mut physical_h = (physical_h_i32 as u32) & !1;

    let mut screen_w = action_width as i32;
    let mut screen_h = action_height as i32;

    if screen_w == 0 || screen_h == 0 {
        screen_w = physical_w as i32;
        screen_h = physical_h as i32;
    }
    screen_w &= !1;
    screen_h &= !1;

    #[cfg(windows)]
    let mut capture_backend = {
        use windows::Win32::Graphics::Gdi::{
            BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection,
            DIB_RGB_COLORS, DeleteDC, GetDC, RGBQUAD, SelectObject,
        };

        let force_gdi = is_avnc;
        let dxgi_opt = if force_gdi {
            None
        } else {
            match crate::plugins::dxgi_capture::DxgiCapture::try_new(selected_idx, screen_w as u32, screen_h as u32) {
                Ok(dxgi) => Some(dxgi),
                Err(e) => {
                    tracing::warn!("DXGI unavailable ({}), falling back to GDI capture", e);
                    None
                }
            }
        };

        if let Some(dxgi) = dxgi_opt {
            physical_w = dxgi.width() & !1;
            physical_h = dxgi.height() & !1;
            screen_w = dxgi.width() as i32;
            screen_h = dxgi.height() as i32;
            state.monitor_left.store(dxgi.left, Ordering::Relaxed);
            state.monitor_top.store(dxgi.top, Ordering::Relaxed);
            state.monitor_width.store(dxgi.physical_width() as i32, Ordering::Relaxed);
            state.monitor_height.store(dxgi.physical_height() as i32, Ordering::Relaxed);
            tracing::info!(
                "Using DXGI Desktop Duplication capture (GPU-accelerated), target dimensions: {}x{}",
                screen_w,
                screen_h
            );
            CaptureBackend::Dxgi(dxgi)
        } else {
            let mut monitor_left = 0;
            let mut monitor_top = 0;
            let mut local_physical_w = physical_w;
            let mut local_physical_h = physical_h;

            if is_avnc {
                let hwnd = target_hwnd.ok_or_else(|| anyhow::anyhow!("aVNC target HWND not specified"))?;
                let mut rect = windows::Win32::Foundation::RECT::default();
                unsafe {
                    let _ = windows::Win32::UI::WindowsAndMessaging::GetWindowRect(hwnd, &mut rect);
                }
                local_physical_w = ((rect.right - rect.left) as u32) & !1;
                local_physical_h = ((rect.bottom - rect.top) as u32) & !1;
                tracing::info!("aVNC GDI: Initial target window rect: {:?}, size: {}x{}", rect, local_physical_w, local_physical_h);
            } else {
                let rects = get_gdi_monitor_rects();
                if let Some(&rect) = rects.get(selected_idx as usize) {
                    monitor_left = rect.left;
                    monitor_top = rect.top;
                    local_physical_w = (rect.width as u32) & !1;
                    local_physical_h = (rect.height as u32) & !1;
                } else if !rects.is_empty() {
                    let rect = rects[0];
                    monitor_left = rect.left;
                    monitor_top = rect.top;
                    local_physical_w = (rect.width as u32) & !1;
                    local_physical_h = (rect.height as u32) & !1;
                }
            }

            physical_w = local_physical_w;
            physical_h = local_physical_h;

            unsafe {
                let target_hwnd_capture = if is_avnc { target_hwnd.ok_or_else(|| anyhow::anyhow!("aVNC target HWND not specified"))? } else { GetDesktopWindow() };
                let hdc_screen = if is_avnc {
                    windows::Win32::Graphics::Gdi::GetWindowDC(target_hwnd_capture)
                } else {
                    GetDC(target_hwnd_capture)
                };
                if hdc_screen.is_invalid() {
                    anyhow::bail!("GetDC/GetWindowDC failed");
                }
                let hdc_mem = CreateCompatibleDC(hdc_screen);
                if hdc_mem.is_invalid() {
                    windows::Win32::Graphics::Gdi::ReleaseDC(target_hwnd_capture, hdc_screen);
                    anyhow::bail!("CreateCompatibleDC failed");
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
                        windows::Win32::Graphics::Gdi::ReleaseDC(target_hwnd_capture, hdc_screen);
                        anyhow::bail!("CreateDIBSection failed");
                    }
                };
                let old_bm = SelectObject(hdc_mem, hbm);
                CaptureBackend::Gdi {
                    hwnd: target_hwnd_capture,
                    hdc_screen,
                    hdc_mem,
                    hbm,
                    old_bm,
                    pixel_ptr,
                    monitor_left,
                    monitor_top,
                }
            }
        }
    };

    let initial_quality = state.quality.load(Ordering::Acquire);
    let initial_fps = f32::from(state.fps.load(Ordering::Acquire));
    let initial_bitrate = quality_to_bitrate(initial_quality, screen_w, screen_h);

    #[cfg(windows)]
    let mut encoder = MfEncoder::try_new(
        screen_w as u32,
        screen_h as u32,
        initial_fps as u32,
        initial_bitrate,
    )?;

    #[cfg(not(windows))]
    let mut encoder = {
        let threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .min(8) as u16;
        let config = openh264::encoder::EncoderConfig::new()
            .set_bitrate_bps(initial_bitrate)
            .max_frame_rate(initial_fps)
            .rate_control_mode(openh264::encoder::RateControlMode::Timestamp)
            .usage_type(openh264::encoder::UsageType::ScreenContentRealTime)
            .enable_skip_frame(true)
            .set_multiple_thread_idc(threads);
        let api = openh264::OpenH264API::from_source();
        openh264::encoder::Encoder::with_api_config(api, config)?
    };

    let start_time = std::time::Instant::now();
    let mut frame_count: u64 = 0;
    let mut last_quality = initial_quality;
    let mut last_effective_fps = initial_fps as u8;

    let use_dxgi = matches!(capture_backend, CaptureBackend::Dxgi(_));

    let mut physical_pixel_count = (physical_w * physical_h) as usize;
    let mut needs_scaling = (physical_w as i32 != screen_w) || (physical_h as i32 != screen_h);
    let mut scaled_bgra_buffer = if !use_dxgi && needs_scaling {
        vec![0u8; (screen_w * screen_h * 4) as usize]
    } else {
        Vec::new()
    };

    let mut yuv_planes = Yuv420Planes::new(screen_w as usize, screen_h as usize);
    let mut last_encode_time = std::time::Instant::now();
    let mut consecutive_dxgi_errors = 0;

    while state.capturing.load(Ordering::Acquire) {
        let frame_start = std::time::Instant::now();
        let force_keyframe = state.keyframe_requested.swap(false, Ordering::AcqRel);

        let current_user_quality = state.quality.load(Ordering::Acquire);
        let current_user_fps = state.fps.load(Ordering::Acquire);

        let effective_fps = u64::from(current_user_fps);
        let frame_interval = std::time::Duration::from_micros(1_000_000 / effective_fps.max(1));

        let effective_quality = current_user_quality;
        let current_effective_fps = current_user_fps;
        if effective_quality != last_quality || current_effective_fps != last_effective_fps {
            let new_bitrate = quality_to_bitrate(effective_quality, screen_w, screen_h);
            #[cfg(windows)]
            {
                let _ = encoder.set_bitrate(new_bitrate);
            }
            #[cfg(not(windows))]
            unsafe {
                let raw = encoder.raw_api();
                let mut bitrate_val: i32 = new_bitrate as i32;
                let _ = raw.set_option(8, std::ptr::addr_of_mut!(bitrate_val).cast());
                let mut fps_val: f32 = f32::from(current_effective_fps);
                let _ = raw.set_option(6, std::ptr::addr_of_mut!(fps_val).cast());
            }
            last_quality = effective_quality;
            last_effective_fps = current_effective_fps;
        }

        // aVNC check window validity and handle visibility/position tracking
        #[cfg(windows)]
        if is_avnc {
            let hwnd = target_hwnd.ok_or_else(|| anyhow::anyhow!("aVNC target HWND not specified"))?;
            
            unsafe {
                use windows::Win32::UI::WindowsAndMessaging::{IsIconic, ShowWindow, SW_SHOWNOACTIVATE, IsWindow};
                if !IsWindow(hwnd).as_bool() {
                    tracing::info!("aVNC: Target window was closed. Ending capture loop.");
                    break;
                }
                
                if frame_count.is_multiple_of(10) && IsIconic(hwnd).as_bool() {
                    let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                }

                // We no longer need to enforce isolation since it's on a virtual desktop
            }

            // Handle window resize dynamically
            let mut rect = windows::Win32::Foundation::RECT::default();
            unsafe {
                let _ = windows::Win32::UI::WindowsAndMessaging::GetWindowRect(hwnd, &mut rect);
            }
            let curr_w = ((rect.right - rect.left) as u32) & !1;
            let curr_h = ((rect.bottom - rect.top) as u32) & !1;
            if curr_w >= 16 && curr_h >= 16 && (curr_w != physical_w || curr_h != physical_h) {
                tracing::info!("aVNC: Window resized from {}x{} to {}x{}. Recreating DIB section.", physical_w, physical_h, curr_w, curr_h);
                use windows::Win32::Graphics::Gdi::{SelectObject, DeleteObject, CreateDIBSection, DIB_RGB_COLORS, BITMAPINFO, BITMAPINFOHEADER, RGBQUAD, BI_RGB};
                let mut success = true;
                if let CaptureBackend::Gdi { hdc_mem, hbm, old_bm, pixel_ptr, hdc_screen, .. } = &mut capture_backend {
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
                            *hdc_screen,
                            &bmi,
                            DIB_RGB_COLORS,
                            &mut new_pixel_ptr,
                            windows::Win32::Foundation::HANDLE::default(),
                            0,
                        ) {
                            Ok(new_hbm) if !new_hbm.is_invalid() && !new_pixel_ptr.is_null() => {
                                SelectObject(*hdc_mem, *old_bm);
                                let _ = DeleteObject(*hbm);
                                
                                *hbm = new_hbm;
                                *pixel_ptr = new_pixel_ptr;
                                *old_bm = SelectObject(*hdc_mem, *hbm);
                            }
                            err => {
                                tracing::error!("aVNC: Recreating DIB section failed: {:?}", err);
                                success = false;
                            }
                        }
                    }
                }
                if success {
                    physical_w = curr_w;
                    physical_h = curr_h;
                    physical_pixel_count = (physical_w * physical_h) as usize;
                    needs_scaling = (physical_w as i32 != screen_w) || (physical_h as i32 != screen_h);
                    if needs_scaling {
                        scaled_bgra_buffer = vec![0u8; (screen_w * screen_h * 4) as usize];
                    }
                } else {
                    continue;
                }
            }
          }

          yuv_planes.is_nv12 = false;
          let mut is_nv12 = false;
          let capture_start = std::time::Instant::now();

          #[cfg(windows)]
          {
              let timeout_ms = if frame_count == 0 { 1000 } else { 16 };
              let force_encode = force_keyframe
                  || frame_count == 0
                  || frame_start.duration_since(last_encode_time).as_secs() >= 2;

              match &mut capture_backend {
                  CaptureBackend::Dxgi(dxgi) => {
                      match dxgi.capture_frame(&mut yuv_planes, timeout_ms, encoder.prefers_nv12()) {
                          Ok(true) => {
                              is_nv12 = encoder.prefers_nv12();
                              consecutive_dxgi_errors = 0;
                          }
                          Ok(false) => {
                              consecutive_dxgi_errors = 0;
                              if !force_encode && frame_count > 0 {
                                  let elapsed = frame_start.elapsed();
                                  if elapsed < frame_interval {
                                      std::thread::sleep(frame_interval - elapsed);
                                  }
                                  continue;
                              }
                          }
                          Err(e) => {
                              tracing::error!("DXGI capture error: {}", e);
                              consecutive_dxgi_errors += 1;

                              if consecutive_dxgi_errors >= 5 {
                                  tracing::warn!("DXGI capture failed consecutively 5 times. Transitioning to GDI fallback...");
                                  unsafe {
                                      use windows::Win32::Graphics::Gdi::{
                                          BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection,
                                          DIB_RGB_COLORS, DeleteDC, GetDC, RGBQUAD, ReleaseDC, SelectObject,
                                      };
                                      
                                      let target_hwnd_capture = if is_avnc { target_hwnd.ok_or_else(|| anyhow::anyhow!("aVNC target HWND not specified"))? } else { GetDesktopWindow() };
                                      let hdc_screen = if is_avnc {
                                          windows::Win32::Graphics::Gdi::GetWindowDC(target_hwnd_capture)
                                      } else {
                                          GetDC(target_hwnd_capture)
                                      };
                                      if !hdc_screen.is_invalid() {
                                          let hdc_mem = CreateCompatibleDC(hdc_screen);
                                          if !hdc_mem.is_invalid() {
                                              let mut monitor_left = 0;
                                              let mut monitor_top = 0;
                                              let mut local_physical_w = physical_w;
                                              let mut local_physical_h = physical_h;
                                              
                                              let rects = get_gdi_monitor_rects();
                                              if let Some(&rect) = rects.get(selected_idx as usize) {
                                                  monitor_left = rect.left;
                                                  monitor_top = rect.top;
                                                  local_physical_w = (rect.width as u32) & !1;
                                                  local_physical_h = (rect.height as u32) & !1;
                                              }
                                              
                                              physical_w = local_physical_w;
                                              physical_h = local_physical_h;
                                              physical_pixel_count = (physical_w * physical_h) as usize;
                                              needs_scaling = (physical_w as i32 != screen_w) || (physical_h as i32 != screen_h);
                                              if needs_scaling {
                                                  scaled_bgra_buffer = vec![0u8; (screen_w * screen_h * 4) as usize];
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
                                              let mut pixel_ptr: *mut std::ffi::c_void = std::ptr::null_mut();
                                              if let Ok(hbm) = CreateDIBSection(
                                                  hdc_screen,
                                                  &bmi,
                                                  DIB_RGB_COLORS,
                                                  &mut pixel_ptr,
                                                  windows::Win32::Foundation::HANDLE::default(),
                                                  0,
                                              ) {
                                                  if !hbm.is_invalid() && !pixel_ptr.is_null() {
                                                      let old_bm = SelectObject(hdc_mem, hbm);
                                                      capture_backend = CaptureBackend::Gdi {
                                                          hwnd: target_hwnd_capture,
                                                          hdc_screen,
                                                          hdc_mem,
                                                          hbm,
                                                          old_bm,
                                                          pixel_ptr,
                                                          monitor_left,
                                                          monitor_top,
                                                      };
                                                      tracing::info!("Successfully transitioned to GDI fallback.");
                                                  } else {
                                                      ReleaseDC(target_hwnd_capture, hdc_screen);
                                                      let _ = DeleteDC(hdc_mem);
                                                  }
                                              } else {
                                                  ReleaseDC(target_hwnd_capture, hdc_screen);
                                                  let _ = DeleteDC(hdc_mem);
                                              }
                                          } else {
                                              ReleaseDC(target_hwnd_capture, hdc_screen);
                                          }
                                      }
                                  }
                              }

                              let elapsed = frame_start.elapsed();
                              if elapsed < frame_interval {
                                  std::thread::sleep(frame_interval - elapsed);
                              }
                              continue;
                          }
                      }
                  }
                  CaptureBackend::Gdi {
                      hwnd,
                      hdc_screen,
                      hdc_mem,
                      monitor_left,
                      monitor_top,
                      ..
                  } => {
                      use windows::Win32::Graphics::Gdi::{BitBlt, SRCCOPY};
                      
                      let (src_x, src_y) = if is_avnc {
                          // Since we get the Window's DC, coordinate (0, 0) maps to the top-left of the window,
                          // rather than the screen coordinates.
                          (0, 0)
                      } else {
                          (*monitor_left, *monitor_top)
                      };

                      unsafe {
                          let mut capture_ok = false;
                          if is_avnc {
                              #[link(name = "user32")]
                              unsafe extern "system" {
                                  fn PrintWindow(
                                      hwnd: windows::Win32::Foundation::HWND,
                                      hdcBlt: windows::Win32::Graphics::Gdi::HDC,
                                      nFlags: u32,
                                  ) -> windows::Win32::Foundation::BOOL;
                              }
                              // PW_RENDERFULLCONTENT (2) is required for hardware-accelerated or composite windows like Chromium.
                              // Standard WM_PRINT (0) is ignored by Chromium's web contents, yielding a black screen.
                              if PrintWindow(*hwnd, *hdc_mem, 2).as_bool() {
                                  capture_ok = true;
                              } else {
                                  tracing::warn!("PrintWindow failed on aVNC virtual desktop");
                              }
                          }

                          if !capture_ok
                              && let Err(e) = BitBlt(
                                  *hdc_mem,
                                  0,
                                  0,
                                  physical_w as i32,
                                  physical_h as i32,
                                  *hdc_screen,
                                  src_x,
                                  src_y,
                                  SRCCOPY,
                               ) {
                                  tracing::warn!("BitBlt failed: {}", e);
                                  let elapsed = frame_start.elapsed();
                                  if elapsed < frame_interval {
                                      std::thread::sleep(frame_interval - elapsed);
                                  }
                                  continue;
                              }
                          // Draw GDI cursor if visible
                          if is_avnc {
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
                                          *hdc_mem,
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
                                      *hdc_mem,
                                      cursor_info.ptScreenPos.x - *monitor_left,
                                      cursor_info.ptScreenPos.y - *monitor_top,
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
                  }
              }
          }

          #[cfg(not(windows))]
          {
              tracing::error!("Screen capture only supported on Windows");
              break;
          }

          let capture_elapsed = capture_start.elapsed();

          if tx.capacity() < 5 {
              tracing::warn!("Network busy, skipping frame capture (capacity: {})", tx.capacity());
              let elapsed = frame_start.elapsed();
              if elapsed < frame_interval {
                  std::thread::sleep(frame_interval - elapsed);
              }
              continue;
          }

          let encode_start = std::time::Instant::now();
          let bgra_slice = unsafe {
              match &capture_backend {
                  CaptureBackend::Dxgi(_) => &[],
                  CaptureBackend::Gdi { pixel_ptr, .. } => {
                      std::slice::from_raw_parts(*pixel_ptr as *const u8, physical_pixel_count * 4)
                  }
              }
          };

          if is_nv12 {
              // Already NV12
          } else if use_dxgi {
              // DXGI unchanged frame under force_encode: keep previous YUV planes
          } else if needs_scaling {
              nearest_neighbor_scale(
                  bgra_slice,
                  physical_w as usize,
                  physical_h as usize,
                  &mut scaled_bgra_buffer,
                  screen_w as usize,
                  screen_h as usize,
              );
              yuv_planes.from_bgra(&scaled_bgra_buffer);
          } else {
              yuv_planes.from_bgra(bgra_slice);
          }
          let yuv_elapsed = encode_start.elapsed();

          let is_keyframe = force_keyframe || frame_count == 0 || frame_count.is_multiple_of(effective_fps * 2);

          let actual_encode_start = std::time::Instant::now();
          #[cfg(windows)]
          let encode_res = encoder.encode(&yuv_planes, is_keyframe);
          #[cfg(not(windows))]
          let encode_res = {
              if is_keyframe {
                  encoder.force_intra_frame();
              }
              encoder.encode(&yuv_planes).map(|bitstream| {
                  let actual_frame_type = bitstream.frame_type();
                  let actual_is_keyframe = actual_frame_type == openh264::encoder::FrameType::IDR
                      || actual_frame_type == openh264::encoder::FrameType::I;
                  let mut temp_buf = Vec::new();
                  bitstream.write_vec(&mut temp_buf);
                  (temp_buf, actual_is_keyframe)
              })
          };

          match encode_res {
              Ok((bytes, actual_is_keyframe)) => {
                  let encode_elapsed = actual_encode_start.elapsed();
                  let seq = state.sequence.fetch_add(1, Ordering::Relaxed);
                  let timestamp_ms = start_time.elapsed().as_millis() as u64;

                  let mut serialization_buf = Vec::with_capacity(256 * 1024);
                  serialization_buf.push(1);
                  serialization_buf.push(u8::from(actual_is_keyframe));
                  serialization_buf.extend_from_slice(&timestamp_ms.to_le_bytes());
                  serialization_buf.extend_from_slice(&seq.to_le_bytes());
                  serialization_buf.extend_from_slice(&(screen_w as u16).to_le_bytes());
                  serialization_buf.extend_from_slice(&(screen_h as u16).to_le_bytes());

                  serialization_buf.extend_from_slice(&bytes);
                  let nal_buf_len = bytes.len();

                  if nal_buf_len > 0 {
                      let client_response = ClientResponse {
                          origin_plugin_id: shared::protocol::command::PLUGIN_REMOTE_DESKTOP,
                          status: ResponseStatus::Success,
                          message: None,
                          data: Some(serialization_buf),
                      };

                      if tx.blocking_send(client_response).is_err() {
                          tracing::warn!("Response channel closed, stopping capture");
                          break;
                      }
                      last_encode_time = std::time::Instant::now();

                      if seq.is_multiple_of(30) {
                          tracing::debug!(
                              "Capture #{} | cap: {}ms, yuv: {}ms, enc: {}ms | size: {}B",
                              seq,
                              capture_elapsed.as_millis(),
                              yuv_elapsed.as_millis(),
                              encode_elapsed.as_millis(),
                              nal_buf_len
                          );
                      }
                  }
              }
              Err(e) => {
                  tracing::error!("H.264 encode error: {}", e);
              }
          }

          frame_count += 1;

          let elapsed = frame_start.elapsed();
          if elapsed < frame_interval {
              std::thread::sleep(frame_interval - elapsed);
          }
      }

      state.target_hwnd.store(0, Ordering::Release);

      // Clean up target virtualized process and its descendant processes to prevent memory/process leaks
      #[cfg(windows)]
      if is_avnc {
          if let Some(hwnd) = target_hwnd {
              use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE, IsWindow};
              unsafe {
                  if IsWindow(hwnd).as_bool() {
                      tracing::info!("aVNC Cleanup: Sending WM_CLOSE to target window {:?}", hwnd);
                      let _ = PostMessageW(hwnd, WM_CLOSE, windows::Win32::Foundation::WPARAM(0), windows::Win32::Foundation::LPARAM(0));
                  }
              }
          }

          // Give the application 500ms to save settings, release profiles, and exit gracefully
          std::thread::sleep(std::time::Duration::from_millis(500));

          // Explicitly terminate all processes in the job object to ensure they release files
          if let Some(h) = job_guard.handle {
              unsafe {
                  tracing::info!("aVNC Cleanup: Terminating job process tree to release files");
                  let _ = windows::Win32::System::JobObjects::TerminateJobObject(h, 0);
              }
              // Wait another 200ms for OS to release file handles
              std::thread::sleep(std::time::Duration::from_millis(200));
          }

          // Delete the temporary profile directory to avoid cluttering disk
          if let Some(ref profile_dir) = avnc_profile_dir {
              tracing::info!("aVNC Cleanup: Deleting temporary profile directory {:?}", profile_dir);
              for _ in 0..5 {
                  if std::fs::remove_dir_all(profile_dir).is_ok() {
                      tracing::info!("aVNC Cleanup: Successfully deleted profile directory");
                      break;
                  }
                  std::thread::sleep(std::time::Duration::from_millis(150));
              }
          }
      }

      tracing::info!("Capture loop ended after {} frames", frame_count);

      let status_resp = RemoteDesktopResponse::Status {
          capturing: false,
          fps: 0.0,
          bitrate_kbps: 0,
          resolution: (screen_w as u16, screen_h as u16),
      };
      if let Ok(encoded) = bincode::serialize(&status_resp) {
          let _ = tx.blocking_send(ClientResponse {
              origin_plugin_id: shared::protocol::command::PLUGIN_REMOTE_DESKTOP,
              status: ResponseStatus::Success,
              message: None,
              data: Some(encoded),
          });
      }

      #[cfg(windows)]
      unsafe {
          let _ = timeEndPeriod(1);
      }

      Ok(())
}
