use anyhow::Result;
use std::time::{Duration, Instant};

#[cfg(windows)]
use windows::Win32::Media::{timeBeginPeriod, timeEndPeriod};
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorInfo, DrawIconEx, CURSORINFO, CURSOR_SHOWING, DI_NORMAL, GetDesktopWindow,
};

pub mod linux;
pub mod win;
pub mod macos;
pub mod report;

use crate::plugins::remotedesktop::shared::yuv::Yuv420Planes;
use crate::plugins::remotedesktop::UniversalEncoder;
use crate::plugins::remotedesktop::bench::report::{FrameMetric, print_summary_report};

#[cfg(windows)]
use crate::plugins::remotedesktop::bench::win::CaptureBackend;
#[cfg(target_os = "linux")]
use crate::plugins::remotedesktop::bench::linux::CaptureBackend;
#[cfg(target_os = "macos")]
use crate::plugins::remotedesktop::bench::macos::CaptureBackend;

pub fn run_benchmark(
    monitor_index: u8,
    target_fps: u8,
    quality: u8,
    duration_secs: u64,
    target_width: u32,
    target_height: u32,
    force_continuous: bool,
    force_gdi: bool,
) -> Result<()> {
    println!("\x1b[1;36m============================================================\x1b[0m");
    println!("\x1b[1;35m      CUMSTER REMOTE DESKTOP HEADLESS PERFORMANCE BENCHMARK \x1b[0m");
    println!("\x1b[1;36m============================================================\x1b[0m");

    #[cfg(windows)]
    unsafe {
        let _ = timeBeginPeriod(1);
    }

    // 1. Enumerate Monitors
    println!("\x1b[1;33m[1/4] Detecting Monitors...\x1b[0m");
    
    #[cfg(windows)]
    let monitors = crate::plugins::dxgi_capture::enumerate_monitors()?;
    #[cfg(target_os = "linux")]
    let monitors = crate::plugins::remotedesktop::linux::capture::enumerate_monitors()?;
    #[cfg(target_os = "macos")]
    let monitors = crate::plugins::remotedesktop::macos::capture::enumerate_monitors()?;
    #[cfg(all(not(windows), not(target_os = "linux"), not(target_os = "macos")))]
    let monitors: Vec<shared::models::remotedesktop::MonitorInfo> = Vec::new();
    
    for m in &monitors {
        println!(
            "  * Monitor #{}: {} ({}x{}) [Primary: {}]",
            m.id, m.name, m.width, m.height, m.is_primary
        );
    }

    let mut selected_idx = monitor_index;
    let selected_monitor = monitors.iter().find(|m| m.id == monitor_index);
    if selected_monitor.is_none() && !monitors.is_empty() {
        println!(
            "\x1b[1;31mWarning: Selected monitor #{} not found, defaulting to monitor #0\x1b[0m",
            monitor_index
        );
        selected_idx = 0;
    }

    // 2. Setup Capture Backend
    println!("\x1b[1;33m[2/4] Initializing Capture Backend...\x1b[0m");
    let mut physical_w_i32 = 0;
    let mut physical_h_i32 = 0;
    if let Some(m) = monitors.iter().find(|m| m.id == selected_idx) {
        physical_w_i32 = i32::from(m.width);
        physical_h_i32 = i32::from(m.height);
    }
    if physical_w_i32 == 0 || physical_h_i32 == 0 {
        let (vw, vh) = crate::plugins::remotedesktop::shared::utils::get_screen_dimensions();
        physical_w_i32 = vw;
        physical_h_i32 = vh;
    }
    let mut physical_w = (physical_w_i32 as u32) & !1;
    let mut physical_h = (physical_h_i32 as u32) & !1;

    let mut screen_w = target_width as i32;
    let mut screen_h = target_height as i32;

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
            DIB_RGB_COLORS, DeleteDC, GetDC, RGBQUAD, ReleaseDC, SelectObject,
        };
        use crate::plugins::remotedesktop::bench::win::get_gdi_monitor_rects;

        let dxgi_result = if force_gdi {
            Err(anyhow::anyhow!("GDI forced by command line"))
        } else {
            crate::plugins::dxgi_capture::DxgiCapture::try_new(selected_idx, screen_w as u32, screen_h as u32)
        };

        match dxgi_result {
            Ok(dxgi) => {
                physical_w = dxgi.width() & !1;
                physical_h = dxgi.height() & !1;
                screen_w = dxgi.width() as i32;
                screen_h = dxgi.height() as i32;
                println!(
                    "  -> \x1b[1;32mDXGI GPU-Accelerated Desktop Duplication active\x1b[0m: {}x{}",
                    screen_w, screen_h
                );
                CaptureBackend::Dxgi(dxgi)
            }
            Err(e) => {
                println!("  -> DXGI unavailable ({}), falling back to GDI capture", e);
                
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
                    println!(
                        "  -> GDI Targeting Monitor #{}: offset ({}, {}), size {}x{}",
                        selected_idx, monitor_left, monitor_top, local_physical_w, local_physical_h
                    );
                } else if !rects.is_empty() {
                    let rect = rects[0];
                    monitor_left = rect.left;
                    monitor_top = rect.top;
                    local_physical_w = (rect.width as u32) & !1;
                    local_physical_h = (rect.height as u32) & !1;
                    println!(
                        "  -> GDI Targeting Default Monitor #0: offset ({}, {}), size {}x{}",
                        monitor_left, monitor_top, local_physical_w, local_physical_h
                    );
                }
                
                physical_w = local_physical_w;
                physical_h = local_physical_h;

                unsafe {
                    let hwnd = GetDesktopWindow();
                    let hdc_screen = GetDC(hwnd);
                    if hdc_screen.is_invalid() {
                        anyhow::bail!("GetDC failed");
                    }
                    let hdc_mem = CreateCompatibleDC(hdc_screen);
                    if hdc_mem.is_invalid() {
                        ReleaseDC(hwnd, hdc_screen);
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
                            ReleaseDC(hwnd, hdc_screen);
                            anyhow::bail!("CreateDIBSection failed or returned null pixel pointer");
                        }
                    };
                    let old_bm = SelectObject(hdc_mem, hbm);
                    CaptureBackend::Gdi {
                        hwnd,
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
        }
    };

    #[cfg(target_os = "linux")]
    let mut capture_backend = {
        let x11_cap = crate::plugins::remotedesktop::linux::capture::init_x11(
            std::sync::Arc::new(crate::plugins::remotedesktop::RemoteDesktopState {
                capturing: std::sync::atomic::AtomicBool::new(true),
                fps: std::sync::atomic::AtomicU8::new(target_fps),
                quality: std::sync::atomic::AtomicU8::new(quality),
                keyframe_requested: std::sync::atomic::AtomicBool::new(false),
                sequence: std::sync::atomic::AtomicU64::new(0),
                target_hwnd: std::sync::atomic::AtomicUsize::new(0),
                cursor_x: std::sync::atomic::AtomicU32::new(0),
                cursor_y: std::sync::atomic::AtomicU32::new(0),
                cursor_visible: std::sync::atomic::AtomicBool::new(true),
                monitor_left: std::sync::atomic::AtomicI32::new(0),
                monitor_top: std::sync::atomic::AtomicI32::new(0),
                monitor_width: std::sync::atomic::AtomicI32::new(screen_w),
                monitor_height: std::sync::atomic::AtomicI32::new(screen_h),
            }),
            0,
            0,
            physical_w,
            physical_h,
        )?;
        println!("  -> \x1b[1;32mX11 SOTA Shared Memory Capture active\x1b[0m: {}x{}", screen_w, screen_h);
        CaptureBackend::X11(x11_cap)
    };

    #[cfg(target_os = "macos")]
    let mut capture_backend = {
        let macos_cap = crate::plugins::remotedesktop::macos::capture::init_macos(
            std::sync::Arc::new(crate::plugins::remotedesktop::RemoteDesktopState {
                capturing: std::sync::atomic::AtomicBool::new(true),
                fps: std::sync::atomic::AtomicU8::new(target_fps),
                quality: std::sync::atomic::AtomicU8::new(quality),
                keyframe_requested: std::sync::atomic::AtomicBool::new(false),
                sequence: std::sync::atomic::AtomicU64::new(0),
                target_hwnd: std::sync::atomic::AtomicUsize::new(0),
                cursor_x: std::sync::atomic::AtomicU32::new(0),
                cursor_y: std::sync::atomic::AtomicU32::new(0),
                cursor_visible: std::sync::atomic::AtomicBool::new(true),
                monitor_left: std::sync::atomic::AtomicI32::new(0),
                monitor_top: std::sync::atomic::AtomicI32::new(0),
                monitor_width: std::sync::atomic::AtomicI32::new(screen_w),
                monitor_height: std::sync::atomic::AtomicI32::new(screen_h),
            }),
            selected_idx,
            0,
            0,
            physical_w,
            physical_h,
        )?;
        println!("  -> \x1b[1;32mmacOS CoreGraphics Capture active\x1b[0m: {}x{}", screen_w, screen_h);
        CaptureBackend::Macos(macos_cap)
    };

    #[cfg(all(not(windows), not(target_os = "linux"), not(target_os = "macos")))]
    let mut capture_backend = {
        anyhow::bail!("CLI Remote Desktop benchmark is not supported on this platform.");
    };

    // 3. Setup H.264 Encoder
    println!("\x1b[1;33m[3/4] Configuring H.264 Encoder...\x1b[0m");
    let target_bitrate = crate::plugins::remotedesktop::shared::utils::quality_to_bitrate(quality, screen_w, screen_h);
    let mut encoder = UniversalEncoder::try_new(
        screen_w as u32,
        screen_h as u32,
        target_fps as u32,
        target_bitrate,
    )?;
    println!(
        "  * Rate Control: Bitrate (Target: {:.2} Mbps, QP Quality Slider: {})",
        target_bitrate as f64 / 1_000_000.0,
        quality
    );

    // 4. Run Headless Capture & Encode Benchmark Loop
    println!(
        "\x1b[1;33m[4/4] Starting Headless Benchmark Loop (Duration: {}s, Target: {} FPS)...\x1b[0m",
        duration_secs, target_fps
    );

    let benchmark_start = Instant::now();
    let duration = Duration::from_secs(duration_secs);
    let mut frame_count: u64 = 0;

    #[cfg(windows)]
    let use_dxgi = matches!(capture_backend, CaptureBackend::Dxgi(_));
    #[cfg(not(windows))]
    let use_dxgi = false;

    let physical_pixel_count = (physical_w * physical_h) as usize;

    let needs_scaling = (physical_w as i32 != screen_w) || (physical_h as i32 != screen_h);
    let mut scaled_bgra_buffer = if !use_dxgi && needs_scaling {
        vec![0u8; (screen_w * screen_h * 4) as usize]
    } else {
        Vec::new()
    };

    let mut yuv_planes = Yuv420Planes::new(screen_w as usize, screen_h as usize);
    let mut metrics: Vec<FrameMetric> = Vec::new();

    let frame_interval = Duration::from_micros(1_000_000 / u64::from(target_fps).max(1));
    let mut last_encode_time = Instant::now();

    #[cfg(windows)]
    let mut gdi_grid_state: Option<crate::plugins::remotedesktop::bench::win::GdiGridState> = None;

    // Trigger initial capture if using Linux X11 or MacOS SOTA
    #[cfg(target_os = "linux")]
    if let CaptureBackend::X11(x11_cap) = &capture_backend {
        x11_cap.capture_async_trigger();
    }
    #[cfg(target_os = "macos")]
    if let CaptureBackend::Macos(macos_cap) = &capture_backend {
        macos_cap.capture_async_trigger();
    }

    while benchmark_start.elapsed() < duration {
        let frame_start = Instant::now();

        // Enforce I-frame every 2 seconds or on first frame
        let is_keyframe = frame_count == 0 || frame_count.is_multiple_of(u64::from(target_fps) * 2);

        // Capture phase
        let cap_start = Instant::now();
        yuv_planes.is_nv12 = false;
        let mut is_nv12 = false;

        #[cfg(windows)]
        match &mut capture_backend {
            CaptureBackend::Dxgi(dxgi) => {
                match dxgi.capture_frame(&mut yuv_planes, 16, encoder.prefers_nv12()) {
                    Ok(true) => {
                        is_nv12 = encoder.prefers_nv12();
                    }
                    Ok(false) => {
                        let force_encode = force_continuous
                            || frame_count == 0
                            || frame_start.duration_since(last_encode_time).as_secs() >= 2;
                        if !force_encode {
                            let elapsed = frame_start.elapsed();
                            if elapsed < frame_interval {
                                std::thread::sleep(frame_interval - elapsed);
                            }
                            continue;
                        }
                    }
                    Err(e) => {
                        eprintln!("Capture error: {}", e);
                        let elapsed = frame_start.elapsed();
                        if elapsed < frame_interval {
                            std::thread::sleep(frame_interval - elapsed);
                        }
                        continue;
                    }
                }
            }
            CaptureBackend::Gdi {
                hdc_screen,
                hdc_mem,
                monitor_left,
                monitor_top,
                ..
            } => {
                use windows::Win32::Graphics::Gdi::{BitBlt, SRCCOPY};
                unsafe {
                    if BitBlt(
                        *hdc_mem,
                        0,
                        0,
                        physical_w as i32,
                        physical_h as i32,
                        *hdc_screen,
                        *monitor_left,
                        *monitor_top,
                        SRCCOPY,
                    ).is_ok() {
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

        #[cfg(target_os = "linux")]
        match &mut capture_backend {
            CaptureBackend::X11(x11_cap) => {
                if let Err(e) = x11_cap.capture_async_wait() {
                    eprintln!("X11 Capture Wait Error: {}", e);
                    let elapsed = frame_start.elapsed();
                    if elapsed < frame_interval {
                        std::thread::sleep(frame_interval - elapsed);
                    }
                    continue;
                }
                x11_cap.capture_async_trigger();
            }
        }

        #[cfg(target_os = "macos")]
        match &mut capture_backend {
            CaptureBackend::Macos(macos_cap) => {
                if let Err(e) = macos_cap.capture_async_wait() {
                    eprintln!("macOS Capture Wait Error: {}", e);
                    let elapsed = frame_start.elapsed();
                    if elapsed < frame_interval {
                        std::thread::sleep(frame_interval - elapsed);
                    }
                    continue;
                }
                macos_cap.capture_async_trigger();
            }
        }

        let capture_elapsed = cap_start.elapsed();

        #[cfg(windows)]
        let bgra_slice = unsafe {
            match &capture_backend {
                CaptureBackend::Dxgi(_) => &[],
                CaptureBackend::Gdi { pixel_ptr, .. } => {
                    std::slice::from_raw_parts(*pixel_ptr as *const u8, physical_pixel_count * 4)
                }
            }
        };

        #[cfg(target_os = "linux")]
        let bgra_slice = unsafe {
            match &capture_backend {
                CaptureBackend::X11(x11_cap) => {
                    let ptr = x11_cap.get_front_pixel_ptr();
                    if ptr.is_null() {
                        &[]
                    } else {
                        std::slice::from_raw_parts(ptr as *const u8, physical_pixel_count * 4)
                    }
                }
            }
        };

        #[cfg(target_os = "macos")]
        let bgra_slice = unsafe {
            match &capture_backend {
                CaptureBackend::Macos(macos_cap) => {
                    let ptr = macos_cap.get_front_pixel_ptr();
                    if ptr.is_null() {
                        &[]
                    } else {
                        std::slice::from_raw_parts(ptr as *const u8, physical_pixel_count * 4)
                    }
                }
            }
        };

        #[cfg(all(not(windows), not(target_os = "linux"), not(target_os = "macos")))]
        let bgra_slice: &[u8] = &[];

        let mut force_encode_frame = is_keyframe
            || force_continuous
            || frame_count == 0
            || frame_start.duration_since(last_encode_time).as_secs() >= 2;
        let mut has_changes = true;
        let mut skip_full_yuv = false;
        let mut changed_blocks_list = Vec::new();

        #[cfg(windows)]
        let bgra_to_process = if !use_dxgi {
            if bgra_slice.is_empty() {
                bgra_slice
            } else {
                let pw = physical_w as usize;
                let ph = physical_h as usize;
                
                if gdi_grid_state.as_ref().map_or(true, |s| s.width != pw || s.height != ph) {
                    let grid_w = (pw + 63) / 64;
                    let grid_h = (ph + 63) / 64;
                    gdi_grid_state = Some(crate::plugins::remotedesktop::bench::win::GdiGridState {
                        width: pw,
                        height: ph,
                        persistent_bgra: vec![0u8; pw * ph * 4],
                        prev_hashes: vec![0u64; grid_w * grid_h],
                    });
                    force_encode_frame = true;
                }
                
                if let Some(state) = &mut gdi_grid_state {
                    let grid_w = (pw + 63) / 64;
                    let grid_h = (ph + 63) / 64;
                    let total_blocks = grid_w * grid_h;
                    
                    let mut hashes = vec![0u64; total_blocks];
                    use rayon::prelude::*;
                    hashes.par_iter_mut().enumerate().for_each(|(idx, h)| {
                        let by = idx / grid_w;
                        let bx = idx % grid_w;
                        let x_start = bx * 64;
                        let y_start = by * 64;
                        let block_w = std::cmp::min(64, pw - x_start);
                        let block_h = std::cmp::min(64, ph - y_start);
                        *h = crate::plugins::remotedesktop::bench::win::hash_block(bgra_slice, pw, ph, bx, by, block_w, block_h);
                    });
                    
                    for (idx, &hash) in hashes.iter().enumerate() {
                        let by = idx / grid_w;
                        let bx = idx % grid_w;
                        
                        if force_encode_frame || state.prev_hashes[idx] != hash {
                            state.prev_hashes[idx] = hash;
                            
                            let x_start = bx * 64;
                            let y_start = by * 64;
                            let block_w = std::cmp::min(64, pw - x_start);
                            let block_h = std::cmp::min(64, ph - y_start);
                            
                            changed_blocks_list.push((bx, by, block_w, block_h));
                            
                            if needs_scaling {
                                for r in 0..block_h {
                                    let offset = (y_start + r) * pw * 4 + x_start * 4;
                                    let len = block_w * 4;
                                    state.persistent_bgra[offset..offset + len]
                                        .copy_from_slice(&bgra_slice[offset..offset + len]);
                                }
                            }
                        }
                    }
                    
                    let changed_blocks = changed_blocks_list.len();
                    
                    if !needs_scaling && changed_blocks <= total_blocks * 15 / 100 && !force_encode_frame {
                        skip_full_yuv = true;
                    }
                    
                    if changed_blocks == 0 && !force_encode_frame {
                        has_changes = false;
                    }
                    
                    &state.persistent_bgra
                } else {
                    bgra_slice
                }
            }
        } else {
            bgra_slice
        };

        #[cfg(not(windows))]
        let bgra_to_process = bgra_slice;

        if !use_dxgi && !has_changes {
            frame_count += 1;
            let elapsed = frame_start.elapsed();
            if elapsed < frame_interval {
                std::thread::sleep(frame_interval - elapsed);
            }
            continue;
        }

        // YUV/Scaling phase
        let yuv_start = Instant::now();
        if is_nv12 {
            // Already direct NV12 de-interleaved into yuv_planes
        } else if use_dxgi {
            // DXGI unchanged frame under force_encode: keep previous YUV planes
        } else if skip_full_yuv {
            // Convert only the changed blocks directly to YUV!
            for (bx, by, block_w, block_h) in &changed_blocks_list {
                yuv_planes.convert_block_bgra(bgra_slice, physical_w as usize, *bx, *by, *block_w, *block_h);
            }
        } else if needs_scaling {
            crate::plugins::remotedesktop::shared::scale::nearest_neighbor_scale(
                bgra_to_process,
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
        let yuv_elapsed = yuv_start.elapsed();

        // Encode phase
        let enc_start = Instant::now();
        let mut nal_size = 0;
        let mut actual_is_keyframe = false;

        match encoder.encode(&yuv_planes, is_keyframe) {
            Ok((bytes, is_kf)) => {
                actual_is_keyframe = is_kf;
                nal_size = bytes.len();
                if nal_size > 0 {
                    last_encode_time = Instant::now();
                }
            }
            Err(e) => {
                eprintln!("Encoder error: {}", e);
            }
        }
        let encode_elapsed = enc_start.elapsed();

        let total_frame_elapsed = capture_elapsed + yuv_elapsed + encode_elapsed;

        metrics.push(FrameMetric {
            _seq: frame_count,
            is_keyframe: actual_is_keyframe,
            size_bytes: nal_size,
            capture_time_us: capture_elapsed.as_micros(),
            yuv_time_us: yuv_elapsed.as_micros(),
            encode_time_us: encode_elapsed.as_micros(),
            total_time_us: total_frame_elapsed.as_micros(),
        });

        // Print real-time frame details
        let frame_type_str = if actual_is_keyframe {
            "\x1b[1;31mI-Frame\x1b[0m"
        } else {
            "\x1b[1;32mP-Frame\x1b[0m"
        };
        print!(
            "\r  -> Frame #{:03} | Cap: {:.2}ms | YUV: {:.2}ms | Enc: {:.2}ms | Size: {:.1}KB | Type: {}",
            frame_count,
            capture_elapsed.as_secs_f64() * 1000.0,
            yuv_elapsed.as_secs_f64() * 1000.0,
            encode_elapsed.as_secs_f64() * 1000.0,
            nal_size as f64 / 1024.0,
            frame_type_str
        );
        let _ = std::io::Write::flush(&mut std::io::stdout());

        frame_count += 1;

        // Rate limiting sleep
        let elapsed = frame_start.elapsed();
        if elapsed < frame_interval {
            std::thread::sleep(frame_interval - elapsed);
        }
    }

    println!("\n\x1b[1;32mBenchmark completed successfully!\x1b[0m\n");

    // Clean up
    #[cfg(windows)]
    {
        if let CaptureBackend::Gdi {
            hwnd,
            hdc_screen,
            hdc_mem,
            hbm,
            old_bm,
            ..
        } = &capture_backend
        {
            use windows::Win32::Graphics::Gdi::{DeleteDC, DeleteObject, ReleaseDC, SelectObject};
            unsafe {
                SelectObject(*hdc_mem, *old_bm);
                let _ = DeleteObject(*hbm);
                let _ = DeleteDC(*hdc_mem);
                ReleaseDC(*hwnd, *hdc_screen);
            }
        }
        unsafe {
            let _ = timeEndPeriod(1);
        }
    }

    // 5. Compile and print Report Summary
    let is_linux = cfg!(target_os = "linux");
    print_summary_report(
        &metrics,
        benchmark_start.elapsed(),
        screen_w,
        screen_h,
        physical_w,
        physical_h,
        use_dxgi,
        is_linux,
    );

    Ok(())
}
