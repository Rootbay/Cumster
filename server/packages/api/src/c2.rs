use crate::db::log_activity;
use crate::state::{AppState, RdFrame};
use anyhow::Result;
use shared::models::audio::AudioResponse;
use shared::models::client::{ClientInfo, ClientHandshake};
use shared::models::remotedesktop::RemoteDesktopResponse;
use shared::protocol::command::PluginMessage;
use shared::protocol::response::ClientResponse;
use tokio::sync::mpsc;

pub async fn check_window_watcher_rules(state: &AppState, hwid: &str, titles_to_check: Vec<String>) {
    if titles_to_check.is_empty() {
        return;
    }

    // 1. Read-through cache for watcher rules
    let rules = if let Some(cached) = state.window_watcher_rules_cache.get(hwid) {
        cached.clone()
    } else {
        let db_rules: Vec<(i64, String)> = sqlx::query(
            "SELECT id, pattern FROM window_watcher_rules WHERE hwid = ? OR hwid = 'ALL'"
        )
        .bind(hwid)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|row| {
            use sqlx::Row;
            (row.get::<i64, _>("id"), row.get::<String, _>("pattern"))
        })
        .collect();
        state.window_watcher_rules_cache.insert(hwid.to_string(), db_rules.clone());
        db_rules
    };

    if rules.is_empty() {
        return;
    }

    for win_title in titles_to_check {
        for (_rule_id, pattern) in &rules {
            if win_title.to_lowercase().contains(&pattern.to_lowercase()) {
                let cache_key = (hwid.to_string(), win_title.to_string(), pattern.to_string());
                
                // Check in-memory alert cache first to avoid database queries on every heartbeat
                let mut is_already_logged = false;
                if let Some(last_matched) = state.window_watcher_alerts_cache.get(&cache_key) {
                    if last_matched.elapsed().as_secs() < 300 {
                        is_already_logged = true;
                    }
                }

                if !is_already_logged {
                    // Fallback to database check (e.g. if the C2 server was recently restarted)
                    let already_logged_db: Option<i64> = sqlx::query_scalar(
                        "SELECT id FROM window_watcher_alerts 
                         WHERE hwid = ? AND window_title = ? AND matched_pattern = ? 
                         AND created_at >= datetime('now', '-5 minutes')"
                    )
                    .bind(hwid)
                    .bind(&win_title)
                    .bind(pattern)
                    .fetch_optional(&state.db)
                    .await
                    .unwrap_or_default();

                    if already_logged_db.is_none() {
                        let _ = sqlx::query(
                            "INSERT INTO window_watcher_alerts (hwid, window_title, matched_pattern) VALUES (?, ?, ?)"
                        )
                        .bind(hwid)
                        .bind(&win_title)
                        .bind(pattern)
                        .execute(&state.db)
                        .await;

                        log_activity(
                            &state.db,
                            Some(hwid),
                            &format!("ALERT MATCHED: Client opened window '{}' (Pattern: '{}')", win_title, pattern),
                            None,
                        );
                    }
                    
                    // Cache the match timestamp in memory to bypass DB lookups for the next 5 minutes
                    state.window_watcher_alerts_cache.insert(cache_key, std::time::Instant::now());
                }
            }
        }
    }
}

