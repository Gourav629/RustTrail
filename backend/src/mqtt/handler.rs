use crate::database::models::{IncomingAlert, IncomingStatus, IncomingTelemetry};
use crate::services::device_service::{handle_alert, handle_status};
use crate::services::telemetry_service::{handle_telemetry, SequenceTracker};
use crate::websocket::manager::WsManager;
use sqlx::PgPool;
use tracing::warn;

#[derive(Debug, PartialEq, Eq)]
pub enum TopicKind<'a> {
    Telemetry(&'a str),
    Status(&'a str),
    Alerts(&'a str),
}

pub fn parse_topic(topic: &str) -> Option<TopicKind<'_>> {
    let mut parts = topic.split('/');
    if parts.next()? != "hw827"
        || parts.next()? != "v1"
        || parts.next()? != "devices"
    {
        return None;
    }
    let device_id = parts.next()?;
    let channel = parts.next()?;
    if parts.next().is_some() || device_id.is_empty() {
        return None;
    }
    match channel {
        "telemetry" => Some(TopicKind::Telemetry(device_id)),
        "status" => Some(TopicKind::Status(device_id)),
        "alerts" => Some(TopicKind::Alerts(device_id)),
        _ => None,
    }
}

pub async fn dispatch_message(
    pool: &PgPool,
    ws: &WsManager,
    tracker: &SequenceTracker,
    topic: &str,
    payload: &[u8],
) {
    let Some(kind) = parse_topic(topic) else {
        return;
    };

    match kind {
        TopicKind::Telemetry(topic_dev) => {
            let Ok(msg) = serde_json::from_slice::<IncomingTelemetry>(payload) else {
                warn!("Malformed telemetry JSON on {topic}");
                return;
            };
            if msg.device_id != topic_dev {
                warn!("Spoofed telemetry device_id {} on topic {topic}", msg.device_id);
                return;
            }
            if let Err(err) = handle_telemetry(pool, ws, tracker, msg).await {
                warn!("Failed to handle telemetry on {topic}: {err:?}");
            }
        }
        TopicKind::Status(topic_dev) => {
            let Ok(msg) = serde_json::from_slice::<IncomingStatus>(payload) else {
                warn!("Malformed status JSON on {topic}");
                return;
            };
            if msg.device_id != topic_dev {
                warn!("Spoofed status device_id {} on topic {topic}", msg.device_id);
                return;
            }
            if let Err(err) = handle_status(pool, ws, msg).await {
                warn!("Failed to handle status on {topic}: {err:?}");
            }
        }
        TopicKind::Alerts(topic_dev) => {
            let Ok(msg) = serde_json::from_slice::<IncomingAlert>(payload) else {
                warn!("Malformed alert JSON on {topic}");
                return;
            };
            if msg.device_id != topic_dev {
                warn!("Spoofed alert device_id {} on topic {topic}", msg.device_id);
                return;
            }
            if let Err(err) = handle_alert(pool, ws, msg).await {
                warn!("Failed to handle alert on {topic}: {err:?}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_versioned_topics() {
        assert_eq!(
            parse_topic("hw827/v1/devices/esp32_001/telemetry"),
            Some(TopicKind::Telemetry("esp32_001"))
        );
        assert_eq!(
            parse_topic("hw827/v1/devices/esp32_001/status"),
            Some(TopicKind::Status("esp32_001"))
        );
        assert_eq!(
            parse_topic("hw827/v1/devices/esp32_001/alerts"),
            Some(TopicKind::Alerts("esp32_001"))
        );
        assert_eq!(parse_topic("hw827/v1/devices/esp32_001/commands"), None);
        assert_eq!(parse_topic("other/topic"), None);
    }
}
