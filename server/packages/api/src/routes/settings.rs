use axum::{extract::State, Json};
use shared::models::auth::SettingsMap;
use crate::{state::AppState, error::ApiResult, auth::OperatorInfo, db::log_activity};

pub async fn get_settings(
    _operator: OperatorInfo,
    State(state): State<AppState>,
) -> ApiResult<Json<SettingsMap>> {
    use sqlx::Row;
    let rows = sqlx::query("SELECT key, value FROM settings")
        .fetch_all(&state.db)
        .await?;

    let mut map = SettingsMap::new();
    for row in rows {
        let k: String = row.get("key");
        let v: String = row.get("value");
        map.insert(k, v);
    }
    Ok(Json(map))
}

pub async fn update_settings(
    operator: OperatorInfo,
    State(state): State<AppState>,
    Json(settings): Json<SettingsMap>,
) -> ApiResult<Json<serde_json::Value>> {
    let allowed = [
        "theme",
        "animations",
        "quic_port",
        "two_factor",
        "notifications",
        "payload_key",
        "stager_url",
    ];
    for (key, value) in &settings {
        if !allowed.contains(&key.as_str()) {
            continue;
        }
        sqlx::query(
            "INSERT OR REPLACE INTO settings (key, value, updated_at) VALUES (?, ?, CURRENT_TIMESTAMP)"
        )
        .bind(key)
        .bind(value)
        .execute(&state.db)
        .await?;
    }

    log_activity(
        &state.db,
        None,
        &format!("settings_update by {}", operator.username),
        None,
    );
    Ok(Json(serde_json::json!({ "status": "ok" })))
}

pub async fn restart_listener(
    operator: OperatorInfo,
    State(state): State<AppState>,
) -> ApiResult<Json<serde_json::Value>> {
    log_activity(
        &state.db,
        None,
        &format!("restart_listener by {}", operator.username),
        None,
    );
    tracing::info!("Restart listener requested by {}", operator.username);

    // 1. Read updated quic_port from database
    use sqlx::Row;
    let quic_port: String = sqlx::query("SELECT value FROM settings WHERE key = 'quic_port'")
        .fetch_one(&state.db)
        .await.map_or_else(|_| "4433".to_string(), |row| row.get("value"));

    // 2. Parse into SocketAddr
    let bind_addr: std::net::SocketAddr = match format!("127.0.0.1:{quic_port}").parse() {
        Ok(addr) => addr,
        Err(e) => {
            tracing::error!("Invalid quic_port value '{}': {}", quic_port, e);
            return Ok(Json(serde_json::json!({
                "status": "error",
                "message": format!("Invalid port format '{}': {}", quic_port, e)
            })));
        }
    };

    // 3. Send new bind address to the watch channel to trigger the restart
    if let Err(e) = state.quic_addr_tx.send(bind_addr) {
        tracing::error!("Failed to send updated bind address: {}", e);
        return Ok(Json(serde_json::json!({
            "status": "error",
            "message": "Listener loop not running or channel closed"
        })));
    }

    Ok(Json(
        serde_json::json!({ "status": "ok", "message": "Listener restart queued" }),
    ))
}
