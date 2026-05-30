use anyhow::Result;
use rayon::prelude::*;
use std::time::{Duration, Instant};
use super::mf_encoder::MfEncoder;

#[cfg(windows)]
use windows::Win32::Media::{timeBeginPeriod, timeEndPeriod};
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorInfo, DrawIconEx, CURSORINFO, CURSOR_SHOWING, DI_NORMAL, GetDesktopWindow,
};
#[cfg(windows)]
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, MONITORINFO, HDC, HMONITOR,
};
#[cfg(windows)]
use windows::Win32::Foundation::{RECT, LPARAM, BOOL, TRUE};

use super::yuv::Yuv420Planes;

struct FrameMetric {
    _seq: u64,
    is_keyframe: bool,
    size_bytes: usize,
    capture_time_us: u128,
    yuv_time_us: u128,
    encode_time_us: u128,
    total_time_us: u128,
}

#[cfg(windows)]
enum CaptureBackend {
    Dxgi(crate::plugins::dxgi_capture::DxgiCapture),
    Gdi {
        hwnd: windows::Win32::Foundation::HWND,
        hdc_screen: windows::Win32::Graphics::Gdi::HDC,
        hdc_mem: windows::Win32::Graphics::Gdi::HDC,
        hbm: windows::Win32::Graphics::Gdi::HBITMAP,
        old_bm: windows::Win32::Graphics::Gdi::HGDIOBJ,
        pixel_ptr: *mut std::ffi::c_void,
        monitor_left: i32,
        monitor_top: i32,
    },
}

#[cfg(windows)]
struct GdiGridState {
    width: usize,
    height: usize,
    persistent_bgra: Vec<u8>,
    prev_hashes: Vec<u64>,
}

