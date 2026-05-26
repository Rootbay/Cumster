use sqlx::SqlitePool;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use shared::protocol::command::PluginMessage;
use serde::Serialize;

pub fn log_activity(db: &SqlitePool, hwid: Option<&str>, action: &str, plugin_id: Option<u16>) {
    let db = db.clone();
    let hwid_owned = hwid.map(String::from);
    let action_owned = action.to_string();
    tokio::spawn(async move {
        let _ = sqlx::query("INSERT INTO activity_log (hwid, action, plugin_id) VALUES (?, ?, ?)")
            .bind(hwid_owned)
            .bind(action_owned)
            .bind(plugin_id.map(i32::from))
            .execute(&db)
            .await;
    });
}

pub async fn dispatch_or_queue_task<T: Serialize>(
    state: &AppState,
    hwid: &str,
    plugin_id: u16,
    action_id: u16,
    req: &T,
) -> ApiResult<bool> {
    let payload = bincode::serialize(req)
        .map_err(|_| ApiError::Internal("Serialization failed".to_string()))?;

    let msg = PluginMessage {
        plugin_id,
        action_id,
        payload,
    };

    let msg_blob = bincode::serialize(&msg)
        .map_err(|_| ApiError::Internal("Serialization failed".to_string()))?;

    // 1. Try real-time push via active input relay
    if let Some(tx) = state.input_relays.get(hwid) {
        if tx.send(msg_blob.clone()).is_ok() {
            return Ok(true); // Dispatched in real-time
        }
    }

    // 2. Fallback to SQLite queue for standard sleep/beacon
    let res = sqlx::query("INSERT INTO pending_tasks (hwid, task_blob) VALUES (?, ?)")
        .bind(hwid)
        .bind(msg_blob)
        .execute(&state.db)
        .await;

    if let Err(e) = res {
        if e.to_string().contains("FOREIGN KEY constraint failed") {
            return Err(ApiError::NotFound("Client not found".to_string()));
        }
        return Err(e.into());
    }

    Ok(false) // Queued for next beacon
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::AppState;
    use crate::plugins::PluginRegistry;
    use sqlx::{SqlitePool, Row};
    use std::sync::Arc;
    use dashmap::DashMap;
    use tokio::sync::{mpsc, watch};

    async fn setup_test_db() -> SqlitePool {
        let db = SqlitePool::connect("sqlite::memory:").await.unwrap();

        // Initialize schema
        sqlx::query(
            "CREATE TABLE clients (
                hwid TEXT PRIMARY KEY,
                info_json TEXT NOT NULL,
                last_seen DATETIME DEFAULT CURRENT_TIMESTAMP
            );"
        ).execute(&db).await.unwrap();

        sqlx::query(
            "CREATE TABLE pending_tasks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                hwid TEXT NOT NULL,
                task_blob BLOB NOT NULL,
                FOREIGN KEY(hwid) REFERENCES clients(hwid)
            );"
        ).execute(&db).await.unwrap();

        sqlx::query(
            "CREATE TABLE activity_log (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                hwid TEXT,
                action TEXT NOT NULL,
                plugin_id INTEGER,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            );"
        ).execute(&db).await.unwrap();

        db
    }

    #[tokio::test]
    async fn test_log_activity() {
        let db = setup_test_db().await;

        // Log an activity
        log_activity(&db, Some("test-hwid"), "login_attempt", Some(1));

        // Yield execution to allow the spawned task to complete
        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;

        // Verify database entry
        let row = sqlx::query("SELECT hwid, action, plugin_id FROM activity_log WHERE hwid = ?")
            .bind("test-hwid")
            .fetch_one(&db)
            .await
            .unwrap();

        assert_eq!(row.get::<String, _>("hwid"), "test-hwid");
        assert_eq!(row.get::<String, _>("action"), "login_attempt");
        assert_eq!(row.get::<i32, _>("plugin_id"), 1);
    }

    #[tokio::test]
    async fn test_dispatch_or_queue_task_fallback_to_queue() {
        let db = setup_test_db().await;

        // Insert client first to satisfy foreign key constraints
        sqlx::query("INSERT INTO clients (hwid, info_json) VALUES (?, ?)")
            .bind("client-1")
            .bind("{}")
            .execute(&db)
            .await
            .unwrap();

        let (quic_addr_tx, _) = watch::channel("127.0.0.1:4433".parse().unwrap());
        let state = AppState {
            db,
            plugin_registry: Arc::new(PluginRegistry::new()),
            frame_relays: Arc::new(DashMap::new()),
            input_relays: Arc::new(DashMap::new()),
            audio_relays: Arc::new(DashMap::new()),
            webcam_relays: Arc::new(DashMap::new()),
            keylogger_relays: Arc::new(DashMap::new()),
            chat_relays: Arc::new(DashMap::new()),
            operator_sessions: Arc::new(DashMap::new()),
            active_clients: Arc::new(DashMap::new()),
            geoip_city: Arc::new(None),
            geoip_asn: Arc::new(None),
            quic_addr_tx: Arc::new(quic_addr_tx),
            window_watcher_rules_cache: Arc::new(DashMap::new()),
            window_watcher_alerts_cache: Arc::new(DashMap::new()),
        };

        // Dispatch a task for client-1 (not active in input_relays)
        let dispatched = dispatch_or_queue_task(
            &state,
            "client-1",
            2, // plugin_id
            1, // action_id
            &"test-command-data", // req
        ).await.unwrap();

        // Should be queued (returned false)
        assert!(!dispatched);

        // Verify task was inserted in database
        let row = sqlx::query("SELECT hwid, task_blob FROM pending_tasks WHERE hwid = ?")
            .bind("client-1")
            .fetch_one(&state.db)
            .await
            .unwrap();

        assert_eq!(row.get::<String, _>("hwid"), "client-1");
        let blob = row.get::<Vec<u8>, _>("task_blob");
        assert!(!blob.is_empty());
    }

    #[tokio::test]
    async fn test_dispatch_or_queue_task_realtime_push() {
        let db = setup_test_db().await;

        // Insert client
        sqlx::query("INSERT INTO clients (hwid, info_json) VALUES (?, ?)")
            .bind("client-2")
            .bind("{}")
            .execute(&db)
            .await
            .unwrap();

        let (quic_addr_tx, _) = watch::channel("127.0.0.1:4433".parse().unwrap());
        let state = AppState {
            db,
            plugin_registry: Arc::new(PluginRegistry::new()),
            frame_relays: Arc::new(DashMap::new()),
            input_relays: Arc::new(DashMap::new()),
            audio_relays: Arc::new(DashMap::new()),
            webcam_relays: Arc::new(DashMap::new()),
            keylogger_relays: Arc::new(DashMap::new()),
            chat_relays: Arc::new(DashMap::new()),
            operator_sessions: Arc::new(DashMap::new()),
            active_clients: Arc::new(DashMap::new()),
            geoip_city: Arc::new(None),
            geoip_asn: Arc::new(None),
            quic_addr_tx: Arc::new(quic_addr_tx),
            window_watcher_rules_cache: Arc::new(DashMap::new()),
            window_watcher_alerts_cache: Arc::new(DashMap::new()),
        };

        // Insert active input relay channel
        let (tx, mut rx) = mpsc::unbounded_channel();
        state.input_relays.insert("client-2".to_string(), tx);

        // Dispatch task
        let dispatched = dispatch_or_queue_task(
            &state,
            "client-2",
            2,
            1,
            &"realtime-payload",
        ).await.unwrap();

        // Should be dispatched in real-time (returned true)
        assert!(dispatched);

        // Verify it was received on our channel
        let received_blob = rx.recv().await.unwrap();
        assert!(!received_blob.is_empty());

        // Verify it was NOT written to the database queue
        let count: i64 = sqlx::query("SELECT COUNT(*) as cnt FROM pending_tasks WHERE hwid = ?")
            .bind("client-2")
            .fetch_one(&state.db)
            .await
            .unwrap()
            .get("cnt");
        assert_eq!(count, 0);
    }
}
