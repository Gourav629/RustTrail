use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, FromRow)]
pub struct UserRow {
    pub id: Uuid,
    pub email: String,
    pub password_hash: String,
    pub role: String,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct DeviceSummary {
    pub device_id: String,
    pub name: String,
    pub sensor_id: String,
    pub firmware_version: Option<String>,
    pub online: Option<bool>,
    pub state: Option<String>,
    pub sensor_status: Option<String>,
    pub rssi_dbm: Option<i16>,
    pub last_seen_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct DeviceStatusRow {
    pub device_id: String,
    pub online: bool,
    pub state: String,
    pub sensor_status: String,
    pub boot_id: Option<String>,
    pub rssi_dbm: Option<i16>,
    pub free_heap_bytes: Option<i64>,
    pub last_sequence: Option<i64>,
    pub last_seen_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct SensorReadingRow {
    pub reading_id: Uuid,
    pub device_id: String,
    pub sensor_id: String,
    pub boot_id: String,
    pub sequence: i64,
    pub recorded_at: DateTime<Utc>,
    pub raw_value: i32,
    pub processed_value: Option<f64>,
    pub unit: String,
    pub sensor_status: String,
    pub firmware_version: String,
    pub is_valid: bool,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct AggregatedReadingRow {
    pub bucket: DateTime<Utc>,
    pub min_value: Option<f64>,
    pub max_value: Option<f64>,
    pub avg_value: Option<f64>,
    pub sample_count: i64,
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct DeviceAlertRow {
    pub id: Uuid,
    pub device_id: String,
    pub boot_id: Option<String>,
    pub alert_type: String,
    pub detail: String,
    pub severity: String,
    pub created_at: DateTime<Utc>,
}

/// Shared MQTT telemetry JSON payload matching ESP32 firmware `TelemetryPacket`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncomingTelemetry {
    pub schema_version: u8,
    pub device_id: String,
    pub sensor_id: String,
    pub boot_id: String,
    pub sequence: u64,
    pub timestamp: Option<DateTime<Utc>>,
    pub raw_value: i32,
    pub processed_value: Option<f64>,
    pub unit: String,
    pub sensor_status: String,
    pub firmware_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncomingStatus {
    pub schema_version: u8,
    pub device_id: String,
    pub boot_id: Option<String>,
    pub state: String,
    pub rssi_dbm: Option<i16>,
    pub free_heap_bytes: Option<i64>,
    pub timestamp: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncomingAlert {
    pub schema_version: u8,
    pub device_id: String,
    pub boot_id: Option<String>,
    pub alert_type: String,
    pub detail: String,
    pub timestamp: Option<DateTime<Utc>>,
}
