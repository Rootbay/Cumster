use axum::{extract::State, Json};
use shared::models::auth::{DashboardStats, ActivityEntry};
use crate::{state::AppState, error::ApiResult, auth::OperatorInfo};

pub async fn dashboard_stats(
    _operator: OperatorInfo,
    State(state): State<AppState>,
) -> ApiResult<Json<DashboardStats>> {
    use sqlx::Row;

    let total_clients: i64 = sqlx::query("SELECT COUNT(*) as cnt FROM clients")
        .fetch_one(&state.db)
        .await
        .map_or(0, |r| r.get("cnt"));

    let online_clients: i64 = sqlx::query(
        "SELECT COUNT(*) as cnt FROM clients WHERE last_seen > datetime('now', '-60 seconds')",
    )
    .fetch_one(&state.db)
    .await
    .map_or(0, |r| r.get("cnt"));

    let pending_tasks: i64 = sqlx::query("SELECT COUNT(*) as cnt FROM pending_tasks")
        .fetch_one(&state.db)
        .await
        .map_or(0, |r| r.get("cnt"));

    let total_results: i64 = sqlx::query("SELECT COUNT(*) as cnt FROM task_results")
        .fetch_one(&state.db)
        .await
        .map_or(0, |r| r.get("cnt"));

    let activity_rows = sqlx::query(
        "SELECT id, hwid, action, plugin_id, created_at FROM activity_log ORDER BY id DESC LIMIT 25"
    ).fetch_all(&state.db).await.unwrap_or_default();

    let recent_activity: Vec<ActivityEntry> = activity_rows
        .iter()
        .map(|r| ActivityEntry {
            id: r.get("id"),
            hwid: r.try_get("hwid").ok(),
            action: r.get("action"),
            plugin_id: r.try_get::<i32, _>("plugin_id").ok().map(|p| p as u16),
            created_at: r.get("created_at"),
        })
        .collect();

    let stats = DashboardStats {
        total_clients: total_clients as u64,
        online_clients: online_clients as u64,
        offline_clients: (total_clients - online_clients).max(0) as u64,
        pending_tasks: pending_tasks as u64,
        total_results: total_results as u64,
        recent_activity,
    };

    Ok(Json(stats))
}
