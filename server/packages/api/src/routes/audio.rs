use crate::{
    auth::OperatorInfo,
    error::ApiResult,
    state::AppState,
};
use axum::{
    extract::{
        ws::{Message, WebSocket},
        Path, State, WebSocketUpgrade,
    },
    response::Response,
    Json,
};
use shared::models::audio::AudioAction;
use shared::protocol::command::ACTION_AUDIO;
use tokio::sync::broadcast;

pub async fn audio_action(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    Json(req): Json<AudioAction>,
) -> ApiResult<Json<serde_json::Value>> {

    let dispatched = crate::db::dispatch_or_queue_task(
        &state,
        &hwid,
        shared::protocol::command::PLUGIN_AUDIO,
        ACTION_AUDIO,
        &req,
    )
    .await?;

    let message = if dispatched {
        "Audio action dispatched in real-time"
    } else {
        "Audio action queued for next beacon"
    };

    Ok(Json(serde_json::json!({
        "status": "ok",
        "message": message
    })))
}

pub async fn audio_ws(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    ws: WebSocketUpgrade,
) -> ApiResult<Response> {
    let rx = {
        let tx = state.audio_relays.entry(hwid.clone()).or_insert_with(|| {
            let (tx, _) = broadcast::channel(64);
            tx
        });
        tx.value().subscribe()
    };

    let audio_relays = state.audio_relays.clone();
    let input_relays = state.input_relays.clone();
    Ok(ws.on_upgrade(move |socket| audio_ws_handler(socket, rx, hwid, audio_relays, input_relays)))
}

async fn audio_ws_handler(
    mut socket: WebSocket,
    mut rx: broadcast::Receiver<Vec<u8>>,
    hwid: String,
    audio_relays: std::sync::Arc<dashmap::DashMap<String, broadcast::Sender<Vec<u8>>>>,
    input_relays: std::sync::Arc<
        dashmap::DashMap<String, tokio::sync::mpsc::UnboundedSender<Vec<u8>>>,
    >,
) {
    tracing::info!("WebSocket audio stream connected for {}", hwid);
    loop {
        match rx.recv().await {
            Ok(data) => {
                if socket.send(Message::Binary(data)).await.is_err() {
                    break;
                }
            }
            Err(broadcast::error::RecvError::Lagged(n)) => {
                tracing::warn!("WS audio client lagged, skipped {} chunks for {}", n, hwid);
            }
            Err(broadcast::error::RecvError::Closed) => break,
        }
    }
    drop(rx);
    let removed = audio_relays.remove_if(&hwid, |_, tx| tx.receiver_count() == 0).is_some();
    if removed {
        tracing::info!("No more active listeners for audio {}, sending StopStream to client", hwid);
        if let Some(tx) = input_relays.get(&hwid) {
            let req = AudioAction::StopStream;
            if let Ok(payload) = bincode::serialize(&req) {
                let msg = shared::protocol::command::PluginMessage {
                    plugin_id: shared::protocol::command::PLUGIN_AUDIO,
                    action_id: shared::protocol::command::ACTION_AUDIO,
                    payload,
                };
                if let Ok(msg_blob) = bincode::serialize(&msg) {
                    let _ = tx.send(msg_blob);
                }
            }
        }
    }
    tracing::info!("WebSocket audio stream disconnected for {}", hwid);
}
