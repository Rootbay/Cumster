use super::Plugin;
use anyhow::{Context, Result};
use async_trait::async_trait;
use shared::models::network_bench::{NetworkBenchAction, NetworkBenchResponse};
use shared::protocol::response::{ClientResponse, ResponseStatus};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::{mpsc, oneshot, RwLock};

pub static DOWNLOAD_CHANNEL: Mutex<Option<mpsc::Sender<u32>>> = Mutex::new(None);


#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ResultSummary {
    pub rtt_min_ms: f64,
    pub rtt_max_ms: f64,
    pub rtt_avg_ms: f64,
    pub jitter_ms: f64,
    pub upload_mbps: f64,
    pub download_mbps: f64,
}


pub struct NetworkBenchPlugin {
    response_tx: mpsc::Sender<ClientResponse>,
    streaming_active: Arc<crate::plugins::StreamingState>,
    active_connection: Arc<RwLock<Option<quinn::Connection>>>,

    // Channels to route incoming bench packets to the active background benchmark task
    ping_tx: Arc<RwLock<Option<mpsc::Sender<(u32, u64)>>>>,
    upload_finished_tx: Arc<RwLock<Option<oneshot::Sender<NetworkBenchResponse>>>>,
    download_chunk_tx: Arc<RwLock<Option<mpsc::Sender<u32>>>>,
}

impl NetworkBenchPlugin {
    pub fn new(
        response_tx: mpsc::Sender<ClientResponse>,
        streaming_active: Arc<crate::plugins::StreamingState>,
        active_connection: Arc<RwLock<Option<quinn::Connection>>>,
    ) -> Self {
        Self {
            response_tx,
            streaming_active,
            active_connection,
            ping_tx: Arc::new(RwLock::new(None)),
            upload_finished_tx: Arc::new(RwLock::new(None)),
            download_chunk_tx: Arc::new(RwLock::new(None)),
        }
    }
}

#[async_trait]
impl Plugin for NetworkBenchPlugin {
    fn id(&self) -> u16 {
        shared::protocol::command::PLUGIN_NETWORK_BENCH
    }

