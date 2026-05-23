use axum::{extract::{Path, State}, Json};
use shared::models::network_bench::NetworkBenchAction;
use crate::{state::AppState, error::ApiResult, auth::OperatorInfo, db::log_activity};

#[derive(serde::Deserialize)]
pub struct NetworkBenchRequest {
    pub ping_count: Option<u32>,
    pub chunk_count: Option<u32>,
    pub chunk_size: Option<u32>,
}

pub async fn start_network_bench(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    Json(req): Json<NetworkBenchRequest>,
) -> ApiResult<Json<serde_json::Value>> {
    let action = NetworkBenchAction::Start {
        ping_count: req.ping_count.unwrap_or(20),
        chunk_count: req.chunk_count.unwrap_or(10),
        chunk_size: req.chunk_size.unwrap_or(512 * 1024),
    };

    let dispatched = crate::db::dispatch_or_queue_task(
        &state,
        &hwid,
        shared::protocol::command::PLUGIN_NETWORK_BENCH,
        shared::protocol::command::ACTION_NET_BENCH_START,
        &action,
    )
    .await?;

    log_activity(&state.db, Some(&hwid), "Network benchmark triggered", Some(14));

    let message = if dispatched {
        "Network benchmark dispatched in real-time"
    } else {
        "Network benchmark queued for execution on next beacon"
    };

    Ok(Json(serde_json::json!({
        "status": "ok",
        "message": message
    })))
}
