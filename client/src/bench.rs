use anyhow::Result;
use std::sync::Arc;
use tokio::sync::mpsc;
use shared::network::create_client_endpoint;
use crate::config;
use crate::sys;
use crate::plugins;

pub async fn handle_benchmark_args(args: &[String]) -> Result<bool> {
    if args.iter().any(|arg| arg == "--bench" || arg == "-b") {
        let mut monitor: u8 = 0;
        let mut fps: u8 = 30;
        let mut quality: u8 = 23;
        let mut duration: u64 = 10;
        let mut width: u32 = 0;
        let mut height: u32 = 0;
        let mut force = false;

        let mut i = 1;
        while i < args.len() {
            match args[i].as_str() {
                "--monitor" | "-m" => {
                    if i + 1 < args.len() {
                        if let Ok(v) = args[i + 1].parse() {
                            monitor = v;
                        }
                        i += 1;
                    }
                }
                "--fps" | "-f" => {
                    if i + 1 < args.len() {
                        if let Ok(v) = args[i + 1].parse() {
                            fps = v;
                        }
                        i += 1;
                    }
                }
                "--quality" | "-q" => {
                    if i + 1 < args.len() {
                        if let Ok(v) = args[i + 1].parse() {
                            quality = v;
                        }
                        i += 1;
                    }
                }
                "--duration" | "-d" => {
                    if i + 1 < args.len() {
                        if let Ok(v) = args[i + 1].parse() {
                            duration = v;
                        }
                        i += 1;
                    }
                }
                "--width" | "-w" => {
                    if i + 1 < args.len() {
                        if let Ok(v) = args[i + 1].parse() {
                            width = v;
                        }
                        i += 1;
                    }
                }
                "--height" | "-h" => {
                    if i + 1 < args.len() {
                        if let Ok(v) = args[i + 1].parse() {
                            height = v;
                        }
                        i += 1;
                    }
                }
                "--force" => {
                    force = true;
                }
                _ => {}
            }
            i += 1;
        }

        plugins::remotedesktop::bench::run_benchmark(
            monitor,
            fps,
            quality,
            duration,
            width,
            height,
            force,
        )?;
        return Ok(true);
    }

    if args.iter().any(|arg| arg == "--bench-webcam" || arg == "-bw") {
        let mut device_index: u32 = 0;
        let mut fps: u32 = 30;
        let mut duration: u64 = 10;
        let mut width: u32 = 640;
        let mut height: u32 = 480;

        let mut i = 1;
        while i < args.len() {
            match args[i].as_str() {
                "--device" | "-dev" => {
                    if i + 1 < args.len() {
                        if let Ok(v) = args[i + 1].parse() {
                            device_index = v;
                        }
                        i += 1;
                    }
                }
                "--fps" | "-f" => {
                    if i + 1 < args.len() {
                        if let Ok(v) = args[i + 1].parse() {
                            fps = v;
                        }
                        i += 1;
                    }
                }
                "--duration" | "-d" => {
                    if i + 1 < args.len() {
                        if let Ok(v) = args[i + 1].parse() {
                            duration = v;
                        }
                        i += 1;
                    }
                }
                "--width" | "-w" => {
                    if i + 1 < args.len() {
                        if let Ok(v) = args[i + 1].parse() {
                            width = v;
                        }
                        i += 1;
                    }
                }
                "--height" | "-h" => {
                    if i + 1 < args.len() {
                        if let Ok(v) = args[i + 1].parse() {
                            height = v;
                        }
                        i += 1;
                    }
                }
                _ => {}
            }
            i += 1;
        }

        if let Err(e) = plugins::webcam::bench::run_benchmark(
            device_index,
            fps,
            duration,
            width,
            height,
        ) {
            eprintln!("\x1b[1;31mError: Webcam benchmark failed: {}\x1b[0m", e);
            std::process::exit(1);
        }
        return Ok(true);
    }

    if args.iter().any(|arg| arg == "--bench-audio" || arg == "-ba") {
        let mut device_name: Option<String> = None;
        let mut duration: u64 = 10;
        let mut use_output = false;
        let mut dummy_type: Option<String> = None;

        let mut i = 1;
        while i < args.len() {
            match args[i].as_str() {
                "--device" | "-dev" => {
                    if i + 1 < args.len() {
                        device_name = Some(args[i + 1].clone());
                        i += 1;
                    }
                }
                "--duration" | "-d" => {
                    if i + 1 < args.len() {
                        if let Ok(v) = args[i + 1].parse() {
                            duration = v;
                        }
                        i += 1;
                    }
                }
                "--output-device" | "-out" => {
                    use_output = true;
                }
                "--dummy" | "-dum" => {
                    if i + 1 < args.len() {
                        dummy_type = Some(args[i + 1].clone());
                        i += 1;
                    }
                }
                _ => {}
            }
            i += 1;
        }

        if let Err(e) = plugins::audio::bench::run_benchmark(
            device_name,
            duration,
            use_output,
            dummy_type,
        ) {
            eprintln!("\x1b[1;31mError: Audio benchmark failed: {}\x1b[0m", e);
            std::process::exit(1);
        }
        return Ok(true);
    }

    if args.iter().any(|arg| arg == "--bench-network" || arg == "-bn") {
        let mut ping_count: u32 = 20;
        let mut chunk_count: u32 = 10;
        let mut chunk_size: u32 = 512 * 1024; // 512KB

        let mut i = 1;
        while i < args.len() {
            match args[i].as_str() {
                "--ping-count" | "-pc" => {
                    if i + 1 < args.len() {
                        if let Ok(v) = args[i + 1].parse() {
                            ping_count = v;
                        }
                        i += 1;
                    }
                }
                "--chunk-count" | "-cc" => {
                    if i + 1 < args.len() {
                        if let Ok(v) = args[i + 1].parse() {
                            chunk_count = v;
                        }
                        i += 1;
                    }
                }
                "--chunk-size" | "-cs" => {
                    if i + 1 < args.len() {
                        if let Ok(v) = args[i + 1].parse() {
                            chunk_size = v;
                        }
                        i += 1;
                    }
                }
                _ => {}
            }
            i += 1;
        }

        if let Err(e) = run_headless_benchmark(ping_count, chunk_count, chunk_size).await {
            eprintln!("\x1b[1;31mError: Network benchmark failed: {}\x1b[0m", e);
            std::process::exit(1);
        }
        return Ok(true);
    }

    Ok(false)
}

