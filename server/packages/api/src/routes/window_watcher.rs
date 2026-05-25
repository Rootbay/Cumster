use axum::{extract::{Path, State}, Json};
use crate::{state::AppState, error::ApiResult, auth::OperatorInfo};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct RuleRequest {
    pub pattern: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DbWatcherRule {
    pub id: i64,
    pub hwid: String,
    pub pattern: String,
    pub created_at: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct DbWatcherAlert {
    pub id: i64,
    pub hwid: String,
    pub window_title: String,
    pub matched_pattern: String,
    pub created_at: String,
}

pub async fn list_rules(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
) -> ApiResult<Json<Vec<DbWatcherRule>>> {
    use sqlx::Row;
    let rows = sqlx::query(
        "SELECT id, hwid, pattern, created_at FROM window_watcher_rules WHERE hwid = ? OR hwid = 'ALL' ORDER BY id DESC"
    )
    .bind(&hwid)
    .fetch_all(&state.db)
    .await?;

    let rules = rows
        .into_iter()
        .map(|r| DbWatcherRule {
            id: r.get("id"),
            hwid: r.get("hwid"),
            pattern: r.get("pattern"),
            created_at: r.get("created_at"),
        })
        .collect();

    Ok(Json(rules))
}

pub async fn add_rule(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    Json(req): Json<RuleRequest>,
) -> ApiResult<Json<serde_json::Value>> {
    let pattern = req.pattern.trim().to_string();
    if pattern.is_empty() {
        return Ok(Json(serde_json::json!({ "status": "error", "message": "Pattern cannot be empty" })));
    }

    sqlx::query(
        "INSERT INTO window_watcher_rules (hwid, pattern) VALUES (?, ?)",
    )
    .bind(&hwid)
    .bind(&pattern)
    .execute(&state.db)
    .await?;

    state.window_watcher_rules_cache.clear();

    Ok(Json(serde_json::json!({ "status": "ok" })))
}

pub async fn delete_rule(
    _operator: OperatorInfo,
    Path(_hwid): Path<String>,
    Path(rule_id): Path<i64>,
    State(state): State<AppState>,
) -> ApiResult<Json<serde_json::Value>> {
    sqlx::query("DELETE FROM window_watcher_rules WHERE id = ?")
        .bind(rule_id)
        .execute(&state.db)
        .await?;

    state.window_watcher_rules_cache.clear();

    Ok(Json(serde_json::json!({ "status": "ok" })))
}

pub async fn list_alerts(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
) -> ApiResult<Json<Vec<DbWatcherAlert>>> {
    use sqlx::Row;
    let rows = sqlx::query(
        "SELECT id, hwid, window_title, matched_pattern, created_at FROM window_watcher_alerts WHERE hwid = ? ORDER BY id DESC"
    )
    .bind(&hwid)
    .fetch_all(&state.db)
    .await?;

    let alerts = rows
        .into_iter()
        .map(|r| DbWatcherAlert {
            id: r.get("id"),
            hwid: r.get("hwid"),
            window_title: r.get("window_title"),
            matched_pattern: r.get("matched_pattern"),
            created_at: r.get("created_at"),
        })
        .collect();

    Ok(Json(alerts))
}

pub async fn delete_alert(
    _operator: OperatorInfo,
    Path(_hwid): Path<String>,
    Path(alert_id): Path<i64>,
    State(state): State<AppState>,
) -> ApiResult<Json<serde_json::Value>> {
    sqlx::query("DELETE FROM window_watcher_alerts WHERE id = ?")
        .bind(alert_id)
        .execute(&state.db)
        .await?;

    Ok(Json(serde_json::json!({ "status": "ok" })))
}
