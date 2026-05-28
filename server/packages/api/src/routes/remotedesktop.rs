use crate::{
    auth::OperatorInfo,
    db::log_activity,
    error::{ApiError, ApiResult},
    state::{AppState, RdFrame},
};
use axum::{
    extract::{
        ws::{Message, WebSocket},
        Path, State, WebSocketUpgrade,
    },
    response::Response,
    Json,
};
use shared::models::remotedesktop::RemoteDesktopAction;
use shared::protocol::command::{PluginMessage, ACTION_REMOTE_DESKTOP};
use tokio::sync::broadcast;

pub async fn remote_desktop_action(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    Json(req): Json<RemoteDesktopAction>,
) -> ApiResult<Json<serde_json::Value>> {
    let is_realtime_input = matches!(
        &req,
        RemoteDesktopAction::MouseInput { .. }
            | RemoteDesktopAction::KeyInput { .. }
            | RemoteDesktopAction::RequestKeyframe
    );

    let action_label = match &req {
        RemoteDesktopAction::StartCapture { .. } => "start_capture",
        RemoteDesktopAction::StopCapture => "stop_capture",
        RemoteDesktopAction::MouseInput { .. } => "mouse_input",
        RemoteDesktopAction::KeyInput { .. } => "key_input",
        RemoteDesktopAction::SetParams { .. } => "set_params",
        RemoteDesktopAction::RequestKeyframe => "request_keyframe",
        RemoteDesktopAction::EnumerateMonitors => "enumerate_monitors",
        RemoteDesktopAction::StartAvnc { .. } => {
            return Err(ApiError::BadRequest(
                "aVNC must be initiated through the separate aVNC endpoints".to_string(),
            ));
        }
    };

    let payload = bincode::serialize(&req)
        .map_err(|_| ApiError::Internal("Serialization failed".to_string()))?;

    let msg = PluginMessage {
        plugin_id: shared::protocol::command::PLUGIN_REMOTE_DESKTOP,
        action_id: ACTION_REMOTE_DESKTOP,
        payload,
    };

    let msg_blob = bincode::serialize(&msg)
        .map_err(|_| ApiError::Internal("Serialization failed".to_string()))?;

    if is_realtime_input {
        if let Some(tx) = state.input_relays.get(&hwid) {
            let _ = tx.send(msg_blob);
            return Ok(Json(serde_json::json!({ "status": "ok" })));
        }
        return Ok(Json(serde_json::json!({
            "status": "error",
            "message": "Client not connected for realtime input"
        })));
    }

    let dispatched = crate::db::dispatch_or_queue_task(
        &state,
        &hwid,
        shared::protocol::command::PLUGIN_REMOTE_DESKTOP,
        ACTION_REMOTE_DESKTOP,
        &req,
    )
    .await?;

    log_activity(
        &state.db,
        Some(&hwid),
        &format!("Remote desktop: {action_label}"),
        Some(4),
    );

    let message = if dispatched {
        format!("Remote desktop action '{action_label}' dispatched in real-time")
    } else {
        format!("Remote desktop action '{action_label}' queued")
    };

    Ok(Json(serde_json::json!({
        "status": "ok",
        "message": message
    })))
}

pub async fn rd_frame_ws(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    ws: WebSocketUpgrade,
) -> ApiResult<Response> {
    let rx = {
        let tx = state.frame_relays.entry(hwid.clone()).or_insert_with(|| {
            let (tx, _) = broadcast::channel(180);
            tx
        });
        tx.value().subscribe()
    };

    let frame_relays = state.frame_relays.clone();
    let input_relays = state.input_relays.clone();
    Ok(ws.on_upgrade(move |socket| rd_ws_handler(socket, rx, hwid, frame_relays, input_relays)))
}

async fn rd_ws_handler(
    mut socket: WebSocket,
    mut rx: broadcast::Receiver<RdFrame>,
    hwid: String,
    frame_relays: std::sync::Arc<dashmap::DashMap<String, broadcast::Sender<RdFrame>>>,
    input_relays: std::sync::Arc<
        dashmap::DashMap<String, tokio::sync::mpsc::UnboundedSender<Vec<u8>>>,
    >,
) {
    tracing::info!("WebSocket frame stream connected for {}", hwid);
    let _input_tx = input_relays.get(&hwid).map(|r| r.clone());

    loop {
        tokio::select! {
            frame_res = rx.recv() => {
                match frame_res {
                    Ok(frame) => {
                        if socket.send(Message::Binary(frame.wire_data.to_vec())).await.is_err() {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        tracing::warn!("WS client lagged, skipped {} frames for {}", n, hwid);
                        let mut bin = vec![2];
                        bin.extend_from_slice(&(n as u32).to_le_bytes());
                        if socket.send(Message::Binary(bin)).await.is_err() {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
            msg_res = socket.recv() => {
                match msg_res {
                    Some(Ok(Message::Text(t))) => {
                        if let Ok(action) = serde_json::from_str::<shared::models::remotedesktop::RemoteDesktopAction>(&t) {
                            if let Some(tx) = input_relays.get(&hwid).map(|r| r.clone()) {
                                if let Ok(payload) = bincode::serialize(&action) {
                                    let msg = shared::protocol::command::PluginMessage {
                                        plugin_id: shared::protocol::command::PLUGIN_REMOTE_DESKTOP,
                                        action_id: shared::protocol::command::ACTION_REMOTE_DESKTOP,
                                        payload,
                                    };
                                    if let Ok(msg_blob) = bincode::serialize(&msg) {
                                        let _ = tx.send(msg_blob);
                                    }
                                }
                            }
                        } else {
                            tracing::warn!("Server received RD action but failed to parse: {}", t);
                        }
                    }
                    Some(Err(_)) | None => break,
                    _ => {}
                }
            }
        }
    }
    drop(rx);
    let removed = frame_relays.remove_if(&hwid, |_, tx| tx.receiver_count() == 0).is_some();
    if removed {
        tracing::info!("No more active viewers for {}, sending StopCapture to client", hwid);
        if let Some(tx) = input_relays.get(&hwid) {
            let req = RemoteDesktopAction::StopCapture;
            if let Ok(payload) = bincode::serialize(&req) {
                let msg = shared::protocol::command::PluginMessage {
                    plugin_id: shared::protocol::command::PLUGIN_REMOTE_DESKTOP,
                    action_id: shared::protocol::command::ACTION_REMOTE_DESKTOP,
                    payload,
                };
                if let Ok(msg_blob) = bincode::serialize(&msg) {
                    let _ = tx.send(msg_blob);
                }
            }
        }
    }
    tracing::info!("WebSocket frame stream disconnected for {}", hwid);
}
