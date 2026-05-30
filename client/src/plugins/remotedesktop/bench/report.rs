use std::time::Duration;

pub struct FrameMetric {
    pub _seq: u64,
    pub is_keyframe: bool,
    pub size_bytes: usize,
    pub capture_time_us: u128,
    pub yuv_time_us: u128,
    pub encode_time_us: u128,
    pub total_time_us: u128,
}

pub fn print_summary_report(
    metrics: &[FrameMetric],
    elapsed: Duration,
    w: i32,
    h: i32,
    p_w: u32,
    p_h: u32,
    use_dxgi: bool,
    _is_linux: bool,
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
        if cfg!(target_os = "macos") {
            "\x1b[1;32mCGDisplayCreateImage + Dynamic Cursor Blending (SOTA)\x1b[0m"
        } else if _is_linux {
            "\x1b[1;32mX11 MIT-SHM + XFixes (SOTA)\x1b[0m"
        } else {
            "\x1b[1;33mGDI BitBlt (Fallback)\x1b[0m"
        }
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
