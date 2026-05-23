use anyhow::Result;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[cfg(windows)]
use windows::Win32::Media::{timeBeginPeriod, timeEndPeriod};

struct AudioMetric {
    _seq: usize,
    original_size: usize,
    compressed_size: usize,
    accumulate_time_us: u128,
    compress_time_us: u128,
}

pub fn run_benchmark(
    device_name: Option<String>,
    duration_secs: u64,
    use_output_device: bool,
) -> Result<()> {
    println!("\x1b[1;36m============================================================\x1b[0m");
    println!("\x1b[1;35m            CUMSTER AUDIO HEADLESS PERFORMANCE BENCHMARK    \x1b[0m");
    println!("\x1b[1;36m============================================================\x1b[0m");

    #[cfg(windows)]
    unsafe {
        let _ = timeBeginPeriod(1);
    }

    // 1. Enumerate and Select Audio Device
    println!("\x1b[1;33m[1/4] Detecting Audio Devices...\x1b[0m");
    let host = cpal::default_host();
    
    // Print all available devices for diagnostics
    println!("  Available Input Devices:");
    if let Ok(input_devices) = host.input_devices() {
        let mut count = 0;
        for dev in input_devices {
            if let Ok(name) = dev.name() {
                println!("    * [{}] {}", count, name);
                count += 1;
            }
        }
        if count == 0 {
            println!("    * None");
        }
    }
    
    println!("  Available Output Devices:");
    if let Ok(output_devices) = host.output_devices() {
        let mut count = 0;
        for dev in output_devices {
            if let Ok(name) = dev.name() {
                println!("    * [{}] {}", count, name);
                count += 1;
            }
        }
        if count == 0 {
            println!("    * None");
        }
    }

    let device = if let Some(ref target_name) = device_name {
        let mut found = None;
        if let Ok(devs) = host.input_devices() {
            for dev in devs {
                if let Ok(name) = dev.name() {
                    if name.contains(target_name) || target_name.contains(&name) {
                        found = Some(dev);
                        break;
                    }
                }
            }
        }
        if found.is_none() {
            if let Ok(devs) = host.output_devices() {
                for dev in devs {
                    if let Ok(name) = dev.name() {
                        if name.contains(target_name) || target_name.contains(&name) {
                            found = Some(dev);
                            break;
                        }
                    }
                }
            }
        }
        match found {
            Some(d) => d,
            None => {
                #[cfg(windows)]
                unsafe {
                    let _ = timeEndPeriod(1);
                }
                anyhow::bail!("Requested audio device '{}' not found.", target_name);
            }
        }
    } else {
        let default_device = if use_output_device {
            host.default_output_device()
        } else {
            host.default_input_device()
        };
        match default_device {
            Some(d) => d,
            None => {
                #[cfg(windows)]
                unsafe {
                    let _ = timeEndPeriod(1);
                }
                anyhow::bail!(
                    "No default {} audio device detected on this system.",
                    if use_output_device { "output" } else { "input" }
                );
            }
        }
    };

    let active_name = device.name().unwrap_or_else(|_| "Unknown Device".to_string());
    println!("  -> Selected Device: \x1b[1;32m{}\x1b[0m", active_name);

    // 2. Fetch and Print Device Configuration
    println!("\x1b[1;33m[2/4] Configuring Audio Stream...\x1b[0m");
    let config = if use_output_device {
        device.default_output_config().or_else(|_| device.default_input_config())
    } else {
        device.default_input_config().or_else(|_| device.default_output_config())
    };

    let config = match config {
        Ok(c) => c,
        Err(e) => {
            #[cfg(windows)]
            unsafe {
                let _ = timeEndPeriod(1);
            }
            anyhow::bail!("Failed to retrieve default audio device config: {}", e);
        }
    };

    let sample_rate = config.sample_rate().0;
    let channels = config.channels();
    let sample_format = config.sample_format();
    let stream_config: cpal::StreamConfig = config.into();

    let factor = (sample_rate / 16000).max(1) as usize;
    let target_sample_rate = sample_rate / factor as u32;

    println!("    * Device Format: {} Hz | {} Channels | {:?}", sample_rate, channels, sample_format);
    println!("    * Stream Format: {} Hz | 1 Channels (Mono) | I16", target_sample_rate);

    // 3. Initialize Benchmark Capture and Processing Channels
    println!("\x1b[1;33m[3/4] Initializing Capture Pipeline...\x1b[0m");
    let (raw_tx, raw_rx) = std::sync::mpsc::channel::<Vec<u8>>();
    let metrics = Arc::new(Mutex::new(Vec::new()));
    let metrics_clone = metrics.clone();

    // Spawn dedicated compression profiling thread
    let compressor_thread = std::thread::spawn(move || {
        use std::io::Write;
        let mut accumulator = Vec::new();
        let flush_threshold = 4096; // 4KB buffer for low-latency transmission
        let mut seq = 0;
        let mut accum_start = Instant::now();

        while let Ok(raw_data) = raw_rx.recv() {
            if raw_data.is_empty() {
                break; // Stop signal
            }
            accumulator.extend_from_slice(&raw_data);

            if accumulator.len() >= flush_threshold {
                let accum_elapsed = accum_start.elapsed().as_micros();
                let compress_start = Instant::now();

                let mut encoder =
                    flate2::write::ZlibEncoder::new(Vec::with_capacity(1024), flate2::Compression::fast());
                
                if encoder.write_all(&accumulator).is_ok() {
                    if let Ok(compressed) = encoder.finish() {
                        let compress_elapsed = compress_start.elapsed().as_micros();
                        let original_len = accumulator.len();
                        let compressed_len = compressed.len();

                        let mut lock = metrics_clone.lock().unwrap();
                        lock.push(AudioMetric {
                            _seq: seq,
                            original_size: original_len,
                            compressed_size: compressed_len,
                            accumulate_time_us: accum_elapsed,
                            compress_time_us: compress_elapsed,
                        });

                        let savings = (1.0 - (compressed_len as f64 / original_len as f64)) * 100.0;
                        print!(
                            "\r  -> Chunk #{:03} | Accum: {:5.1}ms | Compress: {:5.2}ms | Savings: {:5.1}% | Ratio: {:.1}:1",
                            seq,
                            accum_elapsed as f64 / 1000.0,
                            compress_elapsed as f64 / 1000.0,
                            savings,
                            original_len as f64 / compressed_len.max(1) as f64
                        );
                        let _ = std::io::Write::flush(&mut std::io::stdout());
                        seq += 1;
                    }
                }
                accumulator.clear();
                accum_start = Instant::now();
            }
        }
    });

    // 4. Start Capture Stream & Sleep for Duration
    println!(
        "\x1b[1;33m[4/4] Starting Headless Audio Capture (Duration: {}s)...\x1b[0m",
        duration_secs
    );

    let err_fn = |err| tracing::error!("An error occurred on the audio stream: {}", err);
    let stream_res = match sample_format {
        cpal::SampleFormat::F32 => {
            let raw_tx = raw_tx.clone();
            device.build_input_stream(
                &stream_config,
                move |data: &[f32], _: &cpal::InputCallbackInfo| {
                    let chunk_size = channels as usize * factor;
                    let divisor = chunk_size as f32;
                    let mut downmixed_bytes = Vec::with_capacity((data.len() / chunk_size) * 2);
                    for frame in data.chunks_exact(chunk_size) {
                        let avg: f32 = frame.iter().sum::<f32>() / divisor;
                        let sample_i16 = (avg.clamp(-1.0, 1.0) * 32767.0) as i16;
                        downmixed_bytes.extend_from_slice(&sample_i16.to_le_bytes());
                    }
                    let _ = raw_tx.send(downmixed_bytes);
                },
                err_fn,
                None,
            )
        }
        cpal::SampleFormat::I16 => {
            let raw_tx = raw_tx.clone();
            device.build_input_stream(
                &stream_config,
                move |data: &[i16], _: &cpal::InputCallbackInfo| {
                    let chunk_size = channels as usize * factor;
                    let divisor = chunk_size as i32;
                    let mut downmixed_bytes = Vec::with_capacity((data.len() / chunk_size) * 2);
                    for frame in data.chunks_exact(chunk_size) {
                        let avg: i32 = frame.iter().map(|&x| x as i32).sum::<i32>() / divisor;
                        downmixed_bytes.extend_from_slice(&(avg as i16).to_le_bytes());
                    }
                    let _ = raw_tx.send(downmixed_bytes);
                },
                err_fn,
                None,
            )
        }
        _ => {
            #[cfg(windows)]
            unsafe {
                let _ = timeEndPeriod(1);
            }
            anyhow::bail!("Unsupported audio format: {:?}", sample_format);
        }
    };

    let stream = match stream_res {
        Ok(s) => s,
        Err(e) => {
            #[cfg(windows)]
            unsafe {
                let _ = timeEndPeriod(1);
            }
            anyhow::bail!("Failed to build audio input stream: {}", e);
        }
    };

    let benchmark_start = Instant::now();
    stream.play()?;

    std::thread::sleep(Duration::from_secs(duration_secs));

    // Cleanup and Shutdown stream & threads
    drop(stream);
    let _ = raw_tx.send(Vec::new()); // send empty buffer to exit compressor thread
    let _ = compressor_thread.join();

    #[cfg(windows)]
    unsafe {
        let _ = timeEndPeriod(1);
    }

    println!("\n\x1b[1;32mAudio capture completed successfully!\x1b[0m\n");

    // 5. Compile and Print Performance Report
    let elapsed = benchmark_start.elapsed();
    let collected_metrics = metrics.lock().unwrap();
    print_summary_report(&collected_metrics, elapsed, &active_name, sample_rate, target_sample_rate, channels, &sample_format);

    Ok(())
}