    fn name(&self) -> &'static str {
        "network_bench"
    }

    async fn handle_message(&self, _action_id: u16, payload: &[u8]) -> Result<Option<Vec<u8>>> {
        let is_bench_active = self.streaming_active.bench.load(std::sync::atomic::Ordering::SeqCst);

        if !is_bench_active {
            // Attempt to deserialize incoming action (Start) only when benchmark is not already active
            if let Ok(action) = bincode::deserialize::<NetworkBenchAction>(payload) {
                match action {
                    NetworkBenchAction::Start {
                        ping_count,
                        chunk_count,
                        chunk_size,
                    } => {
                        let ping_count = if ping_count == 0 { 20 } else { ping_count };
                        let chunk_count = if chunk_count == 0 { 10 } else { chunk_count };
                        let chunk_size = if chunk_size == 0 {
                            512 * 1024
                        } else {
                            chunk_size
                        };

                        tracing::info!(
                            "Received network benchmark task: {} pings, {} chunks of {}B",
                            ping_count,
                            chunk_count,
                            chunk_size
                        );

                        // Signal that a benchmark is active, keeping the streaming loop alive
                        self.streaming_active
                            .bench
                            .store(true, std::sync::atomic::Ordering::SeqCst);

                        let active_conn = self.active_connection.clone();
                        let response_tx = self.response_tx.clone();
                        let streaming_active = self.streaming_active.clone();

                        // Create routing channels for the background task
                        let (p_tx, mut p_rx) = mpsc::channel(100);
                        let (u_tx, u_rx) = oneshot::channel();
                        let (d_tx, mut d_rx) = mpsc::channel(100);

                        *self.ping_tx.write().await = Some(p_tx);
                        *self.upload_finished_tx.write().await = Some(u_tx);
                        *self.download_chunk_tx.write().await = Some(d_tx.clone());

                        let self_ping_tx = self.ping_tx.clone();
                        let self_upload_tx = self.upload_finished_tx.clone();
                        let self_download_tx = self.download_chunk_tx.clone();

                        // Spawn the async benchmark loop in the background to avoid blocking dispatch
                        tokio::spawn(async move {
                            // Register global download channel
                            {
                                let mut lock = DOWNLOAD_CHANNEL.lock().unwrap_or_else(|e| e.into_inner());
                                *lock = Some(d_tx);
                            }

                            let result = async {
                                let conn = {
                                    let lock = active_conn.read().await;
                                    lock.clone()
                                        .context("Active QUIC connection not set in PluginManager")?
                                };

                                run_benchmark_core(
                                    conn,
                                    ping_count,
                                    chunk_count,
                                    chunk_size,
                                    false, // not headless (no stdout logs)
                                    &mut p_rx,
                                    u_rx,
                                    &mut d_rx,
                                )
                                .await
                            }
                            .await;

                            // Clear global download channel
                            {
                                let mut lock = DOWNLOAD_CHANNEL.lock().unwrap_or_else(|e| e.into_inner());
                                *lock = None;
                            }

                            // Clear routing channels once done
                            *self_ping_tx.write().await = None;
                            *self_upload_tx.write().await = None;
                            *self_download_tx.write().await = None;

                            // Stop streaming loop keeping connection alive
                            streaming_active
                                .bench
                                .store(false, std::sync::atomic::Ordering::SeqCst);

                            match result {
                                Ok(summary) => {
                                    tracing::info!(
                                        "Network benchmark task completed successfully. RTT: {:.2}ms, Upload: {:.2} Mbps, Download: {:.2} Mbps",
                                        summary.rtt_avg_ms, summary.upload_mbps, summary.download_mbps
                                    );
                                    if let Ok(data) = bincode::serialize(
                                        &NetworkBenchResponse::ResultSummary {
                                            rtt_min_ms: summary.rtt_min_ms,
                                            rtt_max_ms: summary.rtt_max_ms,
                                            rtt_avg_ms: summary.rtt_avg_ms,
                                            jitter_ms: summary.jitter_ms,
                                            upload_mbps: summary.upload_mbps,
                                            download_mbps: summary.download_mbps,
                                        },
                                    ) {
                                        let _ = response_tx
                                            .send(ClientResponse {
                                                origin_plugin_id:
                                                    shared::protocol::command::PLUGIN_NETWORK_BENCH,
                                                status: ResponseStatus::Success,
                                                message: Some("Network benchmark completed".to_string()),
                                                data: Some(data),
                                            })
                                            .await;
                                    }
                                }
                                Err(e) => {
                                    tracing::error!("Network benchmark task failed: {}", e);
                                    let _ = response_tx
                                        .send(ClientResponse {
                                            origin_plugin_id:
                                                shared::protocol::command::PLUGIN_NETWORK_BENCH,
                                            status: ResponseStatus::Error,
                                            message: Some(format!("Network benchmark failed: {}", e)),
                                            data: None,
                                        })
                                        .await;
                                }
                            }
                        });
                    }
                    _ => {
                        tracing::warn!("Unsupported action for NetworkBenchPlugin");
                    }
                }
            } else {
                tracing::warn!(
                    "Failed to deserialize network benchmark action of {} bytes",
                    payload.len()
                );
            }
        } else {
            // When a benchmark is active, only parse incoming data as response packages (PingEcho, UploadFinished, etc.)
            if let Ok(response) = bincode::deserialize::<NetworkBenchResponse>(payload) {
                match response {
                    NetworkBenchResponse::PingEcho { seq, timestamp_ms } => {
                        if let Some(ref tx) = *self.ping_tx.read().await {
                            let _ = tx.send((seq, timestamp_ms)).await;
                        }
                    }
                    NetworkBenchResponse::UploadFinished {
                        bytes_received,
                        duration_ms,
                        upload_mbps,
                    } => {
                        if let Some(tx) = self.upload_finished_tx.write().await.take() {
                            let _ = tx.send(NetworkBenchResponse::UploadFinished {
                                bytes_received,
                                duration_ms,
                                upload_mbps,
                            });
                        }
                    }
                    _ => {}
                }
            } else {
                tracing::warn!(
                    "Failed to deserialize network benchmark response of {} bytes",
                    payload.len()
                );
            }
        }

        Ok(None)
    }
}

