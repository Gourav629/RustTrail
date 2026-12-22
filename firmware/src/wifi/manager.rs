//! Non-blocking-friendly ESP32 Wi-Fi Station manager with reconnect backoff & RSSI.

use crate::config::{WIFI_RETRY_MAX_MS, WIFI_RETRY_MIN_MS};
use crate::security::credentials::WifiCredentials;
use anyhow::{anyhow, Result};
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::modem::Modem;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::wifi::{AuthMethod, BlockingWifi, ClientConfiguration, Configuration, EspWifi};
use log::{info, warn};

pub struct WifiManager<'d> {
    wifi: BlockingWifi<EspWifi<'d>>,
    connected: bool,
    retry_delay_ms: u64,
    next_retry_at_ms: u64,
}

impl<'d> WifiManager<'d> {
    pub fn new(
        modem: Modem,
        sys_loop: EspSystemEventLoop,
        nvs: EspDefaultNvsPartition,
        creds: &WifiCredentials,
    ) -> Result<Self> {
        let esp_wifi = EspWifi::new(modem, sys_loop.clone(), Some(nvs))?;
        let mut wifi = BlockingWifi::wrap(esp_wifi, sys_loop)?;

        let auth_method = if creds.password.is_empty() {
            AuthMethod::None
        } else {
            AuthMethod::WPA2Personal
        };
        let cfg = Configuration::Client(ClientConfiguration {
            ssid: creds
                .ssid
                .as_str()
                .try_into()
                .map_err(|_| anyhow!("WIFI_SSID exceeds 32 bytes"))?,
            password: creds
                .password
                .as_str()
                .try_into()
                .map_err(|_| anyhow!("WIFI_PASSWORD exceeds 64 bytes"))?,
            auth_method,
            ..Default::default()
        });

        wifi.set_configuration(&cfg)?;
        wifi.start()?;
        info!("Wi-Fi station initialized for SSID '{}'", creds.ssid);

        Ok(Self {
            wifi,
            connected: false,
            retry_delay_ms: WIFI_RETRY_MIN_MS,
            next_retry_at_ms: 0,
        })
    }

    /// Maintains connection with exponential backoff; returns true when newly connected.
    pub fn poll(&mut self, now_ms: u64) -> bool {
        let is_up = self.wifi.is_connected().unwrap_or(false)
            && self.wifi.is_up().unwrap_or(false);

        if is_up {
            if !self.connected {
                self.connected = true;
                self.retry_delay_ms = WIFI_RETRY_MIN_MS;
                let ip = self
                    .wifi
                    .wifi()
                    .sta_netif()
                    .get_ip_info()
                    .map(|i| i.ip.to_string())
                    .unwrap_or_else(|_| "unknown".to_string());
                info!("Wi-Fi connected, ip={ip}, rssi={:?} dBm", self.rssi_dbm());
                return true;
            }
            return false;
        }

        if self.connected {
            warn!("Wi-Fi disconnected; will retry with backoff");
            self.connected = false;
            self.next_retry_at_ms = now_ms + self.retry_delay_ms;
        }

        if now_ms < self.next_retry_at_ms {
            return false;
        }

        info!("Attempting Wi-Fi connect (backoff={} ms)", self.retry_delay_ms);
        if let Err(err) = self.wifi.connect() {
            warn!("Wi-Fi connect failed: {err:?}");
            self.next_retry_at_ms = now_ms + self.retry_delay_ms;
            self.retry_delay_ms = (self.retry_delay_ms * 2).min(WIFI_RETRY_MAX_MS);
            return false;
        }
        if let Err(err) = self.wifi.wait_netif_up() {
            warn!("Wi-Fi DHCP wait failed: {err:?}");
            self.next_retry_at_ms = now_ms + self.retry_delay_ms;
            self.retry_delay_ms = (self.retry_delay_ms * 2).min(WIFI_RETRY_MAX_MS);
            return false;
        }

        self.connected = true;
        self.retry_delay_ms = WIFI_RETRY_MIN_MS;
        let ip = self
            .wifi
            .wifi()
            .sta_netif()
            .get_ip_info()
            .map(|i| i.ip.to_string())
            .unwrap_or_else(|_| "unknown".to_string());
        info!("Wi-Fi connected, ip={ip}, rssi={:?} dBm", self.rssi_dbm());
        true
    }

    pub fn is_connected(&self) -> bool {
        self.connected
    }

    /// Reads current AP RSSI in dBm while connected.
    pub fn rssi_dbm(&self) -> Option<i8> {
        if !self.connected {
            return None;
        }
        let mut ap_info = esp_idf_svc::sys::wifi_ap_record_t::default();
        let rc = unsafe { esp_idf_svc::sys::esp_wifi_sta_get_ap_info(&mut ap_info) };
        if rc == 0 {
            Some(ap_info.rssi)
        } else {
            None
        }
    }
}
