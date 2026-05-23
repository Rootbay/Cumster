use axum::{
    extract::{Path, Query, State},
    Json,
};
use shared::models::audio::AudioResponse;
use shared::models::filemanager::FileResponse;
use shared::models::remotedesktop::RemoteDesktopResponse;
use shared::models::shell::ShellResponse;
use shared::models::task::TaskResult;
use shared::models::taskmanager::TaskManagerResponse;
use shared::models::registry::RegistryResponse;
use shared::models::clipboard::ClipboardResponse;

use crate::state::AppState;
use crate::auth::OperatorInfo;
use crate::error::ApiResult;

#[derive(serde::Deserialize)]
pub struct ResultsQuery {
    pub plugin_id: Option<i32>,
    pub since_id: Option<i64>,
    pub desc: Option<bool>,
}

pub async fn get_results(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    Query(params): Query<ResultsQuery>,
    State(state): State<AppState>,
) -> ApiResult<Json<Vec<TaskResult>>> {
    let since_id = params.since_id.unwrap_or(0);

    let desc = params.desc.unwrap_or(false);
    let order_clause = if desc { "ORDER BY id DESC" } else { "ORDER BY id ASC" };

    let records = if let Some(pid) = params.plugin_id {
        sqlx::query(&format!(
            "SELECT id, hwid, plugin_id, status, message, data, created_at FROM task_results WHERE hwid = ? AND plugin_id = ? AND id > ? {order_clause} LIMIT 100"
        ))
        .bind(&hwid)
        .bind(pid)
        .bind(since_id)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default()
    } else {
        sqlx::query(&format!(
            "SELECT id, hwid, plugin_id, status, message, data, created_at FROM task_results WHERE hwid = ? AND id > ? {order_clause} LIMIT 100"
        ))
        .bind(&hwid)
        .bind(since_id)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default()
    };

    let mut results = Vec::new();
    for row in records {
        use sqlx::Row;
        let id: i64 = row.get("id");
        let hwid_db: String = row.get("hwid");
        let plugin_id: i32 = row.get("plugin_id");
        let status: String = row.get("status");
        let message: Option<String> = row.try_get("message").ok();
        let raw_data: Option<Vec<u8>> = row.try_get("data").ok().flatten();
        let created_at: String = row.get("created_at");

        // Decode bincode data to JSON based on plugin_id
        let decoded_data = raw_data.and_then(|data| {
            match plugin_id {
                2 => {
                    // Shell plugin
                    bincode::deserialize::<ShellResponse>(&data)
                        .ok()
                        .and_then(|r| serde_json::to_value(r).ok())
                        .or_else(|| {
                            bincode::deserialize::<shared::models::shell::ShellStreamOutput>(&data)
                                .ok()
                                .and_then(|r| serde_json::to_value(r).ok())
                        })
                }
                3 => {
                    // File manager plugin
                    bincode::deserialize::<FileResponse>(&data)
                        .ok()
                        .and_then(|r| serde_json::to_value(r).ok())
                }
                4 => {
                    // Remote desktop plugin
                    bincode::deserialize::<RemoteDesktopResponse>(&data)
                        .ok()
                        .and_then(|resp| {
                            match &resp {
                                RemoteDesktopResponse::Frame { nal_data, .. } => {
                                    // Base64-encode the NAL data for the UI to consume
                                    use base64::Engine;
                                    let b64 =
                                        base64::engine::general_purpose::STANDARD.encode(nal_data);
                                    let mut val = serde_json::to_value(&resp).ok()?;
                                    if let Some(obj) = val.get_mut("Frame") {
                                        obj["nal_data_b64"] = serde_json::Value::String(b64);
                                        // Remove raw bytes from JSON to keep payload size reasonable
                                        obj["nal_data"] = serde_json::Value::Null;
                                    }
                                    Some(val)
                                }
                                _ => serde_json::to_value(&resp).ok(),
                            }
                        })
                }
                5 => {
                    // Task manager plugin
                    bincode::deserialize::<TaskManagerResponse>(&data)
                        .ok()
                        .and_then(|r| serde_json::to_value(r).ok())
                }
                6 => {
                    // Audio plugin
                    match bincode::deserialize::<AudioResponse>(&data) {
                        Ok(r) => serde_json::to_value(r).ok(),
                        Err(e) => {
                            tracing::error!("Audio response deserialization failed: {:?}", e);
                            None
                        }
                    }
                }
                7 => {
                    // Webcam plugin
                    bincode::deserialize::<shared::models::webcam::WebcamResponse>(&data)
                        .ok()
                        .and_then(|r| serde_json::to_value(r).ok())
                }
                8 => {
                    // Registry plugin
                    bincode::deserialize::<RegistryResponse>(&data)
                        .ok()
                        .and_then(|r| serde_json::to_value(r).ok())
                }
                9 => {
                    // Clipboard plugin
                    bincode::deserialize::<ClipboardResponse>(&data)
                        .ok()
                        .and_then(|r| serde_json::to_value(r).ok())
                }
                12 => {
                    // Env plugin
                    bincode::deserialize::<shared::models::env::EnvResponse>(&data)
                        .ok()
                        .and_then(|r| serde_json::to_value(r).ok())
                }
                13 => {
                    // Recovery plugin
                    use std::io::Read;
                    use flate2::read::GzDecoder;
                    let mut decoder = GzDecoder::new(&data[..]);
                    let mut decompressed_data = Vec::new();
                    if decoder.read_to_end(&mut decompressed_data).is_ok() {
                        bincode::deserialize::<shared::models::recovery::RecoveryResponse>(&decompressed_data)
                            .ok()
                            .and_then(|r| serde_json::to_value(r).ok())
                    } else {
                        bincode::deserialize::<shared::models::recovery::RecoveryResponse>(&data)
                            .ok()
                            .and_then(|r| serde_json::to_value(r).ok())
                    }
                }
                _ => None,


            }
        });

        results.push(TaskResult {
            id,
            hwid: hwid_db,
            plugin_id: plugin_id as u16,
            status,
            message,
            data: decoded_data,
            created_at,
        });
    }

    Ok(Json(results))
}
