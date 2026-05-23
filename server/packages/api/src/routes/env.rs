use axum::{extract::{Path, State}, Json};
use shared::protocol::command::ACTION_ENV;
use shared::models::env::EnvRequest;
use crate::{state::AppState, error::ApiResult, auth::OperatorInfo, db::log_activity};

pub async fn env_action(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    Json(req): Json<EnvRequest>,
) -> ApiResult<Json<serde_json::Value>> {
    let dispatched = crate::db::dispatch_or_queue_task(
        &state,
        &hwid,
        shared::protocol::command::PLUGIN_ENV,
        ACTION_ENV,
        &req,
    )
    .await?;

    log_activity(&state.db, Some(&hwid), "Environment Variables request", Some(12));

    let message = if dispatched {
        "Environment variables task dispatched in real-time"
    } else {
        "Environment variables task queued"
    };

    Ok(Json(serde_json::json!({
        "status": "ok",
        "message": message
    })))
}
