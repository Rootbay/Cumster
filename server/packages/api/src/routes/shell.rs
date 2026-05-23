use axum::{extract::{Path, State}, Json};
use shared::models::shell::{ShellRequest, ShellStreamRequest, ShellStreamInput};
use crate::{state::AppState, error::ApiResult, auth::OperatorInfo, db::log_activity};

pub async fn execute_command(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    Json(req): Json<ShellRequest>,
) -> ApiResult<Json<serde_json::Value>> {
    let dispatched = crate::db::dispatch_or_queue_task(
        &state,
        &hwid,
        shared::protocol::command::PLUGIN_SHELL,
        shared::protocol::command::ACTION_EXECUTE_CMD,
        &req,
    )
    .await?;

    log_activity(
        &state.db,
        Some(&hwid),
        &format!("Shell command: {}", req.command),
        Some(2),
    );

    let message = if dispatched {
        "Task dispatched for real-time execution"
    } else {
        "Task queued for execution on next beacon"
    };

    Ok(Json(serde_json::json!({
        "status": "ok",
        "message": message
    })))
}

pub async fn execute_stream_command(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    Json(req): Json<ShellStreamRequest>,
) -> ApiResult<Json<serde_json::Value>> {
    let dispatched = crate::db::dispatch_or_queue_task(
        &state,
        &hwid,
        shared::protocol::command::PLUGIN_SHELL,
        shared::protocol::command::ACTION_EXECUTE_STREAM,
        &req,
    )
    .await?;

    log_activity(
        &state.db,
        Some(&hwid),
        &format!("Shell stream: {}", req.command),
        Some(2),
    );

    let message = if dispatched {
        "Task dispatched"
    } else {
        "Task queued"
    };

    Ok(Json(serde_json::json!({
        "status": "ok",
        "message": message
    })))
}

pub async fn stream_input_command(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    Json(req): Json<ShellStreamInput>,
) -> ApiResult<Json<serde_json::Value>> {
    let dispatched = crate::db::dispatch_or_queue_task(
        &state,
        &hwid,
        shared::protocol::command::PLUGIN_SHELL,
        shared::protocol::command::ACTION_STREAM_INPUT,
        &req,
    )
    .await?;

    let message = if dispatched {
        "Input sent directly"
    } else {
        "Input queued"
    };

    Ok(Json(serde_json::json!({
        "status": "ok",
        "message": message
    })))
}
