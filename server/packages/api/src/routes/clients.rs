use crate::{auth::OperatorInfo, db::log_activity, error::ApiResult, state::AppState};
use axum::{
    extract::{Path, State},
    Json,
};
use serde::{Deserialize, Serialize};
use shared::models::client::ClientInfo;

#[derive(Deserialize, Serialize)]
pub struct NotePayload {
    pub note: String,
}

pub async fn list_clients(
    _operator: OperatorInfo,
    State(state): State<AppState>,
) -> ApiResult<Json<Vec<ClientInfo>>> {
    let mut clients = Vec::new();
    let records = sqlx::query("SELECT info_json, last_seen FROM clients")
        .fetch_all(&state.db)
        .await?;

    for record in records {
        use sqlx::Row;
        let info_json: String = record.get("info_json");
        let last_seen: Option<String> = record.try_get("last_seen").ok();
        if let Ok(mut info) = serde_json::from_str::<ClientInfo>(&info_json) {
            info.last_seen = last_seen;
            clients.push(info);
        }
    }

    Ok(Json(clients))
}

pub async fn delete_client(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
) -> ApiResult<Json<serde_json::Value>> {
    let mut tx = state.db.begin().await?;

    sqlx::query("DELETE FROM client_notes WHERE hwid = ?")
        .bind(&hwid)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM pending_tasks WHERE hwid = ?")
        .bind(&hwid)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM task_results WHERE hwid = ?")
        .bind(&hwid)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM clients WHERE hwid = ?")
        .bind(&hwid)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;

    log_activity(&state.db, Some(&hwid), "Client removed", None);

    Ok(Json(
        serde_json::json!({ "status": "ok", "message": "Client removed" }),
    ))
}

pub async fn get_client_note(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
) -> ApiResult<Json<NotePayload>> {
    let record = sqlx::query("SELECT note FROM client_notes WHERE hwid = ?")
        .bind(&hwid)
        .fetch_optional(&state.db)
        .await?;

    let note = match record {
        Some(row) => {
            use sqlx::Row;
            row.get::<String, _>("note")
        }
        None => String::new(),
    };

    Ok(Json(NotePayload { note }))
}

pub async fn update_client_note(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    Json(payload): Json<NotePayload>,
) -> ApiResult<Json<serde_json::Value>> {
    let client_exists: Option<String> =
        sqlx::query_scalar("SELECT hwid FROM clients WHERE hwid = ?")
            .bind(&hwid)
            .fetch_optional(&state.db)
            .await?;

    if client_exists.is_none() {
        return Err(crate::error::ApiError::NotFound(
            "Client not found".to_string(),
        ));
    }

    // UPSERT
    sqlx::query("INSERT INTO client_notes (hwid, note) VALUES (?, ?) ON CONFLICT(hwid) DO UPDATE SET note = excluded.note")
        .bind(&hwid)
        .bind(&payload.note)
        .execute(&state.db)
        .await?;

    log_activity(&state.db, Some(&hwid), "Client note updated", None);

    Ok(Json(
        serde_json::json!({ "status": "ok", "message": "Note updated" }),
    ))
}

#[derive(Deserialize, Serialize)]
pub struct GroupPayload {
    pub group: String,
}

pub async fn update_client_group(
    _operator: OperatorInfo,
    Path(hwid): Path<String>,
    State(state): State<AppState>,
    Json(payload): Json<GroupPayload>,
) -> ApiResult<Json<serde_json::Value>> {
    let client_record: Option<String> =
        sqlx::query_scalar("SELECT info_json FROM clients WHERE hwid = ?")
            .bind(&hwid)
            .fetch_optional(&state.db)
            .await?;

    let info_json = match client_record {
        Some(json) => json,
        None => {
            return Err(crate::error::ApiError::NotFound(
                "Client not found".to_string(),
            ));
        }
    };

    let mut client_info = serde_json::from_str::<ClientInfo>(&info_json)?;
    client_info.group = Some(payload.group);

    let updated_json = serde_json::to_string(&client_info)?;

    sqlx::query("UPDATE clients SET info_json = ? WHERE hwid = ?")
        .bind(&updated_json)
        .bind(&hwid)
        .execute(&state.db)
        .await?;

    log_activity(&state.db, Some(&hwid), "Client group updated", None);

    Ok(Json(
        serde_json::json!({ "status": "ok", "message": "Group updated" }),
    ))
}