pub async fn run_headless_benchmark(ping_count: u32, chunk_count: u32, chunk_size: u32) -> Result<()> {
    let cfg = config::Config::load()?;
    let ca_cert = include_bytes!("../../certs/ca_cert.der");
    let client_cert = include_bytes!("../../certs/client_cert.der");
    let client_key = include_bytes!("../../certs/client_key.der");

    let endpoint = create_client_endpoint(cfg.bind_addr, ca_cert, client_cert, client_key)?;

    println!("\x1b[90mConnecting to server at {}...\x1b[0m", cfg.server_addr);
    let connecting = endpoint.connect(cfg.server_addr, &cfg.server_name)?;
    let connection = connecting.await?;

    // Perform standard handshake (Authenticate & Identify)
    let mut send = connection.open_uni().await?;
    let info = tokio::task::spawn_blocking(sys::gather_info).await?;
    let encoded_info = bincode::serialize(&info)?;
    shared::protocol::framing::write_frame_finish(&mut send, &encoded_info).await?;
    let _ = send.stopped().await;

    // Receive check-in response from server (ignoring tasks, but mandatory to finish the protocol handshake)
    let mut recv_checkin = connection.accept_uni().await?;
    let checkin_buf = shared::protocol::framing::read_frame_required(&mut recv_checkin).await?;
    let _checkin: shared::models::client::ServerCheckinResponse = bincode::deserialize(&checkin_buf)?;

    println!("\x1b[90mConnected & Authenticated! Starting standalone benchmark...\x1b[0m");

    let connection_clone = connection.clone();
    let (ping_tx, mut ping_rx) = mpsc::channel(100);
    let (upload_tx, upload_rx) = tokio::sync::oneshot::channel();
    let (download_tx, mut download_rx) = mpsc::channel::<u32>(100);

    let u_tx_mutex = Arc::new(tokio::sync::Mutex::new(Some(upload_tx)));

    // Register headless download channel globally
    {
        let mut lock = plugins::network_bench::DOWNLOAD_CHANNEL.lock().unwrap();
        *lock = Some(download_tx);
    }

    let reader_handle = tokio::spawn(async move {
        while let Ok(mut recv) = connection_clone.accept_uni().await {
            let p_tx = ping_tx.clone();
            let u_tx = u_tx_mutex.clone();
            tokio::spawn(async move {
                while let Ok(Some(buf)) = shared::protocol::framing::read_frame(&mut recv).await {
                    if let Ok(pm) = bincode::deserialize::<shared::protocol::command::PluginMessage>(&buf) {
                        if pm.plugin_id == shared::protocol::command::PLUGIN_NETWORK_BENCH {
                            if pm.action_id == 122 { // ACTION_NET_BENCH_DOWNLOAD_STREAM_START
                                let tx = {
                                    let lock = plugins::network_bench::DOWNLOAD_CHANNEL.lock().unwrap();
                                    lock.clone()
                                };
                                if let Some(tx) = tx {
                                    let mut buffer = [0u8; 65536];
                                    while let Ok(Some(n)) = recv.read(&mut buffer).await {
                                        if tx.send(n as u32).await.is_err() {
                                            break;
                                        }
                                    }
                                }
                                break;
                            } else if let Ok(resp) = bincode::deserialize::<shared::models::network_bench::NetworkBenchResponse>(&pm.payload) {
                                match resp {
                                    shared::models::network_bench::NetworkBenchResponse::PingEcho { seq, timestamp_ms } => {
                                        let _ = p_tx.send((seq, timestamp_ms)).await;
                                    }
                                    shared::models::network_bench::NetworkBenchResponse::UploadFinished { bytes_received, duration_ms, upload_mbps } => {
                                        if let Some(tx) = u_tx.lock().await.take() {
                                            let _ = tx.send(shared::models::network_bench::NetworkBenchResponse::UploadFinished {
                                                bytes_received,
                                                duration_ms,
                                                upload_mbps,
                                            });
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                }
            });
        }
    });

    let run_res = plugins::network_bench::run_benchmark_core(
        connection.clone(),
        ping_count,
        chunk_count,
        chunk_size,
        true, // is_headless
        &mut ping_rx,
        upload_rx,
        &mut download_rx,
    ).await;

    // Clear global download channel
    {
        let mut lock = plugins::network_bench::DOWNLOAD_CHANNEL.lock().unwrap();
        *lock = None;
    }

    run_res?;

    reader_handle.abort();
    connection.close(0u32.into(), b"bench_complete");
    let _ = endpoint.wait_idle().await;

    Ok(())
}
