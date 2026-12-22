//! Firmware configuration constants. Never put real credentials here.

pub const SCHEMA_VERSION: u8 = 1;
pub const DEVICE_ID: &str = match option_env!("DEVICE_ID") {
    Some(v) => v,
    None => "esp32_001",
};
pub const SENSOR_ID: &str = match option_env!("SENSOR_ID") {
    Some(v) => v,
    None => "hw827_001",
};
pub const FIRMWARE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// 100 Hz PPG acquisition (10 ms period).
pub const SAMPLE_PERIOD_MS: u32 = 10;
/// Telemetry packet emission interval (1 Hz default; remotely tunable within bounds).
pub const TELEMETRY_INTERVAL_MS: u64 = 1_000;
pub const MIN_TELEMETRY_INTERVAL_MS: u64 = 500;
pub const MAX_TELEMETRY_INTERVAL_MS: u64 = 60_000;
/// Periodic MQTT heartbeat interval (30 s).
pub const HEARTBEAT_INTERVAL_MS: u64 = 30_000;
/// Diagnostic health log interval (10 s).
pub const HEALTH_INTERVAL_MS: u64 = 10_000;
/// Wi-Fi / MQTT reconnect backoff bounds.
pub const WIFI_RETRY_MIN_MS: u64 = 5_000;
pub const WIFI_RETRY_MAX_MS: u64 = 60_000;

/// Bounded offline ring buffer capacity (~2 minutes at 1 Hz).
pub const OFFLINE_BUFFER_CAPACITY: usize = 120;

/// Standard JSON telemetry packet matching Section 5 of the system spec.
#[derive(Debug, Clone, serde::Serialize)]
pub struct TelemetryPacket {
    pub schema_version: u8,
    pub device_id: String,
    pub sensor_id: String,
    pub boot_id: String,
    pub sequence: u64,
    pub timestamp: Option<String>,
    pub raw_value: u16,
    pub processed_value: Option<f32>,
    pub unit: &'static str,
    pub sensor_status: &'static str,
    pub firmware_version: &'static str,
}
