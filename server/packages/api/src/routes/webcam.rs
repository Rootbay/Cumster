use crate::{
    auth::OperatorInfo,
    error::ApiResult,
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
use shared::models::webcam::WebcamAction;
use shared::protocol::command::ACTION_WEBCAM;
use tokio::sync::broadcast;

pub async fn webcam_action(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    Json(req): Json<WebcamAction>,
) -> ApiResult<Json<serde_json::Value>> {
    let dispatched = crate::db::dispatch_or_queue_task(
        &state,
        &hwid,
        shared::protocol::command::PLUGIN_WEBCAM,
        ACTION_WEBCAM,
        &req,
    )
    .await?;

    let message = if dispatched {
        "Webcam action dispatched in real-time"
    } else {
        "Webcam action queued"
    };

    Ok(Json(serde_json::json!({
        "status": "ok",
        "message": message
    })))
}

pub async fn webcam_ws(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    ws: WebSocketUpgrade,
) -> ApiResult<Response> {
    let rx = {
        let tx = state.webcam_relays.entry(hwid.clone()).or_insert_with(|| {
            let (tx, _) = broadcast::channel(180);
            tx
        });
        tx.value().subscribe()
    };

    let webcam_relays = state.webcam_relays.clone();
    let input_relays = state.input_relays.clone();
    Ok(ws.on_upgrade(move |socket| webcam_ws_handler(socket, rx, hwid, webcam_relays, input_relays)))
}

async fn webcam_ws_handler(
    mut socket: WebSocket,
    mut rx: broadcast::Receiver<RdFrame>,
    hwid: String,
    webcam_relays: std::sync::Arc<dashmap::DashMap<String, broadcast::Sender<RdFrame>>>,
    input_relays: std::sync::Arc<
        dashmap::DashMap<String, tokio::sync::mpsc::UnboundedSender<Vec<u8>>>,
    >,
) {
    tracing::info!("WebSocket webcam stream connected for {}", hwid);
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
                        tracing::warn!("WS webcam client lagged, skipped {} chunks for {}", n, hwid);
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
                    Some(Ok(_)) => {} // Ignore incoming messages for webcam
                    Some(Err(_)) | None => break, // Client disconnected
                }
            }
        }
    }
    drop(rx);
    let removed = webcam_relays.remove_if(&hwid, |_, tx| tx.receiver_count() == 0).is_some();
    if removed {
        tracing::info!("No more active viewers for webcam {}, sending Stop to client", hwid);
        if let Some(tx) = input_relays.get(&hwid) {
            let req = WebcamAction::Stop;
            if let Ok(payload) = bincode::serialize(&req) {
                let msg = shared::protocol::command::PluginMessage {
                    plugin_id: shared::protocol::command::PLUGIN_WEBCAM,
                    action_id: shared::protocol::command::ACTION_WEBCAM,
                    payload,
                };
                if let Ok(msg_blob) = bincode::serialize(&msg) {
                    let _ = tx.send(msg_blob);
                }
            }
        }
    }
    tracing::info!("WebSocket webcam stream disconnected for {}", hwid);
}
