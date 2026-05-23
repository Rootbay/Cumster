use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use shared::models::filemanager::FileAction;
use shared::protocol::command::{ACTION_FILE_OP, PLUGIN_FILE_MANAGER};
use crate::state::AppState;
use crate::db::log_activity;
use crate::auth::OperatorInfo;

pub async fn file_operation(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    Json(req): Json<FileAction>,
) -> axum::response::Response {

    match crate::db::dispatch_or_queue_task(
        &state,
        &hwid,
        PLUGIN_FILE_MANAGER,
        ACTION_FILE_OP,
        &req,
    )
    .await
    {
        Ok(dispatched) => {
            log_activity(&state.db, Some(&hwid), "File operation", Some(3));
            let message = if dispatched {
                "File operation dispatched in real-time"
            } else {
                "File operation queued for next beacon"
            };
            axum::response::Response::builder()
                .status(StatusCode::ACCEPTED)
                .body(axum::body::Body::from(message))
                .unwrap()
        }
        Err(e) => {
            let status = if let crate::error::ApiError::NotFound(_) = e {
                StatusCode::NOT_FOUND
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };
            axum::response::Response::builder()
                .status(status)
                .body(axum::body::Body::from(if status == StatusCode::NOT_FOUND { "Client not found" } else { "Failed to queue file operation" }))
                .unwrap()
        }
    }
}
