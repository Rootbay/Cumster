use axum::{extract::State, Json};
use shared::models::auth::{LoginRequest, LoginResponse, OperatorInfo};
use crate::{state::AppState, error::{ApiError, ApiResult}, db::log_activity};
use crate::auth::generate_token;
use argon2::{Argon2, PasswordHash, PasswordVerifier};

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> ApiResult<Json<LoginResponse>> {
    let row = sqlx::query(
        "SELECT id, username, role, created_at, password_hash FROM operators WHERE username = ?"
    )
    .bind(&req.username)
    .fetch_optional(&state.db)
    .await?;

    let row = row.ok_or(ApiError::Unauthorized)?;

    let stored_hash: String = sqlx::Row::get(&row, "password_hash");
    let parsed_hash = PasswordHash::new(&stored_hash).map_err(|_| ApiError::Unauthorized)?;
    if Argon2::default().verify_password(req.password.as_bytes(), &parsed_hash).is_err() {
        return Err(ApiError::Unauthorized);
    }

    use sqlx::Row;
    let operator = OperatorInfo {
        id: row.get("id"),
        username: row.get("username"),
        role: row.get("role"),
        created_at: row.get("created_at"),
    };

    let token = generate_token();
    sqlx::query("INSERT INTO operator_sessions (operator_id, token) VALUES (?, ?)")
        .bind(operator.id)
        .bind(&token)
        .execute(&state.db)
        .await?;

    log_activity(
        &state.db,
        None,
        &format!("Operator '{}' logged in", operator.username),
        None,
    );

    Ok(Json(LoginResponse { token, operator }))
}

pub async fn auth_me(
    operator: OperatorInfo,
) -> ApiResult<Json<OperatorInfo>> {
    Ok(Json(operator))
}

pub async fn logout(
    headers: axum::http::HeaderMap,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
    State(state): State<AppState>,
) -> ApiResult<Json<serde_json::Value>> {
    let mut token = None;

    if let Some(auth_header) = headers.get("authorization") {
        if let Ok(auth_str) = auth_header.to_str() {
            if let Some(t) = auth_str.strip_prefix("Bearer ") {
                token = Some(t.to_string());
            }
        }
    }

    if token.is_none() {
        if let Some(t) = params.get("token") {
            token = Some(t.clone());
        }
    }

    let token = token.ok_or(ApiError::Unauthorized)?;

    // 1. Evict from in-memory cache
    state.operator_sessions.remove(&token);

    // 2. Delete from database
    sqlx::query("DELETE FROM operator_sessions WHERE token = ?")
        .bind(&token)
        .execute(&state.db)
        .await?;

    Ok(Json(serde_json::json!({ "status": "ok", "message": "Logged out successfully" })))
}
