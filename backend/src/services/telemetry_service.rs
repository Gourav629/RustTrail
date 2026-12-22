use crate::database::models::IncomingTelemetry;
use crate::database::repository;
use crate::websocket::manager::WsManager;
use anyhow::Result;
use chrono::{DateTime, Duration, Utc};
use serde_json::json;
use sqlx::PgPool;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{debug, warn};

/// Tracks last seen `(boot_id, sequence)` per device for missing-packet warnings.
#[derive(Default, Clone)]
pub struct SequenceTracker {
    inner: Arc<Mutex<HashMap<String, (String, u64)>>>,
}

impl SequenceTracker {
    /// Returns number of skipped sequence numbers if a gap occurred in the same boot session.
    pub async fn check(&self, device_id: &str, boot_id: &str, seq: u64) -> u64 {
        let mut map = self.inner.lock().await;
        let gap = match map.get(device_id) {
            Some((prev_boot, prev_seq)) if prev_boot == boot_id && seq > prev_seq + 1 => {
                seq - prev_seq - 1
            }
            _ => 0,
        };
        if match map.get(device_id) {
            Some((prev_boot, prev_seq)) => prev_boot != boot_id || seq > *prev_seq,
            None => true,
        } {
            map.insert(device_id.to_string(), (boot_id.to_string(), seq));
        }
        gap
    }
}

/// Validates hardware bounds and timestamp plausibility.
pub fn validate_telemetry(msg: &IncomingTelemetry, now: DateTime<Utc>) -> Result<(DateTime<Utc>, bool), &'static str> {
    if msg.schema_version != 1 {
        return Err("unsupported schema_version");
    }
    if msg.boot_id.is_empty() || msg.sensor_id.is_empty() {
        return Err("missing boot_id or sensor_id");
    }
    if !(0..=4095).contains(&msg.raw_value) {
        return Err("raw_value out of 12-bit ADC range");
    }
    if let Some(bpm) = msg.processed_value {
        if !bpm.is_finite() || !(20.0..=260.0).contains(&bpm) {
            return Err("processed_value out of plausible range");
        }
    }

    let recorded_at = match msg.timestamp {
        // Reject wildly skewed clocks (>24 h in future or before 2025-01-01) by falling back to server UTC.
        Some(ts)
            if ts <= now + Duration::hours(24)
                && ts >= DateTime::from_timestamp(1_735_689_600, 0).unwrap() =>
        {
            ts
        }
        _ => now,
    };

    let is_valid = !msg.sensor_status.starts_with("fault_");
    Ok((recorded_at, is_valid))
}

pub async fn handle_telemetry(
    pool: &PgPool,
    ws: &WsManager,
    tracker: &SequenceTracker,
    msg: IncomingTelemetry,
) -> Result<()> {
    let (recorded_at, is_valid) = match validate_telemetry(&msg, Utc::now()) {
        Ok(v) => v,
        Err(reason) => {
            warn!("Rejected telemetry for {}: {reason}", msg.device_id);
            return Ok(());
        }
    };

    if !repository::device_exists(pool, &msg.device_id).await? {
        warn!("Ignoring telemetry for unregistered device {}", msg.device_id);
        return Ok(());
    }

    let gap = tracker.check(&msg.device_id, &msg.boot_id, msg.sequence).await;
    if gap > 0 {
        warn!(
            "Detected {gap} missing packet(s) for device={} boot_id={} seq={}",
            msg.device_id, msg.boot_id, msg.sequence
        );
    }

    let inserted = repository::insert_telemetry_idempotent(pool, &msg, recorded_at, is_valid).await?;
    if !inserted {
        debug!("Duplicate QoS 1 telemetry ignored: device={} seq={}", msg.device_id, msg.sequence);
        return Ok(());
    }

    let event = json!({
        "type": "telemetry",
        "device_id": msg.device_id,
        "data": {
            "schema_version": msg.schema_version,
            "device_id": msg.device_id,
            "sensor_id": msg.sensor_id,
            "boot_id": msg.boot_id,
            "sequence": msg.sequence,
            "recorded_at": recorded_at,
            "raw_value": msg.raw_value,
            "processed_value": msg.processed_value,
            "unit": msg.unit,
            "sensor_status": msg.sensor_status,
            "firmware_version": msg.firmware_version,
            "is_valid": is_valid,
        }
    });
    ws.broadcast(&msg.device_id, event.to_string());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> IncomingTelemetry {
        IncomingTelemetry {
            schema_version: 1,
            device_id: "esp32_001".to_string(),
            sensor_id: "hw827_001".to_string(),
            boot_id: "boot-1".to_string(),
            sequence: 10,
            timestamp: Some(Utc::now()),
            raw_value: 1800,
            processed_value: Some(74.5),
            unit: "bpm".to_string(),
            sensor_status: "active".to_string(),
            firmware_version: "0.3.0".to_string(),
        }
    }

    #[test]
    fn validates_and_rejects_bad_telemetry() {
        let now = Utc::now();
        assert!(validate_telemetry(&sample(), now).is_ok());

        let mut bad = sample();
        bad.raw_value = 5000;
        assert!(validate_telemetry(&bad, now).is_err());

        let mut fault = sample();
        fault.sensor_status = "fault_flatline".to_string();
        assert_eq!(validate_telemetry(&fault, now).unwrap().1, false);
    }

    #[tokio::test]
    async fn detects_sequence_gaps_within_same_boot() {
        let t = SequenceTracker::default();
        assert_eq!(t.check("esp32_001", "b1", 1).await, 0);
        assert_eq!(t.check("esp32_001", "b1", 2).await, 0);
        assert_eq!(t.check("esp32_001", "b1", 5).await, 2);
        // New boot resets tracking without false gap.
        assert_eq!(t.check("esp32_001", "b2", 1).await, 0);
    }
}