fn print_summary_report(
    metrics: &[AudioMetric],
    elapsed: Duration,
    device_name: &str,
    sample_rate: u32,
    target_sample_rate: u32,
    channels: u16,
    format: &cpal::SampleFormat,
) {
    if metrics.is_empty() {
        println!("\x1b[1;31mNo audio chunks were compressed during the benchmark. Try increasing duration or speaking into the mic.\x1b[0m");
        return;
    }

    let total_chunks = metrics.len();
    let total_original_bytes: usize = metrics.iter().map(|m| m.original_size).sum();
    let total_compressed_bytes: usize = metrics.iter().map(|m| m.compressed_size).sum();

    let total_orig_mb = total_original_bytes as f64 / (1024.0 * 1024.0);
    let total_comp_mb = total_compressed_bytes as f64 / (1024.0 * 1024.0);
    
    let compression_ratio = total_orig_mb / total_comp_mb.max(0.0001);
    let savings = (1.0 - (total_comp_mb / total_orig_mb.max(0.0001))) * 100.0;
    
    let throughput_kbps = (total_compressed_bytes as f64 * 8.0 / 1000.0) / elapsed.as_secs_f64();
    let raw_throughput_kbps = (total_original_bytes as f64 * 8.0 / 1000.0) / elapsed.as_secs_f64();

    // High precision stats
    let (mut compress_min, mut compress_max, mut compress_sum) = (u128::MAX, 0u128, 0u128);
    let (mut accum_min, mut accum_max, mut accum_sum) = (u128::MAX, 0u128, 0u128);

    for m in metrics {
        compress_min = compress_min.min(m.compress_time_us);
        compress_max = compress_max.max(m.compress_time_us);
        compress_sum += m.compress_time_us;

        accum_min = accum_min.min(m.accumulate_time_us);
        accum_max = accum_max.max(m.accumulate_time_us);
        accum_sum += m.accumulate_time_us;
    }

    let to_ms = |us: u128| us as f64 / 1000.0;

    println!("\x1b[1;36m============================================================\x1b[0m");
    println!("\x1b[1;35m             CUMSTER AUDIO PERFORMANCE BENCHMARK REPORT     \x1b[0m");
    println!("\x1b[1;36m============================================================\x1b[0m");
    println!("[Device Name]  {}", device_name);
    println!("[Device Config] {} Hz | {} Channels | Format: {:?}", sample_rate, channels, format);
    println!("[Stream Config] {} Hz | 1 Channels (Mono) | Format: I16 (Optimized)", target_sample_rate);
    println!("[Execution]    Time elapsed: {:.2}s", elapsed.as_secs_f64());
    println!();
    println!("\x1b[1;33m--- Pipeline Latency Profile ---\x1b[0m");
    println!(
        "* Accumulate (4KB):  Min: {:5.2}ms | Max: {:5.2}ms | Avg: {:5.2}ms",
        to_ms(accum_min),
        to_ms(accum_max),
        to_ms(accum_sum) / total_chunks as f64
    );
    println!(
        "* Zlib Compression:  Min: {:5.2}ms | Max: {:5.2}ms | Avg: {:5.2}ms",
        to_ms(compress_min),
        to_ms(compress_max),
        to_ms(compress_sum) / total_chunks as f64
    );
    println!();
    println!("\x1b[1;33m--- Compression & Data Efficiency ---\x1b[0m");
    println!("* Total Chunks:      {}", total_chunks);
    println!("* Uncompressed Data: {:.3} MB", total_orig_mb);
    println!("* Compressed Data:   {:.3} MB", total_comp_mb);
    println!("* Compression Ratio: \x1b[1;32m{:.2}:1\x1b[0m", compression_ratio);
    println!("* Bandwidth Savings: \x1b[1;32m{:.1}%\x1b[0m", savings);
    println!(
        "* Raw Stream Bitrate: {:.2} kbps",
        raw_throughput_kbps
    );
    println!(
        "* Encoded Bitrate:    \x1b[1;32m{:.2} kbps\x1b[0m",
        throughput_kbps
    );
    println!("\x1b[1;36m============================================================\x1b[0m");
}
