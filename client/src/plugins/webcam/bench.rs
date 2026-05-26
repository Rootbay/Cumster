use anyhow::Result;
use openh264::encoder::{Encoder, EncoderConfig, RateControlMode, UsageType};
use std::time::{Duration, Instant};
use crate::plugins::remotedesktop::Yuv420Planes;

#[cfg(windows)]
use windows::Win32::Media::{timeBeginPeriod, timeEndPeriod};

enum WebcamSource {
    Physical(escapi::Device),
    Mock {
        width: u32,
        height: u32,
        frame_idx: u64,
        buffer: Vec<u8>,
    },
}

fn generate_mock_frame(width: u32, height: u32, frame_idx: u64, buffer: &mut [u8]) {
    let w = width as i32;
    let h = height as i32;
    let t = frame_idx as f64 * 0.05;
    
    let t_cos = t.cos();
    let t_sin = t.sin();
    let t_cos_1_5 = (t * 1.5).cos();

    let ball_r = 45.0;
    let cx = (w as f64 / 2.0) + (w as f64 / 3.0) * t_cos;
    let cy = (h as f64 / 2.0) + (h as f64 / 3.0) * t_sin;

    let b_base = t_sin * 40.0;
    let g_base = t_cos * 40.0;
    let r_base = t_cos_1_5 * 30.0;

    let w_inv = 1.0 / w as f64;
    let h_inv = 1.0 / h as f64;
    let wh_inv = 1.0 / (w + h) as f64;

    for y in 0..h {
        let y_f = y as f64;
        let row_offset = (y as usize * w as usize) * 4;
        let g_val = (((y_f * h_inv) * 220.0 + g_base).clamp(0.0, 255.0)) as u8;

        for x in 0..w {
            let x_f = x as f64;
            let pixel_offset = row_offset + (x as usize * 4);
            
            let dx = x_f - cx;
            let dy = y_f - cy;
            let dist_sq = dx * dx + dy * dy;
            
            if dist_sq < ball_r * ball_r {
                buffer[pixel_offset] = 0;                     // B
                buffer[pixel_offset + 1] = 180;               // G
                buffer[pixel_offset + 2] = 255;               // R
                buffer[pixel_offset + 3] = 255;               // A
            } else {
                let b = (((x_f * w_inv) * 220.0 + b_base).clamp(0.0, 255.0)) as u8;
                let r = ((((x_f + y_f) * wh_inv) * 140.0 + r_base).clamp(0.0, 255.0)) as u8;
                
                buffer[pixel_offset] = b;
                buffer[pixel_offset + 1] = g_val;
                buffer[pixel_offset + 2] = r;
                buffer[pixel_offset + 3] = 255;
            }
        }
    }
}

struct FrameMetric {
    _seq: u64,
    is_keyframe: bool,
    size_bytes: usize,
    capture_time_us: u128,
    yuv_time_us: u128,
    encode_time_us: u128,
    total_time_us: u128,
}