#[cfg(windows)]
fn hash_block(bgra: &[u8], w: usize, h: usize, bx: usize, by: usize, block_w: usize, block_h: usize) -> u64 {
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
    let monitors = crate::plugins::dxgi_capture::enumerate_monitors()?;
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
        let (vw, vh) = get_screen_dimensions();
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

    #[cfg(not(windows))]
    {
        anyhow::bail!("CLI Remote Desktop benchmark is only supported on Windows.");
    }

    // 3. Setup H.264 Encoder
    println!("\x1b[1;33m[3/4] Configuring H.264 Encoder...\x1b[0m");
    let target_bitrate = quality_to_bitrate(quality, screen_w, screen_h);
    let mut encoder = MfEncoder::try_new(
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

    let use_dxgi = matches!(capture_backend, CaptureBackend::Dxgi(_));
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
    let mut gdi_grid_state: Option<GdiGridState> = None;

    while benchmark_start.elapsed() < duration {
        let frame_start = Instant::now();

        // Enforce I-frame every 2 seconds or on first frame
        let is_keyframe = frame_count == 0 || frame_count.is_multiple_of(u64::from(target_fps) * 2);

        // Capture phase
        let cap_start = Instant::now();
        yuv_planes.is_nv12 = false;
        let mut is_nv12 = false;

        match &mut capture_backend {
            CaptureBackend::Dxgi(dxgi) => {
                match dxgi.capture_frame(&mut yuv_planes, 16, encoder.prefers_nv12()) {
                    Ok(true) => {
                        is_nv12 = encoder.prefers_nv12();
                    }
                    Ok(false) => {
                        // No desktop changes, wait and skip to prevent redundant encodes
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
                        // Draw cursor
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
        let capture_elapsed = cap_start.elapsed();

        let bgra_slice = unsafe {
            match &capture_backend {
                CaptureBackend::Dxgi(_) => &[],
                CaptureBackend::Gdi { pixel_ptr, .. } => {
                    std::slice::from_raw_parts(*pixel_ptr as *const u8, physical_pixel_count * 4)
                }
            }
        };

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
                    gdi_grid_state = Some(GdiGridState {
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
                        *h = hash_block(bgra_slice, pw, ph, bx, by, block_w, block_h);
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
                    
                    // Adaptive threshold: use block-level YUV only if few blocks changed and not forced keyframe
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
        let bgra_to_process: &[u8] = &[];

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
            nearest_neighbor_scale(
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
    print_summary_report(
        &metrics,
        benchmark_start.elapsed(),
        screen_w,
        screen_h,
        physical_w,
        physical_h,
        use_dxgi,
    );

    Ok(())
}

fn print_summary_report(
    metrics: &[FrameMetric],
    elapsed: Duration,
    w: i32,
    h: i32,
    p_w: u32,
    p_h: u32,
    use_dxgi: bool,
) {
    if metrics.is_empty() {
        println!("\x1b[1;31mNo frames were successfully captured/encoded during the benchmark.\x1b[0m");
        return;
    }

    let total_frames = metrics.len();
    let keyframes = metrics.iter().filter(|m| m.is_keyframe).count();
    let deltas = total_frames - keyframes;

    let total_size_bytes: usize = metrics.iter().map(|m| m.size_bytes).sum();
    let total_size_mb = total_size_bytes as f64 / (1024.0 * 1024.0);

    let achieved_fps = total_frames as f64 / elapsed.as_secs_f64();
    let avg_bitrate_mbps = (total_size_bytes as f64 * 8.0 / 1_000_000.0) / elapsed.as_secs_f64();

    // Timings
    let (mut cap_min, mut cap_max, mut cap_sum) = (u128::MAX, 0u128, 0u128);
    let (mut yuv_min, mut yuv_max, mut yuv_sum) = (u128::MAX, 0u128, 0u128);
    let (mut enc_min, mut enc_max, mut enc_sum) = (u128::MAX, 0u128, 0u128);
    let (mut tot_min, mut tot_max, mut tot_sum) = (u128::MAX, 0u128, 0u128);

    let (mut kf_min, mut kf_max, mut kf_sum) = (usize::MAX, 0usize, 0usize);
    let (mut df_min, mut df_max, mut df_sum) = (usize::MAX, 0usize, 0usize);

    for m in metrics {
        cap_min = cap_min.min(m.capture_time_us);
        cap_max = cap_max.max(m.capture_time_us);
        cap_sum += m.capture_time_us;

        yuv_min = yuv_min.min(m.yuv_time_us);
        yuv_max = yuv_max.max(m.yuv_time_us);
        yuv_sum += m.yuv_time_us;

        enc_min = enc_min.min(m.encode_time_us);
        enc_max = enc_max.max(m.encode_time_us);
        enc_sum += m.encode_time_us;

        tot_min = tot_min.min(m.total_time_us);
        tot_max = tot_max.max(m.total_time_us);
        tot_sum += m.total_time_us;

        if m.is_keyframe {
            kf_min = kf_min.min(m.size_bytes);
            kf_max = kf_max.max(m.size_bytes);
            kf_sum += m.size_bytes;
        } else {
            df_min = df_min.min(m.size_bytes);
            df_max = df_max.max(m.size_bytes);
            df_sum += m.size_bytes;
        }
    }

    let to_ms = |us: u128| us as f64 / 1000.0;

    let raw_frame_size = (w * h * 4) as f64; // Raw BGRA 32bpp
    let raw_total_mb = (raw_frame_size * total_frames as f64) / (1024.0 * 1024.0);
    let compression_ratio = raw_total_mb / total_size_mb;

    let backend_str = if use_dxgi {
        "\x1b[1;32mDXGI Desktop Duplication (GPU-accelerated)\x1b[0m"
    } else {
        "\x1b[1;33mGDI BitBlt (Fallback)\x1b[0m"
    };

    println!("\x1b[1;36m============================================================\x1b[0m");
    println!("\x1b[1;35m               CUMSTER PERFORMANCE BENCHMARK REPORT         \x1b[0m");
    println!("\x1b[1;36m============================================================\x1b[0m");
    println!("[Backend]    {}", backend_str);
    println!("[Monitor]    Resolution: {}x{} (Physical Screen: {}x{})", w, h, p_w, p_h);
    println!("[Execution]  Time elapsed: {:.2}s", elapsed.as_secs_f64());
    println!();
    println!("\x1b[1;33m--- Latency Profile ---\x1b[0m");
    println!(
        "* Capture:  Min: {:5.2}ms | Max: {:5.2}ms | Avg: {:5.2}ms",
        to_ms(cap_min),
        to_ms(cap_max),
        to_ms(cap_sum) / total_frames as f64
    );
    println!(
        "* YUV Conv: Min: {:5.2}ms | Max: {:5.2}ms | Avg: {:5.2}ms",
        to_ms(yuv_min),
        to_ms(yuv_max),
        to_ms(yuv_sum) / total_frames as f64
    );
    println!(
        "* H264 Enc: Min: {:5.2}ms | Max: {:5.2}ms | Avg: {:5.2}ms",
        to_ms(enc_min),
        to_ms(enc_max),
        to_ms(enc_sum) / total_frames as f64
    );
    println!(
        "* Total:    Min: {:5.2}ms | Max: {:5.2}ms | Avg: {:5.2}ms",
        to_ms(tot_min),
        to_ms(tot_max),
        to_ms(tot_sum) / total_frames as f64
    );
    println!();
    println!("\x1b[1;33m--- Compression & Bandwidth ---\x1b[0m");
    println!("* Total Frames:   {} (I-Frames: {}, P-Frames: {})", total_frames, keyframes, deltas);
    println!("* Achieved FPS:   \x1b[1;32m{:.2}\x1b[0m", achieved_fps);
    println!("* Encoded Data:   {:.2} MB (Raw BGRA: {:.2} MB)", total_size_mb, raw_total_mb);
    println!(
        "* Frame Size:     Avg: {:.1} KB | I-Frame Avg: {:.1} KB | P-Frame Avg: {:.1} KB",
        (total_size_bytes as f64 / total_frames as f64) / 1024.0,
        if keyframes > 0 { (kf_sum as f64 / keyframes as f64) / 1024.0 } else { 0.0 },
        if deltas > 0 { (df_sum as f64 / deltas as f64) / 1024.0 } else { 0.0 }
    );
    println!("* Avg Bitrate:    \x1b[1;32m{:.2} Mbps\x1b[0m", avg_bitrate_mbps);
    println!("* Compression:    \x1b[1;32m{:.1}:1\x1b[0m ({:.2}% data savings)", compression_ratio, (1.0 - (total_size_mb / raw_total_mb)) * 100.0);
    println!("\x1b[1;36m============================================================\x1b[0m");
}

fn nearest_neighbor_scale(
    src: &[u8],
    src_w: usize,
    src_h: usize,
    dst: &mut [u8],
    dst_w: usize,
    dst_h: usize,
) {
    dst.par_chunks_exact_mut(dst_w * 4)
        .enumerate()
        .for_each(|(i, dst_row)| {
            let src_y = ((i * src_h) / dst_h).min(src_h - 1);
            let src_row_start = src_y * src_w * 4;
            let src_row = &src[src_row_start..src_row_start + src_w * 4];

            for j in 0..dst_w {
                let src_x = ((j * src_w) / dst_w).min(src_w - 1);
                unsafe {
                    *dst_row.as_mut_ptr().add(j * 4).cast::<u32>() = 
                        *src_row.as_ptr().add(src_x * 4).cast::<u32>();
                }
            }
        });
}

fn quality_to_bitrate(quality: u8, width: i32, height: i32) -> u32 {
    let pixels = f64::from(width * height);
    let base_bps = pixels * 3.8;
    let scale = 4.0 * (0.9_f64).powf(f64::from(quality));
    (base_bps * scale) as u32
}

fn get_screen_dimensions() -> (i32, i32) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{
            GetSystemMetrics, SM_CXSCREEN, SM_CXVIRTUALSCREEN, SM_CYSCREEN, SM_CYVIRTUALSCREEN,
        };
        unsafe {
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
