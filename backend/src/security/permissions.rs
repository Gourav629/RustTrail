use crate::security::jwt::{verify_access_token, Claims};
use crate::state::AppState;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{header, StatusCode};
use axum::Json;
use serde_json::json;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
    pub email: String,
    pub role: String,
}

impl From<Claims> for Option<AuthUser> {
    fn from(claims: Claims) -> Self {
        let user_id = Uuid::parse_str(&claims.sub).ok()?;
        Some(AuthUser {
            user_id,
            email: claims.email,
            role: claims.role,
        })
    }
}

pub fn auth_error(status: StatusCode, msg: &str) -> (StatusCode, Json<serde_json::Value>) {
    (status, Json(json!({ "error": msg })))
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = (StatusCode, Json<serde_json::Value>);

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let header_val = parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| auth_error(StatusCode::UNAUTHORIZED, "missing authorization header"))?;
        let token = header_val
            .strip_prefix("Bearer ")
            .ok_or_else(|| auth_error(StatusCode::UNAUTHORIZED, "invalid bearer scheme"))?;
        let claims = verify_access_token(&state.config.jwt_secret, token)
            .map_err(|_| auth_error(StatusCode::UNAUTHORIZED, "invalid or expired token"))?;
        Option::<AuthUser>::from(claims)
            .ok_or_else(|| auth_error(StatusCode::UNAUTHORIZED, "invalid token subject"))
    }
}

pub fn is_valid_device_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_device_id_chars() {
        assert!(is_valid_device_id("esp32_001"));
        assert!(is_valid_device_id("lab-node-2"));
        assert!(!is_valid_device_id("esp32/../../evil"));
        assert!(!is_valid_device_id(""));
    }
}