pub fn run_benchmark(
    device_index: u32,
    target_fps: u32,
    duration_secs: u64,
    width: u32,
    height: u32,
) -> Result<()> {
    println!("\x1b[1;36m============================================================\x1b[0m");
    println!("\x1b[1;35m           CUMSTER WEBCAM HEADLESS PERFORMANCE BENCHMARK    \x1b[0m");
    println!("\x1b[1;36m============================================================\x1b[0m");

    #[cfg(windows)]
    unsafe {
        let _ = timeBeginPeriod(1);
    }

    // 1. Enumerate Webcam Devices
    println!("\x1b[1;33m[1/4] Detecting Webcam Devices...\x1b[0m");
    let count = escapi::num_devices();
    let mut is_mock = false;
    let mut camera_name = "Virtual Device".to_string();

    let mut camera = if count == 0 {
        println!("\x1b[1;33m  [!] No physical webcam detected on this system!\x1b[0m");
        println!("\x1b[1;32m  [!] Seamlessly falling back to High-Fidelity Mock Webcam Mode!\x1b[0m");
        is_mock = true;
        WebcamSource::Mock {
            width,
            height,
            frame_idx: 0,
            buffer: vec![0u8; (width * height * 4) as usize],
        }
    } else {
        println!("  Found {} webcam device(s):", count);
        for i in 0..count {
            let name = match escapi::init(i, 640, 480, 1) {
                Ok(device) => device.name(),
                Err(_) => format!("Camera {i}"),
            };
            println!("    * Device #{}: {}", i, name);
        }

        if device_index >= count as u32 {
            #[cfg(windows)]
            unsafe {
                let _ = timeEndPeriod(1);
            }
            anyhow::bail!(
                "Selected device index #{} is out of bounds (max available index is {}).",
                device_index,
                count - 1
            );
        }

        // 2. Initialize Webcam Device
        println!("\x1b[1;33m[2/4] Initializing Selected Webcam Device...\x1b[0m");
        println!("  -> Device: #{}, Format: {}x{} @ {} FPS", device_index, width, height, target_fps);
        
        match escapi::init(device_index as usize, width, height, u64::from(target_fps.max(1))) {
            Ok(cam) => {
                camera_name = cam.name();
                println!("  -> \x1b[1;32mWebcam initialized successfully\x1b[0m: {}", camera_name);
                WebcamSource::Physical(cam)
            }
            Err(e) => {
                println!("\x1b[1;33m  -> Failed to initialize camera: {}. Falling back to Mock Webcam Mode.\x1b[0m", e);
                is_mock = true;
                WebcamSource::Mock {
                    width,
                    height,
                    frame_idx: 0,
                    buffer: vec![0u8; (width * height * 4) as usize],
                }
            }
        }
    };

    // 3. Setup H.264 Encoder
    println!("\x1b[1;33m[3/4] Configuring H.264 Encoder...\x1b[0m");
    let bitrate = (width * height) as f32 * 3.8 * 0.5; // Match WebcamPlugin moderate bitrate logic
    let config = EncoderConfig::new()
        .set_bitrate_bps(bitrate as u32)
        .max_frame_rate(target_fps as f32)
        .rate_control_mode(RateControlMode::Bitrate)
        .usage_type(UsageType::CameraVideoRealTime)
        .enable_skip_frame(true);

    let api = openh264::OpenH264API::from_source();
    let mut encoder = Encoder::with_api_config(api, config)?;
    println!(
        "  * Rate Control: Bitrate (Target: {:.2} Mbps)",
        bitrate as f64 / 1_000_000.0
    );

    // 4. Run Headless Webcam Capture & Encode Benchmark Loop
    println!(
        "\x1b[1;33m[4/4] Starting Headless Benchmark Loop (Duration: {}s, Target: {} FPS)...\x1b[0m",
        duration_secs, target_fps
    );

    let benchmark_start = Instant::now();
    let duration = Duration::from_secs(duration_secs);
    let mut frame_count: u64 = 0;

    let mut yuv_planes = Yuv420Planes::new(width as usize, height as usize);
    let mut metrics: Vec<FrameMetric> = Vec::new();
    let mut nal_buf = Vec::with_capacity(256 * 1024);

    let frame_interval = Duration::from_micros(1_000_000 / u64::from(target_fps).max(1));

    while benchmark_start.elapsed() < duration {
        let frame_start = Instant::now();

        // Enforce I-frame every 2 seconds or on first frame
        let is_keyframe = frame_count == 0 || frame_count.is_multiple_of(u64::from(target_fps) * 2);
        if is_keyframe {
            encoder.force_intra_frame();
        }

        // Capture phase
        let cap_start = Instant::now();
        let pixels = match &mut camera {
            WebcamSource::Physical(cam) => match cam.capture() {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("\nWebcam capture failed: {}", e);
                    break;
                }
            },
            WebcamSource::Mock { width, height, frame_idx, buffer } => {
                generate_mock_frame(*width, *height, *frame_idx, buffer);
                *frame_idx += 1;
                buffer
            }
        };
        let capture_elapsed = cap_start.elapsed();

        // YUV conversion phase
        let yuv_start = Instant::now();
        yuv_planes.from_bgra(pixels);
        let yuv_elapsed = yuv_start.elapsed();

        // Encode phase
        let enc_start = Instant::now();
        let mut nal_size = 0;
        let mut actual_is_keyframe = false;

        match encoder.encode(&yuv_planes) {
            Ok(bitstream) => {
                let frame_type = bitstream.frame_type();
                actual_is_keyframe = frame_type == openh264::encoder::FrameType::IDR
                    || frame_type == openh264::encoder::FrameType::I;
                
                nal_buf.clear();
                bitstream.write_vec(&mut nal_buf);
                nal_size = nal_buf.len();
            }
            Err(e) => {
                eprintln!("\nEncoder error: {}", e);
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

    #[cfg(windows)]
    unsafe {
        let _ = timeEndPeriod(1);
    }

    // 5. Compile and print Report Summary
    print_summary_report(
        &metrics,
        benchmark_start.elapsed(),
        width as i32,
        height as i32,
        &camera_name,
        is_mock,
    );

    Ok(())
}

fn print_summary_report(
    metrics: &[FrameMetric],
    elapsed: Duration,
    w: i32,
    h: i32,
    device_name: &str,
    is_mock: bool,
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

    let raw_frame_size = (w * h * 4) as f64; // Raw BGRA 32bpp from escapi
    let raw_total_mb = (raw_frame_size * total_frames as f64) / (1024.0 * 1024.0);
    let compression_ratio = raw_total_mb / total_size_mb;

    println!("\x1b[1;36m============================================================\x1b[0m");
    println!("\x1b[1;35m             CUMSTER WEBCAM PERFORMANCE BENCHMARK REPORT    \x1b[0m");
    println!("\x1b[1;36m============================================================\x1b[0m");
    println!("[Backend]    {}", if is_mock { "Mock Webcam Emulation (Dynamic Procedural Feed)" } else { "escapi (Windows DirectShow / Media Foundation)" });
    println!("[Device]     {}", if is_mock { "Virtual Device" } else { device_name });
    println!("[Resolution] {}x{}", w, h);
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
