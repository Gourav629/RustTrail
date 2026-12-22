use crate::database::models::{DeviceStatusRow, DeviceSummary};
use crate::database::repository;
use crate::security::permissions::{auth_error, is_valid_device_id, AuthUser};
use crate::state::AppState;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde::Deserialize;
use serde_json::json;

#[derive(Debug, Deserialize)]
pub struct RegisterDeviceRequest {
    pub device_id: String,
    pub name: String,
    pub sensor_id: Option<String>,
}

pub async fn list_devices(
    user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<DeviceSummary>>, (StatusCode, Json<serde_json::Value>)> {
    let devices = repository::list_devices_for_user(&state.db, user.user_id)
        .await
        .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    Ok(Json(devices))
}

pub async fn register_device(
    user: AuthUser,
    State(state): State<AppState>,
    Json(body): Json<RegisterDeviceRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    if !is_valid_device_id(&body.device_id) {
        return Err(auth_error(StatusCode::BAD_REQUEST, "invalid device_id"));
    }
    let name = body.name.trim();
    if name.is_empty() || name.len() > 80 {
        return Err(auth_error(StatusCode::BAD_REQUEST, "invalid device name"));
    }
    let sensor_id = body.sensor_id.as_deref().unwrap_or("hw827_001").trim();
    if !is_valid_device_id(sensor_id) {
        return Err(auth_error(StatusCode::BAD_REQUEST, "invalid sensor_id"));
    }

    repository::register_device(&state.db, user.user_id, &body.device_id, name, sensor_id)
        .await
        .map_err(|_| auth_error(StatusCode::CONFLICT, "device_id already registered"))?;

    Ok((
        StatusCode::CREATED,
        Json(json!({ "device_id": body.device_id, "name": name, "sensor_id": sensor_id })),
    ))
}

pub async fn get_device(
    user: AuthUser,
    State(state): State<AppState>,
    Path(device_id): Path<String>,
) -> Result<Json<DeviceSummary>, (StatusCode, Json<serde_json::Value>)> {
    if !is_valid_device_id(&device_id) {
        return Err(auth_error(StatusCode::BAD_REQUEST, "invalid device_id"));
    }
    let device = repository::get_device_for_user(&state.db, user.user_id, &device_id)
        .await
        .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?
        .ok_or_else(|| auth_error(StatusCode::NOT_FOUND, "device not found"))?;
    Ok(Json(device))
}

pub async fn get_device_status(
    user: AuthUser,
    State(state): State<AppState>,
    Path(device_id): Path<String>,
) -> Result<Json<DeviceStatusRow>, (StatusCode, Json<serde_json::Value>)> {
    if !is_valid_device_id(&device_id) {
        return Err(auth_error(StatusCode::BAD_REQUEST, "invalid device_id"));
    }
    let owns = repository::user_owns_device(&state.db, user.user_id, &device_id)
        .await
        .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    if !owns {
        return Err(auth_error(StatusCode::FORBIDDEN, "device access denied"));
    }
    let status = repository::get_device_status(&state.db, &device_id)
        .await
        .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?
        .ok_or_else(|| auth_error(StatusCode::NOT_FOUND, "status not available"))?;
    Ok(Json(status))
}