/// The core benchmark execution engine, orchestrating the latency, upload, and download phases.
pub async fn run_benchmark_core(
    connection: quinn::Connection,
    ping_count: u32,
    chunk_count: u32,
    chunk_size: u32,
    is_headless: bool,
    ping_rx: &mut mpsc::Receiver<(u32, u64)>,
    upload_rx: oneshot::Receiver<NetworkBenchResponse>,
    download_rx: &mut mpsc::Receiver<u32>,
) -> Result<ResultSummary> {
    if is_headless {
        println!("\n\x1b[1;96m┌────────────────────────────────────────────────────────┐");
        println!("│              C U M S T E R   N E T W O R K             │");
        println!("│                 B E N C H M A R K                      │");
        println!("└────────────────────────────────────────────────────────┘\x1b[0m\n");
    }

    // --- Phase 1: Latency & Jitter (RTT) ---
    if is_headless {
        println!("  \x1b[1;95m[1/3] LATENCY & JITTER\x1b[0m");
    }

    let mut rtts = Vec::new();
    for seq in 0..ping_count {
        let timestamp_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64;

        let ping_action = NetworkBenchAction::Ping { seq, timestamp_ms };
        let payload = bincode::serialize(&ping_action)?;
        let response = ClientResponse {
            origin_plugin_id: shared::protocol::command::PLUGIN_NETWORK_BENCH,
            status: ResponseStatus::Success,
            message: None,
            data: Some(payload),
        };
        let encoded = bincode::serialize(&response)?;

        let start_time = Instant::now();
        let mut send_stream = connection.open_uni().await?;
        shared::protocol::framing::write_frame_finish(&mut send_stream, &encoded).await?;

        // Wait for response with a 1-second timeout
        let timeout_fut = tokio::time::sleep(Duration::from_millis(1000));
        tokio::pin!(timeout_fut);

        loop {
            tokio::select! {
                res = ping_rx.recv() => {
                    match res {
                        Some((resp_seq, _)) => {
                            if resp_seq == seq {
                                let rtt = start_time.elapsed().as_secs_f64() * 1000.0;
                                rtts.push(rtt);
                                break;
                            }
                        }
                        None => {
                            break; // Channel closed, stop waiting
                        }
                    }
                }
                _ = &mut timeout_fut => {
                    break;
                }
            }
        }

        if is_headless {
            print_progress_bar("Pinging server", seq + 1, ping_count);
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    let (rtt_min_ms, rtt_max_ms, rtt_avg_ms, jitter_ms) = if rtts.is_empty() {
        (0.0, 0.0, 0.0, 0.0)
    } else {
        let min = rtts.iter().copied().fold(f64::INFINITY, f64::min);
        let max = rtts.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let sum: f64 = rtts.iter().sum();
        let avg = sum / rtts.len() as f64;

        // Jitter calculation (average absolute difference between consecutive pings)
        let mut jitter_sum = 0.0;
        let mut count = 0;
        for i in 1..rtts.len() {
            jitter_sum += (rtts[i] - rtts[i - 1]).abs();
            count += 1;
        }
        let jitter = if count > 0 {
            jitter_sum / count as f64
        } else {
            0.0
        };
        (min, max, avg, jitter)
    };

    if is_headless {
        println!();
    }

    // --- Phase 2: Upload Throughput ---
    if is_headless {
        println!("  \x1b[1;95m[2/3] UPLOAD THROUGHPUT\x1b[0m");
    }

    let mut send = connection.open_uni().await?;
    let start_action = NetworkBenchAction::UploadStart {
        total_chunks: chunk_count,
        chunk_size,
    };
    let start_payload = bincode::serialize(&start_action)?;
    let response = ClientResponse {
        origin_plugin_id: shared::protocol::command::PLUGIN_NETWORK_BENCH,
        status: ResponseStatus::Success,
        message: None,
        data: Some(start_payload),
    };
    let encoded = bincode::serialize(&response)?;
    shared::protocol::framing::write_frame(&mut send, &encoded).await?;

    let dummy_data = [0u8; 65536];
    let upload_start = Instant::now();
    let total_bytes = chunk_count as u64 * chunk_size as u64;
    let mut bytes_sent = 0u64;

    while bytes_sent < total_bytes {
        let to_send = (total_bytes - bytes_sent).min(dummy_data.len() as u64) as usize;
        send.write_all(&dummy_data[..to_send]).await?;
        bytes_sent += to_send as u64;

        if is_headless && bytes_sent.is_multiple_of(1024 * 1024) {
            // Update progress bar based on megabytes sent
            let current_chunk = (bytes_sent / chunk_size as u64).min(chunk_count as u64) as u32;
            print_progress_bar("Uploading raw stream", current_chunk, chunk_count);
        }
    }

    // Finish the stream gracefully to notify the server of EOF
    send.finish()?;
    let _ = send.stopped().await;

    if is_headless {
        print_progress_bar("Uploading raw stream", chunk_count, chunk_count);
    }

    // Await server-side UploadFinished summary
    let mut upload_mbps = 0.0;
    let timeout_fut = tokio::time::sleep(Duration::from_secs(15));
    tokio::pin!(timeout_fut);

    tokio::select! {
        res = upload_rx => {
            if let Ok(NetworkBenchResponse::UploadFinished { upload_mbps: speed, .. }) = res {
                upload_mbps = speed;
            }
        }
        _ = &mut timeout_fut => {
            // Local calculation fallback in case connection times out
            let elapsed = upload_start.elapsed().as_secs_f64();
            let total_bytes = chunk_count as f64 * chunk_size as f64;
            upload_mbps = (total_bytes * 8.0 / 1_000_000.0) / elapsed.max(0.001);
        }
    }

    if is_headless {
        println!();
    }

    // --- Phase 3: Download Throughput ---
    if is_headless {
        println!("  \x1b[1;95m[3/3] DOWNLOAD THROUGHPUT\x1b[0m");
    }

    let download_start_action = NetworkBenchAction::DownloadStart {
        total_chunks: chunk_count,
        chunk_size,
    };
    let start_payload = bincode::serialize(&download_start_action)?;
    let response = ClientResponse {
        origin_plugin_id: shared::protocol::command::PLUGIN_NETWORK_BENCH,
        status: ResponseStatus::Success,
        message: None,
        data: Some(start_payload),
    };
    let encoded = bincode::serialize(&response)?;
    let mut send_stream = connection.open_uni().await?;
    shared::protocol::framing::write_frame_finish(&mut send_stream, &encoded).await?;

    let download_start = Instant::now();
    let mut total_bytes_received = 0u64;
    let total_bytes = chunk_count as u64 * chunk_size as u64;

    let timeout_duration = Duration::from_secs(5);
    loop {
        let timeout_fut = tokio::time::sleep(timeout_duration);
        tokio::pin!(timeout_fut);

        tokio::select! {
            res = download_rx.recv() => {
                if let Some(bytes_read) = res {
                    total_bytes_received += bytes_read as u64;

                    if is_headless {
                        let chunks_received = (total_bytes_received / chunk_size as u64).min(chunk_count as u64) as u32;
                        print_progress_bar("Downloading chunks", chunks_received, chunk_count);
                    }

                    if total_bytes_received >= total_bytes {
                        break;
                    }
                } else {
                    break;
                }
            }
            _ = &mut timeout_fut => {
                break;
            }
        }
    }

    let elapsed = download_start.elapsed().as_secs_f64();
    let download_mbps = (total_bytes_received as f64 * 8.0 / 1_000_000.0) / elapsed.max(0.001);

    if is_headless {
        println!("\n");

        // Print the premium, harmoniously colored ASCII summary card
        println!("\x1b[1;36m┌────────────────────────────────────────────────────────┐");
        println!("│                    B E N C H M A R K   S U M M A R Y   │");
        println!("├────────────────────────────────────────────────────────┤");
        println!("│  \x1b[1;95mLATENCY (RTT)\x1b[0;36m                                         │");
        println!("│    \x1b[33mMin RTT\x1b[0;36m    :   \x1b[1;32m{:>6.2}\x1b[0;36m ms                             │", rtt_min_ms);
        println!("│    \x1b[33mMax RTT\x1b[0;36m    :   \x1b[1;32m{:>6.2}\x1b[0;36m ms                             │", rtt_max_ms);
        println!("│    \x1b[33mAvg RTT\x1b[0;36m    :   \x1b[1;32m{:>6.2}\x1b[0;36m ms                             │", rtt_avg_ms);
        println!("│    \x1b[33mJitter\x1b[0;36m     :   \x1b[1;32m{:>6.2}\x1b[0;36m ms                             │", jitter_ms);
        println!("├────────────────────────────────────────────────────────┤");
        println!("│  \x1b[1;95mTHROUGHPUT\x1b[0;36m                                            │");
        let total_mb = (chunk_count as f64 * chunk_size as f64) / 1_024.0 / 1_024.0;
        println!("│    \x1b[33mUpload\x1b[0;36m     :  \x1b[1;32m{:>6.2}\x1b[0;36m Mbps ({:.2} MB sent)            │", upload_mbps, total_mb);
        let recvd_mb = total_bytes_received as f64 / 1_024.0 / 1_024.0;
        println!("│    \x1b[33mDownload\x1b[0;36m   :  \x1b[1;32m{:>6.2}\x1b[0;36m Mbps ({:.2} MB rcvd)            │", download_mbps, recvd_mb);
        println!("└────────────────────────────────────────────────────────┘\x1b[0m\n");
    }

    Ok(ResultSummary {
        rtt_min_ms,
        rtt_max_ms,
        rtt_avg_ms,
        jitter_ms,
        upload_mbps,
        download_mbps,
    })
}

fn print_progress_bar(label: &str, current: u32, total: u32) {
    let width = 20;
    let progress = ((current as f64 / total as f64) * width as f64) as usize;
    let progress = progress.min(width);

    let filled = "━".repeat(progress);
    let empty = " ".repeat(width - progress);

    // ANSI escape code carriage return (\r) to print vibrant progress bars live
    print!(
        "\r    {:<18} [\x1b[1;95m{}{}\x1b[0m] {}/{}",
        label, filled, empty, current, total
    );
    use std::io::Write;
    let _ = std::io::stdout().flush();
}
