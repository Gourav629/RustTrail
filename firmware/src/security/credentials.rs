//! Credential loading from NVS first, falling back to build-time env vars.
//! Never hardcode production credentials in source control or log secret values.

#[cfg(target_os = "espidf")]
use esp_idf_svc::nvs::{EspDefaultNvsPartition, EspNvs};

pub struct WifiCredentials {
    pub ssid: String,
    pub password: String,
}

pub struct MqttCredentials {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
}

#[cfg(target_os = "espidf")]
const NVS_NAMESPACE: &str = "hw827_cfg";

/// Attempts to load Wi-Fi credentials from NVS (`hw827_cfg`), else `WIFI_SSID` / `WIFI_PASSWORD` env vars.
#[cfg(target_os = "espidf")]
pub fn load_wifi_credentials(nvs_partition: &EspDefaultNvsPartition) -> Option<WifiCredentials> {
    if let Ok(nvs) = EspNvs::new(nvs_partition.clone(), NVS_NAMESPACE, false) {
        let mut ssid_buf = [0u8; 64];
        let mut pass_buf = [0u8; 96];
        if let (Ok(Some(ssid)), Ok(Some(pass))) = (
            nvs.get_str("wifi_ssid", &mut ssid_buf),
            nvs.get_str("wifi_pass", &mut pass_buf),
        ) {
            if !ssid.is_empty() {
                return Some(WifiCredentials {
                    ssid: ssid.to_string(),
                    password: pass.to_string(),
                });
            }
        }
    }

    let ssid = option_env!("WIFI_SSID")?;
    let password = option_env!("WIFI_PASSWORD").unwrap_or("");
    if ssid.is_empty() {
        return None;
    }
    Some(WifiCredentials {
        ssid: ssid.to_string(),
        password: password.to_string(),
    })
}

/// Attempts to load MQTT credentials from NVS (`hw827_cfg`), else `MQTT_*` build-time env vars.
#[cfg(target_os = "espidf")]
pub fn load_mqtt_credentials(nvs_partition: &EspDefaultNvsPartition) -> Option<MqttCredentials> {
    if let Ok(nvs) = EspNvs::new(nvs_partition.clone(), NVS_NAMESPACE, false) {
        let mut host_buf = [0u8; 128];
        let mut user_buf = [0u8; 64];
        let mut pass_buf = [0u8; 128];
        if let (Ok(Some(host)), Ok(Some(user)), Ok(Some(pass))) = (
            nvs.get_str("mqtt_host", &mut host_buf),
            nvs.get_str("mqtt_user", &mut user_buf),
            nvs.get_str("mqtt_pass", &mut pass_buf),
        ) {
            if !host.is_empty() && !user.is_empty() {
                let port = nvs.get_u16("mqtt_port").ok().flatten().unwrap_or(8883);
                return Some(MqttCredentials {
                    host: host.to_string(),
                    port,
                    username: user.to_string(),
                    password: pass.to_string(),
                });
            }
        }
    }

    let host = option_env!("MQTT_HOST")?;
    let username = option_env!("MQTT_USERNAME")?;
    // Empty allowed for token-as-username brokers (e.g. flespi).
    let password = option_env!("MQTT_PASSWORD").unwrap_or("");
    let port = option_env!("MQTT_PORT")
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(8883);
    if host.is_empty() || username.is_empty() {
        return None;
    }
    Some(MqttCredentials {
        host: host.to_string(),
        port,
        username: username.to_string(),
        password: password.to_string(),
    })
}
