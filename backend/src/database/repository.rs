use crate::database::models::{
    AggregatedReadingRow, DeviceAlertRow, DeviceStatusRow, DeviceSummary, IncomingAlert,
    IncomingStatus, IncomingTelemetry, SensorReadingRow, UserRow,
};
use anyhow::Result;
use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

pub async fn create_user(pool: &PgPool, email: &str, password_hash: &str) -> Result<UserRow> {
    let row = sqlx::query_as::<_, UserRow>(
        r#"INSERT INTO users (email, password_hash)
           VALUES ($1, $2)
           RETURNING id, email, password_hash, role"#,
    )
    .bind(email)
    .bind(password_hash)
    .fetch_one(pool)
    .await?;
    Ok(row)
}

pub async fn find_user_by_email(pool: &PgPool, email: &str) -> Result<Option<UserRow>> {
    let row = sqlx::query_as::<_, UserRow>(
        "SELECT id, email, password_hash, role FROM users WHERE email = $1",
    )
    .bind(email)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn store_refresh_token(
    pool: &PgPool,
    user_id: Uuid,
    token_hash: &str,
    expires_at: DateTime<Utc>,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO refresh_tokens (user_id, token_hash, expires_at) VALUES ($1, $2, $3)",
    )
    .bind(user_id)
    .bind(token_hash)
    .bind(expires_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn consume_refresh_token(pool: &PgPool, token_hash: &str) -> Result<Option<UserRow>> {
    let row = sqlx::query_as::<_, UserRow>(
        r#"UPDATE refresh_tokens rt
           SET revoked_at = NOW()
           FROM users u
           WHERE rt.token_hash = $1
             AND rt.revoked_at IS NULL
             AND rt.expires_at > NOW()
             AND rt.user_id = u.id
           RETURNING u.id, u.email, u.password_hash, u.role"#,
    )
    .bind(token_hash)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn revoke_refresh_token(pool: &PgPool, token_hash: &str) -> Result<()> {
    sqlx::query("UPDATE refresh_tokens SET revoked_at = NOW() WHERE token_hash = $1 AND revoked_at IS NULL")
        .bind(token_hash)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn register_device(
    pool: &PgPool,
    owner_user_id: Uuid,
    device_id: &str,
    name: &str,
    sensor_id: &str,
) -> Result<()> {
    let mut tx = pool.begin().await?;
    sqlx::query(
        r#"INSERT INTO devices (device_id, owner_user_id, name, sensor_id)
           VALUES ($1, $2, $3, $4)"#,
    )
    .bind(device_id)
    .bind(owner_user_id)
    .bind(name)
    .bind(sensor_id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("INSERT INTO device_status (device_id) VALUES ($1) ON CONFLICT DO NOTHING")
        .bind(device_id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(())
}

pub async fn list_devices_for_user(pool: &PgPool, user_id: Uuid) -> Result<Vec<DeviceSummary>> {
    let rows = sqlx::query_as::<_, DeviceSummary>(
        r#"SELECT d.device_id, d.name, d.sensor_id, d.firmware_version,
                  s.online, s.state, s.sensor_status, s.rssi_dbm, s.last_seen_at, d.created_at
           FROM devices d
           LEFT JOIN device_status s ON s.device_id = d.device_id
           WHERE d.owner_user_id = $1
           ORDER BY d.created_at ASC"#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn get_device_for_user(
    pool: &PgPool,
    user_id: Uuid,
    device_id: &str,
) -> Result<Option<DeviceSummary>> {
    let row = sqlx::query_as::<_, DeviceSummary>(
        r#"SELECT d.device_id, d.name, d.sensor_id, d.firmware_version,
                  s.online, s.state, s.sensor_status, s.rssi_dbm, s.last_seen_at, d.created_at
           FROM devices d
           LEFT JOIN device_status s ON s.device_id = d.device_id
           WHERE d.owner_user_id = $1 AND d.device_id = $2"#,
    )
    .bind(user_id)
    .bind(device_id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn user_owns_device(pool: &PgPool, user_id: Uuid, device_id: &str) -> Result<bool> {
    let exists: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM devices WHERE owner_user_id = $1 AND device_id = $2")
            .bind(user_id)
            .bind(device_id)
            .fetch_optional(pool)
            .await?;
    Ok(exists.is_some())
}

pub async fn device_exists(pool: &PgPool, device_id: &str) -> Result<bool> {
    let exists: Option<i32> =
        sqlx::query_scalar("SELECT 1 FROM devices WHERE device_id = $1")
            .bind(device_id)
            .fetch_optional(pool)
            .await?;
    Ok(exists.is_some())
}

pub async fn get_device_status(pool: &PgPool, device_id: &str) -> Result<Option<DeviceStatusRow>> {
    let row = sqlx::query_as::<_, DeviceStatusRow>(
        r#"SELECT device_id, online, state, sensor_status, boot_id, rssi_dbm,
                  free_heap_bytes, last_sequence, last_seen_at, updated_at
           FROM device_status WHERE device_id = $1"#,
    )
    .bind(device_id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

/// Inserts telemetry idempotently (duplicates from QoS 1 return `Ok(false)`).
pub async fn insert_telemetry_idempotent(
    pool: &PgPool,
    msg: &IncomingTelemetry,
    recorded_at: DateTime<Utc>,
    is_valid: bool,
) -> Result<bool> {
    let res = sqlx::query(
        r#"INSERT INTO sensor_readings (
               device_id, sensor_id, boot_id, sequence, recorded_at,
               raw_value, processed_value, unit, sensor_status, firmware_version, is_valid
           )
           VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)
           ON CONFLICT (device_id, boot_id, sequence, recorded_at) DO NOTHING"#,
    )
    .bind(&msg.device_id)
    .bind(&msg.sensor_id)
    .bind(&msg.boot_id)
    .bind(msg.sequence as i64)
    .bind(recorded_at)
    .bind(msg.raw_value)
    .bind(msg.processed_value)
    .bind(&msg.unit)
    .bind(&msg.sensor_status)
    .bind(&msg.firmware_version)
    .bind(is_valid)
    .execute(pool)
    .await?;

    if res.rows_affected() > 0 {
        sqlx::query(
            r#"UPDATE devices SET firmware_version = $2 WHERE device_id = $1"#,
        )
        .bind(&msg.device_id)
        .bind(&msg.firmware_version)
        .execute(pool)
        .await?;

        sqlx::query(
            r#"INSERT INTO device_status (device_id, online, state, sensor_status, boot_id, last_sequence, last_seen_at, updated_at)
               VALUES ($1, TRUE, 'online', $2, $3, $4, NOW(), NOW())
               ON CONFLICT (device_id) DO UPDATE SET
                   online = TRUE,
                   state = 'online',
                   sensor_status = EXCLUDED.sensor_status,
                   boot_id = EXCLUDED.boot_id,
                   last_sequence = EXCLUDED.last_sequence,
                   last_seen_at = NOW(),
                   updated_at = NOW()"#,
        )
        .bind(&msg.device_id)
        .bind(&msg.sensor_status)
        .bind(&msg.boot_id)
        .bind(msg.sequence as i64)
        .execute(pool)
        .await?;
    }

    Ok(res.rows_affected() > 0)
}

pub async fn upsert_device_status(pool: &PgPool, status: &IncomingStatus) -> Result<()> {
    let online = status.state == "online";
    sqlx::query(
        r#"INSERT INTO device_status (device_id, online, state, boot_id, rssi_dbm, free_heap_bytes, last_seen_at, updated_at)
           VALUES ($1, $2, $3, $4, $5, $6, NOW(), NOW())
           ON CONFLICT (device_id) DO UPDATE SET
               online = EXCLUDED.online,
               state = EXCLUDED.state,
               boot_id = COALESCE(EXCLUDED.boot_id, device_status.boot_id),
               rssi_dbm = COALESCE(EXCLUDED.rssi_dbm, device_status.rssi_dbm),
               free_heap_bytes = COALESCE(EXCLUDED.free_heap_bytes, device_status.free_heap_bytes),
               last_seen_at = CASE WHEN EXCLUDED.online THEN NOW() ELSE device_status.last_seen_at END,
               updated_at = NOW()"#,
    )
    .bind(&status.device_id)
    .bind(online)
    .bind(&status.state)
    .bind(&status.boot_id)
    .bind(status.rssi_dbm)
    .bind(status.free_heap_bytes)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn insert_alert(pool: &PgPool, alert: &IncomingAlert, severity: &str) -> Result<DeviceAlertRow> {
    let row = sqlx::query_as::<_, DeviceAlertRow>(
        r#"INSERT INTO device_alerts (device_id, boot_id, alert_type, detail, severity)
           VALUES ($1, $2, $3, $4, $5)
           RETURNING id, device_id, boot_id, alert_type, detail, severity, created_at"#,
    )
    .bind(&alert.device_id)
    .bind(&alert.boot_id)
    .bind(&alert.alert_type)
    .bind(&alert.detail)
    .bind(severity)
    .fetch_one(pool)
    .await?;
    Ok(row)
}

pub async fn list_alerts(pool: &PgPool, device_id: &str, limit: i64) -> Result<Vec<DeviceAlertRow>> {
    let rows = sqlx::query_as::<_, DeviceAlertRow>(
        r#"SELECT id, device_id, boot_id, alert_type, detail, severity, created_at
           FROM device_alerts
           WHERE device_id = $1
           ORDER BY created_at DESC
           LIMIT $2"#,
    )
    .bind(device_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn list_telemetry(
    pool: &PgPool,
    device_id: &str,
    start: Option<DateTime<Utc>>,
    end: Option<DateTime<Utc>>,
    limit: i64,
    offset: i64,
) -> Result<Vec<SensorReadingRow>> {
    let rows = sqlx::query_as::<_, SensorReadingRow>(
        r#"SELECT reading_id, device_id, sensor_id, boot_id, sequence, recorded_at,
                  raw_value, processed_value, unit, sensor_status, firmware_version, is_valid
           FROM sensor_readings
           WHERE device_id = $1
             AND ($2::timestamptz IS NULL OR recorded_at >= $2)
             AND ($3::timestamptz IS NULL OR recorded_at <= $3)
           ORDER BY recorded_at DESC
           LIMIT $4 OFFSET $5"#,
    )
    .bind(device_id)
    .bind(start)
    .bind(end)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn latest_telemetry(
    pool: &PgPool,
    device_id: &str,
) -> Result<Option<SensorReadingRow>> {
    let row = sqlx::query_as::<_, SensorReadingRow>(
        r#"SELECT reading_id, device_id, sensor_id, boot_id, sequence, recorded_at,
                  raw_value, processed_value, unit, sensor_status, firmware_version, is_valid
           FROM sensor_readings
           WHERE device_id = $1
           ORDER BY recorded_at DESC
           LIMIT 1"#,
    )
    .bind(device_id)
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

pub async fn aggregated_telemetry(
    pool: &PgPool,
    device_id: &str,
    unit: &str, // "hour" or "day" — works on both TimescaleDB and standard PostgreSQL (e.g. Neon).
    start: Option<DateTime<Utc>>,
    end: Option<DateTime<Utc>>,
    limit: i64,
) -> Result<Vec<AggregatedReadingRow>> {
    let rows = sqlx::query_as::<_, AggregatedReadingRow>(
        r#"SELECT date_trunc($1, recorded_at) AS bucket,
                  MIN(processed_value) AS min_value,
                  MAX(processed_value) AS max_value,
                  AVG(processed_value) AS avg_value,
                  COUNT(*) AS sample_count
           FROM sensor_readings
           WHERE device_id = $2
             AND is_valid = TRUE
             AND ($3::timestamptz IS NULL OR recorded_at >= $3)
             AND ($4::timestamptz IS NULL OR recorded_at <= $4)
           GROUP BY bucket
           ORDER BY bucket DESC
           LIMIT $5"#,
    )
    .bind(unit)
    .bind(device_id)
    .bind(start)
    .bind(end)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn record_command(
    pool: &PgPool,
    device_id: &str,
    issued_by: Uuid,
    command_type: &str,
    payload: &serde_json::Value,
    status: &str,
) -> Result<()> {
    sqlx::query(
        r#"INSERT INTO device_commands (device_id, issued_by, command_type, payload, status)
           VALUES ($1, $2, $3, $4, $5)"#,
    )
    .bind(device_id)
    .bind(issued_by)
    .bind(command_type)
    .bind(payload)
    .bind(status)
    .execute(pool)
    .await?;
    Ok(())
}
