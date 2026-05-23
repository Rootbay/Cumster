use axum::{extract::{Path, State}, Json};
use shared::protocol::command::ACTION_TASK_MANAGER;
use shared::models::taskmanager::TaskManagerRequest;
use crate::{state::AppState, error::ApiResult, auth::OperatorInfo, db::log_activity};

pub async fn taskmanager_action(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    Json(req): Json<TaskManagerRequest>,
) -> ApiResult<Json<serde_json::Value>> {
    let dispatched = crate::db::dispatch_or_queue_task(
        &state,
        &hwid,
        shared::protocol::command::PLUGIN_TASK_MANAGER,
        ACTION_TASK_MANAGER,
        &req,
    )
    .await?;

    log_activity(&state.db, Some(&hwid), "Task manager request", Some(5));

    let message = if dispatched {
        "Task manager request dispatched in real-time"
    } else {
        "Task manager request queued for execution on next beacon"
    };

    Ok(Json(serde_json::json!({
        "status": "ok",
        "message": message
    })))
}
