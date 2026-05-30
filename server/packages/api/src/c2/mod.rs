pub mod watcher;
pub mod handshake;
pub mod router;

use crate::state::AppState;
use anyhow::Result;
use shared::protocol::command::PluginMessage;
use tokio::sync::mpsc;

pub async fn handle_client(connection: quinn::Connection, state: AppState) -> Result<()> {
    // 1. Perform agent handshake (beacon or heartbeat)
    let hwid = handshake::perform_handshake(&connection, &state).await?;

    // 2. Fetch and Send pending tasks (atomically delete and retrieve)
    let records = sqlx::query("DELETE FROM pending_tasks WHERE hwid = ? RETURNING task_blob")
        .bind(&hwid)
        .fetch_all(&state.db)
        .await?;

    let mut pending_tasks = Vec::new();
    for record in records {
        use sqlx::Row;
        let task_blob: Vec<u8> = record.get("task_blob");
        if let Ok(task) = bincode::deserialize::<PluginMessage>(&task_blob) {
            pending_tasks.push(task);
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
        next_sleep_secs: None,
    };

    let encoded_tasks = bincode::serialize(&checkin_resp)?;
    shared::protocol::framing::write_frame_finish(&mut send, &encoded_tasks).await?;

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

    // 3. Receive responses + forward input commands in real-time
    tracing::debug!("Entering streaming select loop for {}", hwid);
    loop {
        tokio::select! {
            // ── Receive frames/responses from the client ──
            uni_stream = connection.accept_uni() => {
                match uni_stream {
                    Ok(recv) => {
                        tracing::debug!("Accepted uni-stream from {}", hwid);
                        router::handle_incoming_stream(connection.clone(), state.clone(), recv, hwid.clone());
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
