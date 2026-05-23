use axum::{extract::{Path, State}, Json};
use shared::protocol::command::{ACTION_CLIPBOARD, PLUGIN_CLIPBOARD};
use shared::models::clipboard::ClipboardRequest;
use crate::{state::AppState, error::ApiResult, auth::OperatorInfo, db::log_activity};

pub async fn clipboard_action(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    Json(req): Json<ClipboardRequest>,
) -> ApiResult<Json<serde_json::Value>> {
    let dispatched = crate::db::dispatch_or_queue_task(
        &state,
        &hwid,
        PLUGIN_CLIPBOARD,
        ACTION_CLIPBOARD,
        &req,
    )
    .await?;

    log_activity(&state.db, Some(&hwid), "Clipboard request", Some(PLUGIN_CLIPBOARD));

    let message = if dispatched {
        "Clipboard task dispatched in real-time"
    } else {
        "Clipboard task queued for execution on next beacon"
    };

    Ok(Json(serde_json::json!({
        "status": "ok",
        "message": message
    })))
}
