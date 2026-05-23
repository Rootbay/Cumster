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
use shared::models::chat::{ChatAction, ChatMessage};
use shared::protocol::command::{PLUGIN_CHAT, ACTION_CHAT};
use tokio::sync::broadcast;
use futures::{SinkExt, StreamExt};

pub async fn chat_action(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    Json(req): Json<ChatAction>,
) -> ApiResult<Json<serde_json::Value>> {
    let dispatched = crate::db::dispatch_or_queue_task(
        &state,
        &hwid,
        PLUGIN_CHAT,
        ACTION_CHAT,
        &req,
    )
    .await?;

    let message = if dispatched {
        "Chat action dispatched in real-time"
    } else {
        "Chat action queued for next beacon"
    };

    Ok(Json(serde_json::json!({
        "status": "ok",
        "message": message
    })))
}

pub async fn chat_ws(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    ws: WebSocketUpgrade,
) -> ApiResult<Response> {
    let rx = {
        let tx = state.chat_relays.entry(hwid.clone()).or_insert_with(|| {
            let (tx, _) = broadcast::channel(128);
            tx
        });
        tx.value().subscribe()
    };

    // On upgrade, send Open action to client so the window spawns automatically
    let state_clone = state.clone();
    let hwid_clone = hwid.clone();
    tokio::spawn(async move {
        let open_action = ChatAction::Open;
        let _ = crate::db::dispatch_or_queue_task(
            &state_clone,
            &hwid_clone,
            PLUGIN_CHAT,
            ACTION_CHAT,
            &open_action,
        )
        .await;
    });

    Ok(ws.on_upgrade(move |socket| chat_ws_handler(socket, rx, hwid, state)))
}

async fn chat_ws_handler(
    socket: WebSocket,
    mut rx: broadcast::Receiver<ChatMessage>,
    hwid: String,
    state: AppState,
) {
    tracing::info!("Operator Chat WebSocket connected for {}", hwid);

    let (mut ws_sender, mut ws_receiver) = socket.split();

    let _state_relay = state.clone();
    let hwid_relay = hwid.clone();

    // 1. Task to relay broadcasted messages to the WebSocket client (the operator's browser)
    let mut relay_to_operator = tokio::spawn(async move {
        loop {
            match rx.recv().await {
                Ok(msg) => {
                    if let Ok(json_str) = serde_json::to_string(&msg) {
                        if ws_sender.send(Message::Text(json_str.into())).await.is_err() {
                            break;
                        }
                    }
                }
                Err(broadcast::error::RecvError::Lagged(n)) => {
                    tracing::warn!("WS chat operator lagged, skipped {} messages for {}", n, hwid_relay);
                }
                Err(broadcast::error::RecvError::Closed) => break,
            }
        }
    });

    // 2. Task to relay operator inputs (from WebSocket) to the client and broadcast to relays
    let state_input = state.clone();
    let hwid_input = hwid.clone();
    let mut relay_from_operator = tokio::spawn(async move {
        while let Some(Ok(Message::Text(text))) = ws_receiver.next().await {
            // Attempt to parse JSON or use raw text
            let parsed_text = if let Ok(val) = serde_json::from_str::<serde_json::Value>(&text) {
                val["text"].as_str().unwrap_or(&text).to_string()
            } else {
                text.to_string()
            };

            let timestamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);

            let msg = ChatMessage {
                sender: "Operator".to_string(),
                text: parsed_text,
                timestamp_ms: timestamp,
            };

            // Broadcast it so the operator's own UI renders it
            if let Some(tx) = state_input.chat_relays.get(&hwid_input) {
                let _ = tx.send(msg.clone());
            }

            // Dispatch it to the target client in real-time
            let action = ChatAction::Message(msg);
            let _ = crate::db::dispatch_or_queue_task(
                &state_input,
                &hwid_input,
                PLUGIN_CHAT,
                ACTION_CHAT,
                &action,
            )
            .await;
        }
    });

    // Wait for either stream to terminate
    tokio::select! {
        _ = &mut relay_to_operator => {
            relay_from_operator.abort();
        }
        _ = &mut relay_from_operator => {
            relay_to_operator.abort();
        }
    }

    // Clean up: send Close action to client so the client-side chat window disappears
    tracing::info!("Operator Chat WebSocket disconnected for {}, sending Close to client", hwid);
    let close_action = ChatAction::Close;
    let _ = crate::db::dispatch_or_queue_task(
        &state,
        &hwid,
        PLUGIN_CHAT,
        ACTION_CHAT,
        &close_action,
    )
    .await;

    // Clean up channel if no more operators are connected
    state.chat_relays.remove_if(&hwid, |_, tx| tx.receiver_count() == 0);
}
