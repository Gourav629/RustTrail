//! Versioned MQTT topic helpers, payloads, and strict remote command validation (host-testable).

pub const MIN_CMD_INTERVAL_MS: u64 = 500;
pub const MAX_CMD_INTERVAL_MS: u64 = 60_000;

pub struct DeviceTopics {
    pub telemetry: String,
    pub status: String,
    pub alerts: String,
    pub commands: String,
}

impl DeviceTopics {
    pub fn for_device(device_id: &str) -> Self {
        let base = format!("hw827/v1/devices/{device_id}");
        Self {
            telemetry: format!("{base}/telemetry"),
            status: format!("{base}/status"),
            alerts: format!("{base}/alerts"),
            commands: format!("{base}/commands"),
        }
    }
}

/// Strictly allow-listed remote commands — no arbitrary execution allowed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeviceCommand {
    RequestReading,
    RequestDiagnostics,
    SetIntervalMs(u64),
    Restart,
}

/// Parses JSON command payloads without pulling extra deps into host unit tests.
/// Accepted shapes:
///   {"command":"request_reading"}
///   {"command":"request_diagnostics"}
///   {"command":"set_interval","interval_ms":2000}
///   {"command":"restart"}
pub fn parse_command_json(raw: &str) -> Option<DeviceCommand> {
    let trimmed = raw.trim();
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return None;
    }
    let cmd = extract_json_str(trimmed, "command")?;
    match cmd {
        "request_reading" => Some(DeviceCommand::RequestReading),
        "request_diagnostics" => Some(DeviceCommand::RequestDiagnostics),
        "restart" => Some(DeviceCommand::Restart),
        "set_interval" => {
            let ms = extract_json_u64(trimmed, "interval_ms")?;
            if (MIN_CMD_INTERVAL_MS..=MAX_CMD_INTERVAL_MS).contains(&ms) {
                Some(DeviceCommand::SetIntervalMs(ms))
            } else {
                None
            }
        }
        _ => None,
    }
}

fn extract_json_str<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let after_key = json.split_once(&needle)?.1.trim_start();
    let after_colon = after_key.strip_prefix(':')?.trim_start();
    let rest = after_colon.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn extract_json_u64(json: &str, key: &str) -> Option<u64> {
    let needle = format!("\"{key}\"");
    let after_key = json.split_once(&needle)?.1.trim_start();
    let after_colon = after_key.strip_prefix(':')?.trim_start();
    let digits_len = after_colon
        .bytes()
        .take_while(|b| b.is_ascii_digit())
        .count();
    if digits_len == 0 {
        return None;
    }
    after_colon[..digits_len].parse::<u64>().ok()
}

pub fn format_status_json(
    device_id: &str,
    boot_id: &str,
    state: &str,
    rssi_dbm: Option<i8>,
    free_heap_bytes: u32,
    timestamp: Option<&str>,
) -> String {
    let rssi = rssi_dbm
        .map(|v| v.to_string())
        .unwrap_or_else(|| "null".to_string());
    let ts = timestamp
        .map(|t| format!("\"{t}\""))
        .unwrap_or_else(|| "null".to_string());
    format!(
        r#"{{"schema_version":1,"device_id":"{device_id}","boot_id":"{boot_id}","state":"{state}","rssi_dbm":{rssi},"free_heap_bytes":{free_heap_bytes},"timestamp":{ts}}}"#
    )
}

pub fn format_alert_json(
    device_id: &str,
    boot_id: &str,
    alert_type: &str,
    detail: &str,
    timestamp: Option<&str>,
) -> String {
    let ts = timestamp
        .map(|t| format!("\"{t}\""))
        .unwrap_or_else(|| "null".to_string());
    format!(
        r#"{{"schema_version":1,"device_id":"{device_id}","boot_id":"{boot_id}","alert_type":"{alert_type}","detail":"{detail}","timestamp":{ts}}}"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_versioned_topics() {
        let t = DeviceTopics::for_device("esp32_001");
        assert_eq!(t.telemetry, "hw827/v1/devices/esp32_001/telemetry");
        assert_eq!(t.status, "hw827/v1/devices/esp32_001/status");
        assert_eq!(t.alerts, "hw827/v1/devices/esp32_001/alerts");
        assert_eq!(t.commands, "hw827/v1/devices/esp32_001/commands");
    }

    #[test]
    fn validates_allowed_and_rejects_bad_commands() {
        assert_eq!(
            parse_command_json(r#"{"command":"request_reading"}"#),
            Some(DeviceCommand::RequestReading)
        );
        assert_eq!(
            parse_command_json(r#"{"command":"set_interval","interval_ms":2000}"#),
            Some(DeviceCommand::SetIntervalMs(2000))
        );
        assert_eq!(
            parse_command_json(r#"{"command":"set_interval","interval_ms":10}"#),
            None
        );
        assert_eq!(
            parse_command_json(r#"{"command":"exec","cmd":"rm -rf /"}"#),
            None
        );
        assert_eq!(parse_command_json("not json"), None);
    }
}
