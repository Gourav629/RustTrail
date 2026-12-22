use crate::database::models::{DeviceAlertRow, SensorReadingRow};
use crate::database::repository;
use crate::security::permissions::{auth_error, is_valid_device_id, AuthUser};
use crate::state::AppState;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Debug, Deserialize)]
pub struct TelemetryQuery {
    pub start: Option<DateTime<Utc>>,
    pub end: Option<DateTime<Utc>>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    /// `raw` (default), `hour`, or `day` (TimescaleDB `time_bucket`).
    pub bucket: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct AlertsQuery {
    pub limit: Option<i64>,
}

async fn ensure_owner(
    state: &AppState,
    user: &AuthUser,
    device_id: &str,
) -> Result<(), (StatusCode, Json<Value>)> {
    if !is_valid_device_id(device_id) {
        return Err(auth_error(StatusCode::BAD_REQUEST, "invalid device_id"));
    }
    let owns = repository::user_owns_device(&state.db, user.user_id, device_id)
        .await
        .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    if !owns {
        return Err(auth_error(StatusCode::FORBIDDEN, "device access denied"));
    }
    Ok(())
}

pub async fn get_telemetry(
    user: AuthUser,
    State(state): State<AppState>,
    Path(device_id): Path<String>,
    Query(q): Query<TelemetryQuery>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    ensure_owner(&state, &user, &device_id).await?;

    let limit = q.limit.unwrap_or(100).clamp(1, 1000);
    let offset = q.offset.unwrap_or(0).max(0);
    let bucket = q.bucket.as_deref().unwrap_or("raw");

    match bucket {
        "raw" => {
            let rows = repository::list_telemetry(
                &state.db, &device_id, q.start, q.end, limit, offset,
            )
            .await
            .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
            Ok(Json(json!({ "bucket": "raw", "items": rows })))
        }
        "hour" | "day" => {
            let rows = repository::aggregated_telemetry(
                &state.db, &device_id, bucket, q.start, q.end, limit,
            )
            .await
            .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
            Ok(Json(json!({ "bucket": bucket, "items": rows })))
        }
        _ => Err(auth_error(
            StatusCode::BAD_REQUEST,
            "bucket must be raw, hour, or day",
        )),
    }
}

pub async fn get_latest_telemetry(
    user: AuthUser,
    State(state): State<AppState>,
    Path(device_id): Path<String>,
) -> Result<Json<Option<SensorReadingRow>>, (StatusCode, Json<Value>)> {
    ensure_owner(&state, &user, &device_id).await?;
    let row = repository::latest_telemetry(&state.db, &device_id)
        .await
        .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    Ok(Json(row))
}

pub async fn get_alerts(
    user: AuthUser,
    State(state): State<AppState>,
    Path(device_id): Path<String>,
    Query(q): Query<AlertsQuery>,
) -> Result<Json<Vec<DeviceAlertRow>>, (StatusCode, Json<Value>)> {
    ensure_owner(&state, &user, &device_id).await?;
    let limit = q.limit.unwrap_or(50).clamp(1, 500);
    let rows = repository::list_alerts(&state.db, &device_id, limit)
        .await
        .map_err(|_| auth_error(StatusCode::INTERNAL_SERVER_ERROR, "database error"))?;
    Ok(Json(rows))
}
