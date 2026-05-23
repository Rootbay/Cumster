use axum::{extract::{Path, State}, Json};
use shared::protocol::command::ACTION_REGISTRY;
use shared::models::registry::RegistryRequest;
use crate::{state::AppState, error::ApiResult, auth::OperatorInfo, db::log_activity};

pub async fn registry_action(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    Json(req): Json<RegistryRequest>,
) -> ApiResult<Json<serde_json::Value>> {
    let dispatched = crate::db::dispatch_or_queue_task(
        &state,
        &hwid,
        shared::protocol::command::PLUGIN_REGISTRY,
        ACTION_REGISTRY,
        &req,
    )
    .await?;

    log_activity(&state.db, Some(&hwid), "Registry request", Some(8));

    let message = if dispatched {
        "Registry task dispatched in real-time"
    } else {
        "Registry task queued"
    };

    Ok(Json(serde_json::json!({
        "status": "ok",
        "message": message
    })))
}
