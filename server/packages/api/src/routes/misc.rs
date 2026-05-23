use axum::{extract::{Path, State}, Json};
use shared::models::misc::OpenUrlRequest;
use crate::{state::AppState, error::ApiResult, auth::OperatorInfo, db::log_activity};

pub async fn open_url(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    Json(req): Json<OpenUrlRequest>,
) -> ApiResult<Json<serde_json::Value>> {
    let dispatched = crate::db::dispatch_or_queue_task(
        &state,
        &hwid,
        shared::protocol::command::PLUGIN_MISC,
        shared::protocol::command::ACTION_OPEN_URL,
        &req,
    )
    .await?;

    log_activity(
        &state.db,
        Some(&hwid),
        &format!("Open URL in browser ({}) -> {}", req.browser, req.url),
        Some(10),
    );

    let message = if dispatched {
        "Request dispatched to online client"
    } else {
        "Request queued for next beacon check-in"
    };

    Ok(Json(serde_json::json!({
        "status": "ok",
        "message": message,
        "dispatched": dispatched
    })))
}
