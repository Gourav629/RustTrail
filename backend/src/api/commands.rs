use crate::database::repository;
use crate::security::permissions::{auth_error, is_valid_device_id, AuthUser};
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

const MIN_INTERVAL_MS: u64 = 500;
const MAX_INTERVAL_MS: u64 = 60_000;

#[derive(Debug, Deserialize, Serialize)]
pub struct DeviceCommandRequest {
    pub command: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interval_ms: Option<u64>,
}

pub fn validate_command(cmd: &DeviceCommandRequest) -> Result<Value, &'static str> {
    match cmd.command.as_str() {
        "request_reading" | "request_diagnostics" | "restart" => {
            Ok(json!({ "command": cmd.command }))
        }
        "set_interval" => {
            let ms = cmd.interval_ms.ok_or("interval_ms required for set_interval")?;
            if !(MIN_INTERVAL_MS..=MAX_INTERVAL_MS).contains(&ms) {
                return Err("interval_ms must be between 500 and 60000");
            }
            Ok(json!({ "command": "set_interval", "interval_ms": ms }))
        }
        _ => Err("unsupported command"),
    }
}

pub async fn send_command(
    user: AuthUser,
    State(state): State<AppState>,
    Path(device_id): Path<String>,
    Json(body): Json<DeviceCommandRequest>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    if !is_valid_device_id(&device_id) {
        return Err(auth_error(StatusCode::BAD_REQUEST, "invalid device_id"));
    }
    let owns = repository::user_owns_device(&state.db, user.user_id, &device_id)
        .await
        .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    if !owns {
        return Err(auth_error(StatusCode::FORBIDDEN, "device access denied"));
    }

    let payload = validate_command(&body).map_err(|m| auth_error(StatusCode::BAD_REQUEST, m))?;
    let payload_str = payload.to_string();

    let status = match state.mqtt.publish_command(&device_id, &payload_str).await {
        Ok(()) => "published",
        Err(_) => "failed",
    };

    let _ = repository::record_command(
        &state.db,
        &device_id,
        user.user_id,
        &body.command,
        &payload,
        status,
    )
    .await;

    if status == "failed" {
        return Err(auth_error(
            StatusCode::BAD_GATEWAY,
            "failed to publish command to mqtt broker",
        ));
    }

    Ok((
        StatusCode::ACCEPTED,
        Json(json!({ "device_id": device_id, "status": status, "payload": payload })),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_allow_listed_commands() {
        assert!(validate_command(&DeviceCommandRequest {
            command: "request_reading".to_string(),
            interval_ms: None,
        })
        .is_ok());
        assert!(validate_command(&DeviceCommandRequest {
            command: "set_interval".to_string(),
            interval_ms: Some(2000),
        })
        .is_ok());
        assert!(validate_command(&DeviceCommandRequest {
            command: "set_interval".to_string(),
            interval_ms: Some(50),
        })
        .is_err());
        assert!(validate_command(&DeviceCommandRequest {
            command: "shell".to_string(),
            interval_ms: None,
        })
        .is_err());
    }
}
