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

    // Use the in-memory active_clients DashMap for accurate, real-time online count.
    // This map is updated on every heartbeat and every streaming frame, so it's always
    // fresh — much more accurate than the SQL last_seen timestamp which has write lag.
    let now = std::time::Instant::now();
    let online_clients: i64 = state.active_clients.iter()
        .filter(|entry| now.duration_since(*entry.value()).as_secs() < 60)
        .count() as i64;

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

    let mut hwid_to_username = std::collections::HashMap::new();

    // 1. Fetch from persistent table hwid_usernames
    if let Ok(persistent_rows) = sqlx::query("SELECT hwid, username FROM hwid_usernames")
        .fetch_all(&state.db)
        .await
    {
        for row in persistent_rows {
            let hwid: String = row.get("hwid");
            let username: String = row.get("username");
            hwid_to_username.insert(hwid, username);
        }
    }

    // 2. Fallback to active clients table if any are not in the persistent table yet
    if let Ok(active_rows) = sqlx::query("SELECT hwid, info_json FROM clients")
        .fetch_all(&state.db)
        .await
    {
        for row in active_rows {
            let hwid: String = row.get("hwid");
            if !hwid_to_username.contains_key(&hwid) {
                let info_json: String = row.get("info_json");
                if let Ok(info) = serde_json::from_str::<shared::models::client::ClientInfo>(&info_json) {
                    hwid_to_username.insert(hwid, info.username);
                }
            }
        }
    }

    let recent_activity: Vec<ActivityEntry> = activity_rows
        .iter()
        .map(|r| {
            let entry_hwid: Option<String> = r.try_get("hwid").ok();
            let display_name = entry_hwid
                .as_ref()
                .and_then(|h| hwid_to_username.get(h).cloned())
                .or(entry_hwid);

            ActivityEntry {
                id: r.get("id"),
                hwid: display_name,
                action: r.get("action"),
                plugin_id: r.try_get::<i32, _>("plugin_id").ok().map(|p| p as u16),
                created_at: r.get("created_at"),
            }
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
