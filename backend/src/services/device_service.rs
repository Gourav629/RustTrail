use crate::database::models::{IncomingAlert, IncomingStatus};
use crate::database::repository;
use crate::websocket::manager::WsManager;
use anyhow::Result;
use serde_json::json;
use sqlx::PgPool;
use tracing::warn;

pub async fn handle_status(pool: &PgPool, ws: &WsManager, status: IncomingStatus) -> Result<()> {
    if status.schema_version != 1 {
        warn!("Rejecting status with unsupported schema_version={}", status.schema_version);
        return Ok(());
    }
    if !repository::device_exists(pool, &status.device_id).await? {
        warn!("Ignoring status for unregistered device {}", status.device_id);
        return Ok(());
    }

    repository::upsert_device_status(pool, &status).await?;

    let event = json!({
        "type": "status",
        "device_id": status.device_id,
        "data": status,
    });
    ws.broadcast(&status.device_id, event.to_string());

    if status.state == "offline" {
        let offline_alert = IncomingAlert {
            schema_version: 1,
            device_id: status.device_id.clone(),
            boot_id: status.boot_id.clone(),
            alert_type: "device_offline".to_string(),
            detail: "Device went offline (LWT received)".to_string(),
            timestamp: status.timestamp,
        };
        let row = repository::insert_alert(pool, &offline_alert, "warning").await?;
        let alert_event = json!({
            "type": "alert",
            "device_id": offline_alert.device_id,
            "data": row,
        });
        ws.broadcast(&offline_alert.device_id, alert_event.to_string());
    }

    Ok(())
}

pub async fn handle_alert(pool: &PgPool, ws: &WsManager, alert: IncomingAlert) -> Result<()> {
    if alert.schema_version != 1 {
        warn!("Rejecting alert with unsupported schema_version={}", alert.schema_version);
        return Ok(());
    }
    if !repository::device_exists(pool, &alert.device_id).await? {
        warn!("Ignoring alert for unregistered device {}", alert.device_id);
        return Ok(());
    }

    let severity = match alert.alert_type.as_str() {
        "fault_rail_low" | "fault_rail_high" | "fault_out_of_range" => "critical",
        _ => "warning",
    };
    let row = repository::insert_alert(pool, &alert, severity).await?;
    let event = json!({
        "type": "alert",
        "device_id": alert.device_id,
        "data": row,
    });
    ws.broadcast(&alert.device_id, event.to_string());
    Ok(())
}
