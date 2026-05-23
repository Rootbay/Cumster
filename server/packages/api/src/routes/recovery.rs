use axum::{extract::{Path, State}, Json};
use shared::protocol::command::{PLUGIN_RECOVERY, ACTION_RECOVERY};
use shared::models::recovery::RecoveryRequest;
use crate::{state::AppState, error::ApiResult, auth::OperatorInfo, db::log_activity};

pub async fn trigger_recovery(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
) -> ApiResult<Json<serde_json::Value>> {
    let dispatched = crate::db::dispatch_or_queue_task(
        &state,
        &hwid,
        PLUGIN_RECOVERY,
        ACTION_RECOVERY,
        &RecoveryRequest::RecoverCredentials,
    )
    .await?;

    log_activity(&state.db, Some(&hwid), "Credential Recovery request", Some(13));

    let message = if dispatched {
        "Credential recovery task dispatched in real-time"
    } else {
        "Credential recovery task queued"
    };

    Ok(Json(serde_json::json!({
        "status": "ok",
        "message": message
    })))
}
