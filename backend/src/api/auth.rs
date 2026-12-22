use crate::database::repository;
use crate::security::jwt::{generate_refresh_token, hash_refresh_token, issue_access_token};
use crate::security::password::{hash_password, verify_password};
use crate::security::permissions::auth_error;
use crate::state::AppState;
use axum::extract::State;
use axum::http::StatusCode;
use axum::Json;
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;

#[derive(Debug, Deserialize)]
pub struct CredentialsRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
    pub token_type: &'static str,
    pub email: String,
}

async fn issue_token_pair(
    state: &AppState,
    user_id: uuid::Uuid,
    email: &str,
    role: &str,
) -> Result<AuthResponse, (StatusCode, Json<serde_json::Value>)> {
    let access_token = issue_access_token(
        &state.config.jwt_secret,
        user_id,
        email,
        role,
        state.config.jwt_access_ttl_secs,
    )
    .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "token issue failed"))?;

    let refresh_token = generate_refresh_token();
    let token_hash = hash_refresh_token(&refresh_token);
    let expires_at = Utc::now() + Duration::seconds(state.config.jwt_refresh_ttl_secs);
    repository::store_refresh_token(&state.db, user_id, &token_hash, expires_at)
        .await
        .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;

    Ok(AuthResponse {
        access_token,
        refresh_token,
        expires_in: state.config.jwt_access_ttl_secs,
        token_type: "Bearer",
        email: email.to_string(),
    })
}

pub async fn register(
    State(state): State<AppState>,
    Json(body): Json<CredentialsRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), (StatusCode, Json<serde_json::Value>)> {
    let email = body.email.trim().to_lowercase();
    if !email.contains('@') || email.len() < 5 {
        return Err(auth_error(StatusCode::BAD_REQUEST, "invalid email address"));
    }
    if body.password.len() < 8 {
        return Err(auth_error(
            StatusCode::BAD_REQUEST,
            "password must be at least 8 characters",
        ));
    }

    let hash = hash_password(&body.password)
        .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "password hashing failed"))?;
    let user = repository::create_user(&state.db, &email, &hash)
        .await
        .map_err(|_| auth_error(StatusCode::CONFLICT, "email already registered"))?;

    let resp = issue_token_pair(&state, user.id, &user.email, &user.role).await?;
    Ok((StatusCode::CREATED, Json(resp)))
}

pub async fn login(
    State(state): State<AppState>,
    Json(body): Json<CredentialsRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, Json<serde_json::Value>)> {
    let email = body.email.trim().to_lowercase();
    let user = repository::find_user_by_email(&state.db, &email)
        .await
        .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?
        .ok_or_else(|| auth_error(StatusCode::UNAUTHORIZED, "invalid credentials"))?;

    if !verify_password(&body.password, &user.password_hash) {
        return Err(auth_error(StatusCode::UNAUTHORIZED, "invalid credentials"));
    }

    let resp = issue_token_pair(&state, user.id, &user.email, &user.role).await?;
    Ok(Json(resp))
}

pub async fn refresh(
    State(state): State<AppState>,
    Json(body): Json<RefreshRequest>,
) -> Result<Json<AuthResponse>, (StatusCode, Json<serde_json::Value>)> {
    if body.refresh_token.trim().is_empty() {
        return Err(auth_error(StatusCode::BAD_REQUEST, "missing refresh_token"));
    }
    let token_hash = hash_refresh_token(body.refresh_token.trim());
    let user = repository::consume_refresh_token(&state.db, &token_hash)
        .await
        .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?
        .ok_or_else(|| auth_error(StatusCode::UNAUTHORIZED, "invalid or expired refresh token"))?;

    let resp = issue_token_pair(&state, user.id, &user.email, &user.role).await?;
    Ok(Json(resp))
}

pub async fn logout(
    State(state): State<AppState>,
    Json(body): Json<RefreshRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    let token_hash = hash_refresh_token(body.refresh_token.trim());
    repository::revoke_refresh_token(&state.db, &token_hash)
        .await
        .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    Ok(Json(json!({ "status": "logged_out" })))
}
