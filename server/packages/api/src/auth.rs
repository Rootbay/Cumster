use axum::{
    async_trait,
    extract::FromRequestParts,
    http::request::Parts,
};
pub use shared::models::auth::OperatorInfo;
use sqlx::Row;
use crate::{state::AppState, error::ApiError};

#[async_trait]
impl FromRequestParts<AppState> for OperatorInfo {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let mut token = None;

        if let Some(auth_header) = parts.headers.get("authorization") {
            if let Ok(auth_str) = auth_header.to_str() {
                if let Some(t) = auth_str.strip_prefix("Bearer ") {
                    token = Some(t.to_string());
                }
            }
        }

        if token.is_none() {
            if let Ok(axum::extract::Query(params)) = axum::extract::Query::<std::collections::HashMap<String, String>>::from_request_parts(parts, state).await {
                if let Some(t) = params.get("token") {
                    token = Some(t.clone());
                }
            }
        }

        let token = token.ok_or(ApiError::Unauthorized)?;

        // Try getting from cache first
        if let Some(op_info) = state.operator_sessions.get(&token) {
            return Ok(op_info.clone());
        }

        let row = sqlx::query(
            "SELECT o.id, o.username, o.role, o.created_at \
             FROM operators o \
             JOIN operator_sessions s ON o.id = s.operator_id \
             WHERE s.token = ?"
        )
            .bind(&token)
            .fetch_optional(&state.db)
            .await?
            .ok_or(ApiError::Unauthorized)?;

        let op_info = OperatorInfo {
            id: row.get("id"),
            username: row.get("username"),
            role: row.get("role"),
            created_at: row.get("created_at"),
        };

        // Populate cache
        state.operator_sessions.insert(token, op_info.clone());

        Ok(op_info)
    }
}

pub fn hash_password(password: &str) -> String {
    use argon2::{
        password_hash::{rand_core::OsRng, PasswordHasher, SaltString},
        Argon2,
    };
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default().hash_password(password.as_bytes(), &salt).unwrap().to_string()
}

#[must_use] 
pub fn generate_token() -> String {
    uuid::Uuid::new_v4().to_string()
}

pub async fn authenticate(headers: &axum::http::HeaderMap, db: &sqlx::SqlitePool) -> Result<OperatorInfo, axum::http::StatusCode> {
    let auth_header = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .ok_or(axum::http::StatusCode::UNAUTHORIZED)?;

    let token = auth_header
        .strip_prefix("Bearer ")
        .ok_or(axum::http::StatusCode::UNAUTHORIZED)?;

    let row = sqlx::query(
        "SELECT o.id, o.username, o.role, o.created_at \
         FROM operators o \
         JOIN operator_sessions s ON o.id = s.operator_id \
         WHERE s.token = ?"
    )
        .bind(token)
        .fetch_optional(db)
        .await
        .map_err(|_| axum::http::StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(axum::http::StatusCode::UNAUTHORIZED)?;

    Ok(OperatorInfo {
        id: row.get("id"),
        username: row.get("username"),
        role: row.get("role"),
        created_at: row.get("created_at"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hash_password() {
        let password = "my-secure-password";
        let hash = hash_password(password);
        
        assert_ne!(hash, password);
        assert!(hash.starts_with("$argon2"));

        // Test that salt ensures consecutive hashes of the same password are distinct
        let hash2 = hash_password(password);
        assert_ne!(hash, hash2);
    }

    #[test]
    fn test_generate_token() {
        let t1 = generate_token();
        let t2 = generate_token();
        
        assert!(!t1.is_empty());
        assert!(!t2.is_empty());
        assert_ne!(t1, t2);

        // Verify it is a valid UUID string format
        assert_eq!(t1.len(), 36);
        assert_eq!(t1.chars().filter(|&c| c == '-').count(), 4);
    }
}