pub async fn handle_client(connection: quinn::Connection, state: AppState) -> Result<()> {
    // 1. Wait for the client to send its ClientHandshake payload
    let mut recv = connection.accept_uni().await?;
    let buf = shared::protocol::framing::read_frame_required(&mut recv).await?;

    let handshake: ClientHandshake = match bincode::deserialize(&buf) {
        Ok(hs) => hs,
        Err(_) => anyhow::bail!("Failed to parse ClientHandshake"),
    };

    let hwid = match handshake {
        ClientHandshake::Full(mut client_info) => {
            let ip = connection.remote_address().ip().to_string();
            client_info.ip_address = Some(ip.clone());
            client_info.ping = Some(connection.rtt().as_millis() as u64);
            let hwid = client_info.hwid.clone();

            // Fetch existing client info to preserve group and check if we need a new IP lookup
            let existing_json: Option<String> = sqlx::query_scalar("SELECT info_json FROM clients WHERE hwid = ?")
                .bind(&hwid)
                .fetch_optional(&state.db)
                .await?;

            let mut needs_lookup = true;
            if let Some(json_str) = existing_json {
                if let Ok(old_info) = serde_json::from_str::<ClientInfo>(&json_str) {
                    if let Some(ref old_group) = old_info.group {
                        client_info.group = Some(old_group.clone());
                    }
                    if old_info.ip_address.as_deref() == Some(&ip) {
                        needs_lookup = false;
                        client_info.geo_location = old_info.geo_location;
                        client_info.country_code = old_info.country_code;
                        client_info.isp = old_info.isp;
                        client_info.timezone = old_info.timezone;
                    }
                }
            }

            if needs_lookup {
                if let Ok(ip_addr) = ip.parse::<std::net::IpAddr>() {
                    // Offline City Lookup
                    if let Some(city_db) = state.geoip_city.as_ref() {
                        if let Ok(city) = city_db.lookup::<maxminddb::geoip2::City>(ip_addr) {
                            let mut loc = String::new();
                            if let Some(country) = city.country.as_ref().and_then(|c| c.names.as_ref()).and_then(|n| n.get(&"en")) {
                                loc = country.to_string();
                                client_info.country_code = city.country.as_ref().and_then(|c| c.iso_code).map(|s| s.to_string());
                            }
                            if let Some(city_name) = city.city.as_ref().and_then(|c| c.names.as_ref()).and_then(|n| n.get(&"en")) {
                                if !loc.is_empty() {
                                    loc = format!("{}, {}", city_name, loc);
                                } else {
                                    loc = city_name.to_string();
                                }
                            }
                            if !loc.is_empty() {
                                client_info.geo_location = Some(loc);
                            }
                            if let Some(location) = city.location.as_ref() {
                                if let Some(tz) = location.time_zone {
                                    client_info.timezone = Some(tz.to_string());
                                }
                            }
                        }
                    }

                    // Offline ASN Lookup
                    if let Some(asn_db) = state.geoip_asn.as_ref() {
                        // Maxmind's Asn model structure doesn't always have `autonomous_system_organization` mapped directly in all versions, 
                        // but we can try to parse it via generic Value or standard struct
                        if let Ok(asn) = asn_db.lookup::<maxminddb::geoip2::Asn>(ip_addr) {
                            if let Some(org) = asn.autonomous_system_organization {
                                client_info.isp = Some(org.to_string());
                            }
                        }
                    }
                }
            }

            tracing::debug!(
                "Client Authenticated (Full Beacon)! HWID: {} | IP: {} | OS: {}",
                hwid,
                ip,
                client_info.os_version
            );
            log_activity(&state.db, Some(&hwid), "Client full beacon", None);

            // Add or update global state in DB immediately with what we have
            let info_json = serde_json::to_string(&client_info)?;
            sqlx::query(
                "INSERT INTO clients (hwid, info_json, last_seen) VALUES (?, ?, CURRENT_TIMESTAMP)
                 ON CONFLICT(hwid) DO UPDATE SET info_json = excluded.info_json, last_seen = CURRENT_TIMESTAMP"
            )
            .bind(&hwid)
            .bind(&info_json)
            .execute(&state.db)
            .await?;

            state.active_clients.insert(hwid.clone(), std::time::Instant::now());

            // Window Watcher Alert Matching Engine
            let mut titles_to_check = Vec::new();
            if let Some(ref current_win) = client_info.active_window {
                titles_to_check.push(current_win.clone());
            }
            if let Some(ref recents) = client_info.recent_windows {
                for w in recents {
                    if !titles_to_check.contains(w) {
                        titles_to_check.push(w.clone());
                    }
                }
            }
            check_window_watcher_rules(&state, &hwid, titles_to_check).await;

            hwid
        },
        ClientHandshake::Heartbeat(hb) => {
            let hwid = hb.hwid.clone();
            
            // Check if known
            if !state.active_clients.contains_key(&hwid) {
                let exists: Option<i64> = sqlx::query_scalar("SELECT 1 FROM clients WHERE hwid = ?")
                    .bind(&hwid)
                    .fetch_optional(&state.db)
                    .await?;
                if exists.is_none() {
                    // Force the client to drop connection so it retries with a Full beacon next time.
                    // Wait, currently we don't have a specific error for re-enrollment.
                    // If we bail here, the client's QUIC connection closes, and next iteration in client dispatcher.
                    // But wait, the client only resets `IS_FIRST_BEACON` on startup, not on error.
                    // We can just log it and reject the connection.
                    anyhow::bail!("Client {} needs re-enrollment, rejecting heartbeat", hwid);
                }
            }

            state.active_clients.insert(hwid.clone(), std::time::Instant::now());

            // Only check newly observed windows during heartbeats to avoid spamming the database
            let mut titles_to_check = Vec::new();
            if let Some(ref recents) = hb.recent_windows {
                for w in recents {
                    if !titles_to_check.contains(w) {
                        titles_to_check.push(w.clone());
                    }
                }
            }
            if !titles_to_check.is_empty() {
                check_window_watcher_rules(&state, &hwid, titles_to_check).await;
            }
            hwid
        }
    };


    // 2. Fetch and Send pending tasks
    let records = sqlx::query("SELECT id, task_blob FROM pending_tasks WHERE hwid = ?")
        .bind(&hwid)
        .fetch_all(&state.db)
        .await?;

    let mut pending_tasks = Vec::new();
    let mut task_ids = Vec::new();

    for record in records {
        use sqlx::Row;
        let id: i64 = record.get("id");
        let task_blob: Vec<u8> = record.get("task_blob");
        if let Ok(task) = bincode::deserialize::<PluginMessage>(&task_blob) {
            pending_tasks.push(task);
            task_ids.push(id);
        }
    }

    // Unconditionally open uni stream and send tasks (even if empty) to prevent client hang
    if pending_tasks.is_empty() {
        tracing::debug!("Sending 0 pending tasks to {}", hwid);
    } else {
        tracing::info!("Sending {} pending tasks to {}", pending_tasks.len(), hwid);
    }
    let mut send = connection.open_uni().await?;
    let checkin_resp = shared::models::client::ServerCheckinResponse {
        tasks: pending_tasks,
        next_sleep_secs: None, // Let the client use its configured sleep and jitter
    };

    let encoded_tasks = bincode::serialize(&checkin_resp)?;
    shared::protocol::framing::write_frame_finish(&mut send, &encoded_tasks).await?;

    if !task_ids.is_empty() {
        let placeholders = vec!["?"; task_ids.len()].join(",");
        let query_str = format!("DELETE FROM pending_tasks WHERE id IN ({})", placeholders);
        let mut query = sqlx::query(&query_str);
        for id in task_ids {
            query = query.bind(id);
        }
        query.execute(&state.db).await?;
    }

    let (input_tx, mut input_rx) = mpsc::unbounded_channel::<Vec<u8>>();
    let input_tx_clone = input_tx.clone();
    {
        if state.input_relays.contains_key(&hwid) {
            tracing::info!(
                "Active session exists for {} — replacing handler with new connection",
                hwid
            );
        }
        state.input_relays.insert(hwid.clone(), input_tx);
    }

    // frame_relays are instantiated on demand by the WS handler

    // Clone state refs for the response handler
    let frame_relays = state.frame_relays.clone();
    let audio_relays = state.audio_relays.clone();
    let webcam_relays = state.webcam_relays.clone();
    let chat_relays = state.chat_relays.clone();

    // 4. Receive responses + forward input commands in real-time
    tracing::debug!("Entering streaming select loop for {}", hwid);
    loop {
        tokio::select! {
            // ── Receive frames/responses from the client ──
            uni_stream = connection.accept_uni() => {
                match uni_stream {
                    Ok(mut recv) => {
                        tracing::debug!("Accepted uni-stream from {}", hwid);
                        let hwid_clone = hwid.clone();
                        let registry = state.plugin_registry.clone();
                        let db = state.db.clone();
                        let frame_relays = frame_relays.clone();
                        let audio_relays = audio_relays.clone();
                        let webcam_relays = webcam_relays.clone();
                        let chat_relays = chat_relays.clone();
                        let connection = connection.clone();
                        tokio::spawn(async move {
                            // Read ALL frames from this stream (supports persistent streams
                            // where multiple frames are sent on a single uni-stream, Fix #8)
                            let mut stream_frame_count = 0u64;
                            let upload_start_time: Option<std::time::Instant> = None;
                            let mut upload_bytes_received = 0u64;
                            let is_upload_stream = false;

                            loop {
                                let data = match shared::protocol::framing::read_frame(&mut recv).await {
                                    Ok(Some(data)) => data,
                                    Ok(None) => {
                                        tracing::debug!("Uni-stream from {} finished cleanly after {} frames", hwid_clone, stream_frame_count);
                                        if is_upload_stream && upload_bytes_received > 0 {
                                            if let Some(start) = upload_start_time {
                                                let duration = start.elapsed();
                                                let duration_ms = duration.as_millis().max(1) as u64;
                                                let upload_mbps = (upload_bytes_received as f64 * 8.0 / 1_000_000.0) / duration.as_secs_f64().max(0.001);
                                                tracing::info!("Upload bench completed for {}: received {} bytes in {}ms ({:.2} Mbps)", hwid_clone, upload_bytes_received, duration_ms, upload_mbps);

                                                let bench_resp = shared::models::network_bench::NetworkBenchResponse::UploadFinished {
                                                    bytes_received: upload_bytes_received,
                                                    duration_ms,
                                                    upload_mbps,
                                                };
                                                if let Ok(payload) = bincode::serialize(&bench_resp) {
                                                    let pm = shared::protocol::command::PluginMessage {
                                                        plugin_id: 14,
                                                        action_id: 120,
                                                        payload,
                                                    };
                                                    if let Ok(encoded) = bincode::serialize(&pm) {
                                                        if let Ok(mut send_stream) = connection.open_uni().await {
                                                            let _ = shared::protocol::framing::write_frame_finish(&mut send_stream, &encoded).await;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        break;
                                    }
                                    Err(e) => {
                                        tracing::error!("Failed to read uni stream from {} after {} frames: {}", hwid_clone, stream_frame_count, e);
                                        break;
                                    }
                                };

                                stream_frame_count += 1;
                                tracing::debug!("Read {}B from uni-stream for {} (stream frame #{})", data.len(), hwid_clone, stream_frame_count);

                                if let Ok(response) = bincode::deserialize::<ClientResponse>(&data) {
                                    // ── Remote Desktop frames: relay in-memory, skip SQLite ──
                                    if response.origin_plugin_id == 4 {
                                        if let Some(ref payload) = response.data {
                                            if payload.len() >= 22 && payload[0] == 1 {
                                                let is_keyframe = payload[1] == 1;
                                                let timestamp_ms = u64::from_le_bytes(payload[2..10].try_into().unwrap());
                                                let sequence = u64::from_le_bytes(payload[10..18].try_into().unwrap());
                                                let width = u16::from_le_bytes(payload[18..20].try_into().unwrap());
                                                let height = u16::from_le_bytes(payload[20..22].try_into().unwrap());
                                                let nal_data = &payload[22..];

                                                if let Some(tx) = frame_relays.get(&hwid_clone) {
                                                    let subscribers = tx.receiver_count();
                                                    
                                                     let mut wire_data = bytes::BytesMut::with_capacity(1 + 8 + nal_data.len());
                                                    wire_data.extend_from_slice(&[u8::from(is_keyframe)]);
                                                    wire_data.extend_from_slice(&timestamp_ms.to_le_bytes());
                                                    wire_data.extend_from_slice(nal_data);

                                                    let result = tx.send(RdFrame {
                                                        is_keyframe,
                                                        timestamp_ms,
                                                        width,
                                                        height,
                                                        wire_data: wire_data.freeze(),
                                                    });

                                                    if sequence % 30 == 0 || sequence < 5 {
                                                        tracing::debug!(
                                                            "Frame #{} relayed for {} (keyframe={}, {}B NAL, {}x{}, subscribers={}{})",
                                                            sequence, hwid_clone, is_keyframe, nal_data.len(), width, height, subscribers,
                                                            if result.is_err() { ", SEND_FAILED (no subscribers)" } else { "" }
                                                        );
                                                    }
                                                } else {
                                                    tracing::debug!("No frame relay channel for {} (frame #{})", hwid_clone, sequence);
                                                }
                                                continue;
                                            } else if let Ok(rd_resp) = bincode::deserialize::<RemoteDesktopResponse>(payload) {
                                                tracing::info!("RD non-frame response from {}: {:?}", hwid_clone, rd_resp);
                                            } else {
                                                tracing::warn!("Failed to deserialize RD response from {} ({}B payload)", hwid_clone, payload.len());
                                            }
                                        } else {
                                            tracing::warn!("RD response from {} has no data payload", hwid_clone);
                                        }
                                    } else if response.origin_plugin_id == 6 {
                                        if let Some(ref payload) = response.data {
                                            if let Ok(audio_resp) = bincode::deserialize::<AudioResponse>(payload) {
                                                match &audio_resp {
                                                    AudioResponse::AudioData { data } => {
                                                        use std::io::Read;
                                                        let mut decoder = flate2::read::ZlibDecoder::new(&data[..]);
                                                        let mut decompressed = Vec::new();
                                                        if decoder.read_to_end(&mut decompressed).is_ok() {
                                                            if let Some(tx) = audio_relays.get(&hwid_clone) {
                                                                let _ = tx.send(decompressed);
                                                            }
                                                        } else {
                                                            tracing::error!("Failed to decompress audio data from {}", hwid_clone);
                                                        }
                                                        continue; // Don't store audio frames in DB
                                                    }
                                                    _ => {
                                                        tracing::info!("Audio non-data response from {}: {:?}", hwid_clone, audio_resp);
                                                    }
                                                }
                                            }
                                        }
                                    } else if response.origin_plugin_id == 7 {
                                        if let Some(ref payload) = response.data {
                                            if let Ok(shared::models::webcam::WebcamResponse::Frame { nal_data, is_keyframe, timestamp_ms, sequence: _, width, height }) = bincode::deserialize::<shared::models::webcam::WebcamResponse>(payload) {
                                                if let Some(tx) = webcam_relays.get(&hwid_clone) {
                                                    let mut wire_data = bytes::BytesMut::with_capacity(1 + 8 + nal_data.len());
                                                    wire_data.extend_from_slice(&[u8::from(is_keyframe)]);
                                                    wire_data.extend_from_slice(&timestamp_ms.to_le_bytes());
                                                    wire_data.extend_from_slice(&nal_data);
                                                    let _ = tx.send(RdFrame {
                                                        is_keyframe,
                                                        timestamp_ms,
                                                        width,
                                                        height,
                                                        wire_data: wire_data.freeze(),
                                                    });
                                                }
                                                continue; // Don't store webcam frames in DB
                                            }
                                        }
                                    } else if response.origin_plugin_id == 11 {
                                        if let Some(ref payload) = response.data {
                                            if let Ok(shared::models::chat::ChatAction::Message(chat_msg)) = bincode::deserialize::<shared::models::chat::ChatAction>(payload) {
                                                if let Some(tx) = chat_relays.get(&hwid_clone) {
                                                    let _ = tx.send(chat_msg);
                                                }
                                                continue; // Don't store chat messages in DB
                                            }
                                        }
                                    } else if response.origin_plugin_id == 14 {
                                        if let Some(ref payload) = response.data {
                                             if is_upload_stream {
                                                 // Under the zero-allocation model, the client streams raw, unframed bytes directly.
                                                 // However, if the client sends any remaining envelopes, this acts as a fallback.
                                                 if let Ok(bench_resp) = bincode::deserialize::<shared::models::network_bench::NetworkBenchResponse>(payload) {
                                                     match bench_resp {
                                                         shared::models::network_bench::NetworkBenchResponse::UploadChunk { data, .. } => {
                                                             upload_bytes_received += data.len() as u64;
                                                             if upload_bytes_received % (1024 * 1024) == 0 || stream_frame_count % 5 == 0 {
                                                                 tracing::info!("Received UploadChunk! total bytes so far: {}", upload_bytes_received);
                                                             }
                                                         }
                                                         _ => {}
                                                     }
                                                 } else {
                                                     // If it's not a valid envelope, count the raw bytes directly
                                                     upload_bytes_received += payload.len() as u64;
                                                 }
                                             } else {
                                                 if let Ok(action) = bincode::deserialize::<shared::models::network_bench::NetworkBenchAction>(payload) {
                                                     match action {
                                                         shared::models::network_bench::NetworkBenchAction::Ping { seq, timestamp_ms } => {
                                                             let echo = shared::models::network_bench::NetworkBenchResponse::PingEcho { seq, timestamp_ms };
                                                             if let Ok(echo_payload) = bincode::serialize(&echo) {
                                                                 let pm = shared::protocol::command::PluginMessage {
                                                                     plugin_id: 14,
                                                                     action_id: 120,
                                                                     payload: echo_payload,
                                                                 };
                                                                 if let Ok(encoded) = bincode::serialize(&pm) {
                                                                     if let Ok(mut send_stream) = connection.open_uni().await {
                                                                         let _ = shared::protocol::framing::write_frame_finish(&mut send_stream, &encoded).await;
                                                                     }
                                                                 }
                                                             }
                                                         }
                                                         shared::models::network_bench::NetworkBenchAction::UploadStart { total_chunks, chunk_size } => {
                                                             let upload_start_time = std::time::Instant::now();
                                                             let mut upload_bytes_received = 0u64;
                                                             tracing::info!("Upload benchmark starting for {}: {} chunks of {}B", hwid_clone, total_chunks, chunk_size);

                                                             // Proactively switch this task to a high-speed raw stream read loop to bypass framing/serialization
                                                             let mut buffer = [0u8; 65536];
                                                             while let Ok(Some(n)) = recv.read(&mut buffer).await {
                                                                 upload_bytes_received += n as u64;
                                                             }

                                                             // Calculate stats and send UploadFinished response directly
                                                             let duration = upload_start_time.elapsed();
                                                             let duration_ms = duration.as_millis().max(1) as u64;
                                                             let upload_mbps = (upload_bytes_received as f64 * 8.0 / 1_000_000.0) / duration.as_secs_f64().max(0.001);
                                                             tracing::info!("Upload bench completed for {}: received {} bytes in {}ms ({:.2} Mbps)", hwid_clone, upload_bytes_received, duration_ms, upload_mbps);

                                                             let bench_resp = shared::models::network_bench::NetworkBenchResponse::UploadFinished {
                                                                 bytes_received: upload_bytes_received,
                                                                 duration_ms,
                                                                 upload_mbps,
                                                             };
                                                             if let Ok(payload) = bincode::serialize(&bench_resp) {
                                                                 let pm = shared::protocol::command::PluginMessage {
                                                                     plugin_id: 14,
                                                                     action_id: 120,
                                                                     payload,
                                                                 };
                                                                 if let Ok(encoded) = bincode::serialize(&pm) {
                                                                     if let Ok(mut send_stream) = connection.open_uni().await {
                                                                         let _ = shared::protocol::framing::write_frame_finish(&mut send_stream, &encoded).await;
                                                                     }
                                                                 }
                                                             }
                                                             // Break the read loop since raw reading consumed to EOF and benchmark successfully finished
                                                             break;
                                                         }
                                                         shared::models::network_bench::NetworkBenchAction::DownloadStart { total_chunks, chunk_size } => {
                                                              tracing::info!("Download benchmark starting for {}: {} chunks of {}B (zero-allocation)", hwid_clone, total_chunks, chunk_size);
                                                              let connection_clone = connection.clone();
                                                              tokio::spawn(async move {
                                                                  if let Ok(mut send_stream) = connection_clone.open_uni().await {
                                                                      // Write a 16-byte start indicator frame (action_id = 122)
                                                                      let mut start_header = [0u8; 16];
                                                                      start_header[0..4].copy_from_slice(&12u32.to_le_bytes()); // frame length = 12
                                                                      start_header[4..6].copy_from_slice(&14u16.to_le_bytes()); // plugin_id = 14
                                                                      start_header[6..8].copy_from_slice(&122u16.to_le_bytes()); // action_id = ACTION_NET_BENCH_DOWNLOAD_STREAM_START = 122
                                                                      start_header[8..16].copy_from_slice(&0u64.to_le_bytes()); // payload length = 0

                                                                      if send_stream.write_all(&start_header).await.is_ok() {
                                                                           // Use a static zero-allocation buffer to stream from
                                                                           let dummy_chunk = &[0u8; 65536];
                                                                           let total_bytes = total_chunks as u64 * chunk_size as u64;
                                                                          let mut bytes_sent = 0u64;

                                                                          while bytes_sent < total_bytes {
                                                                              let to_send = (total_bytes - bytes_sent).min(dummy_chunk.len() as u64) as usize;
                                                                              if send_stream.write_all(&dummy_chunk[..to_send]).await.is_err() {
                                                                                  break;
                                                                              }
                                                                              bytes_sent += to_send as u64;
                                                                          }
                                                                      }
                                                                      let _ = send_stream.finish();
                                                                  }
                                                              });
                                                          }
                                                         _ => {}
                                                     }
                                                } else if let Ok(bench_resp) = bincode::deserialize::<shared::models::network_bench::NetworkBenchResponse>(payload) {
                                                    match bench_resp {
                                                        shared::models::network_bench::NetworkBenchResponse::ResultSummary { rtt_min_ms: _rtt_min_ms, rtt_max_ms: _rtt_max_ms, rtt_avg_ms, jitter_ms: _jitter_ms, upload_mbps, download_mbps } => {
                                                            tracing::info!("Received network bench summary from {}: RTT avg: {:.2}ms, Upload: {:.2} Mbps, Download: {:.2} Mbps",
                                                                hwid_clone, rtt_avg_ms, upload_mbps, download_mbps);

                                                            let status_str = "success";
                                                            let _ = sqlx::query(
                                                                "INSERT INTO task_results (hwid, plugin_id, status, message, data) VALUES (?, ?, ?, ?, ?)"
                                                            )
                                                            .bind(&hwid_clone)
                                                            .bind(14i32)
                                                            .bind(status_str)
                                                            .bind(&Some(format!("RTT: {:.2}ms | Upload: {:.2} Mbps | Download: {:.2} Mbps", rtt_avg_ms, upload_mbps, download_mbps)))
                                                            .bind(payload)
                                                            .execute(&db)
                                                            .await;
                                                        }
                                                        _ => {}
                                                    }
                                                } else {
                                                    tracing::warn!("Failed to deserialize plugin 14 payload as Action or Response! Payload size: {}B", payload.len());
                                                }
                                            }
                                        }
                                        continue;
                                    }

                                    // ── Non-RD/Audio responses: store in DB as before ──
                                    let status_str = match response.status {
                                        shared::protocol::response::ResponseStatus::Success => "success",
                                        shared::protocol::response::ResponseStatus::Error => "error",
                                    };

                                    let _ = sqlx::query(
                                        "INSERT INTO task_results (hwid, plugin_id, status, message, data) VALUES (?, ?, ?, ?, ?)"
                                    )
                                    .bind(&hwid_clone)
                                    .bind(i32::from(response.origin_plugin_id))
                                    .bind(status_str)
                                    .bind(&response.message)
                                    .bind(response.data.as_deref())
                                    .execute(&db)
                                    .await;

                                    if let Some(ref payload) = response.data {
                                        if let Err(e) = registry.route_packet(&hwid_clone, response.origin_plugin_id, 0, payload).await {
                                            tracing::error!("Failed to route packet for plugin {}: {}", response.origin_plugin_id, e);
                                        }
                                    }
                                } else {
                                    tracing::error!("Failed to parse ClientResponse from uni stream for {} ({}B data)", hwid_clone, data.len());
                                }
                            }
                        });
                    }
                    Err(quinn::ConnectionError::ApplicationClosed(ac)) if ac.reason.as_ref() == b"beacon_complete" => {
                        break;
                    }
                    Err(e) => {
                        tracing::error!("Failed to accept uni stream from {}: {}", hwid, e);
                        break;
                    }
                }
            }
            input_cmd = input_rx.recv() => {
                if let Some(msg_blob) = input_cmd {
                    if let Ok(mut send) = connection.open_uni().await {
                        let _ = shared::protocol::framing::write_frame_finish(&mut send, &msg_blob).await;
                    }
                } else {
                    tracing::warn!("Input channel closed for {} — breaking select loop", hwid);
                    break;
                }
            }
            reason = connection.closed() => {
                if let quinn::ConnectionError::ApplicationClosed(ac) = &reason {
                    if ac.reason.as_ref() == b"beacon_complete" {
                        break;
                    }
                }
                tracing::info!("Connection closed for {}: {:?}", hwid, reason);
                break;
            }
        }
    }

    {
        state
            .input_relays
            .remove_if(&hwid, |_, tx| tx.same_channel(&input_tx_clone));
    }

    Ok(())
}
