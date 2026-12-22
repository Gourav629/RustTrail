mod config;
mod diagnostics;
mod mqtt;
mod processing;
mod security;
mod sensor;
mod storage;
mod time;
mod wifi;

use anyhow::Result;
use config::{
    TelemetryPacket, DEVICE_ID, FIRMWARE_VERSION, HEALTH_INTERVAL_MS, HEARTBEAT_INTERVAL_MS,
    MAX_TELEMETRY_INTERVAL_MS, MIN_TELEMETRY_INTERVAL_MS, OFFLINE_BUFFER_CAPACITY,
    SAMPLE_PERIOD_MS, SCHEMA_VERSION, SENSOR_ID, TELEMETRY_INTERVAL_MS, WIFI_RETRY_MAX_MS,
    WIFI_RETRY_MIN_MS,
};
use diagnostics::health::DeviceHealth;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::hal::adc::oneshot::AdcDriver;
use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::hal::peripherals::Peripherals;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use log::{info, warn};
use mqtt::client::MqttManager;
use mqtt::publisher::{format_alert_json, format_status_json, DeviceCommand};
use mqtt::reconnect::Backoff;
use processing::filter::PpgProcessor;
use security::credentials::{load_mqtt_credentials, load_wifi_credentials};
use sensor::calibration::BaselineCalibrator;
use sensor::hw827::Hw827;
use sensor::validation::{SampleValidator, SensorStatus};
use std::time::Instant;
use storage::offline_buffer::OfflineBuffer;
use time::ntp::{current_utc_rfc3339, NtpSync};
use wifi::manager::WifiManager;

fn is_fault(status: SensorStatus) -> bool {
    matches!(
        status,
        SensorStatus::RailLow
            | SensorStatus::RailHigh
            | SensorStatus::Flatline
            | SensorStatus::OutOfRange
    )
}

fn main() -> Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    // Run app on an explicit 20 KiB stack so Wi-Fi/TLS/MQTT never depend on cached sdkconfig main stack size.
    std::thread::Builder::new()
        .name("hw827-app".to_string())
        .stack_size(20 * 1024)
        .spawn(|| {
            if let Err(err) = run() {
                warn!("hw827-app exited with error: {err:?}");
            }
        })?
        .join()
        .map_err(|_| anyhow::anyhow!("hw827-app thread panicked"))?;
    Ok(())
}

fn run() -> Result<()> {
    let peripherals = Peripherals::take()?;
    let sys_loop = EspSystemEventLoop::take()?;
    let nvs = EspDefaultNvsPartition::take()?;

    let adc = AdcDriver::new(peripherals.adc1)?;
    let mut hw827 = Hw827::new(&adc, peripherals.pins.gpio36)?;

    let mut health = DeviceHealth::new();
    let mut validator = SampleValidator::new();
    let mut calibrator = BaselineCalibrator::default();
    let mut processor = PpgProcessor::new();
    let mut buffer: OfflineBuffer<TelemetryPacket> = OfflineBuffer::new(OFFLINE_BUFFER_CAPACITY);

    info!(
        "Phase 4 firmware v{} started | device={} sensor={} boot_id={}",
        FIRMWARE_VERSION, DEVICE_ID, SENSOR_ID, health.boot_id
    );

    let mqtt_creds = load_mqtt_credentials(&nvs);
    if mqtt_creds.is_none() {
        warn!("No MQTT_* creds configured (env vars or NVS); sensor + buffering run offline");
    }

    let mut wifi_mgr = match load_wifi_credentials(&nvs) {
        Some(creds) => match WifiManager::new(peripherals.modem, sys_loop, nvs, &creds) {
            Ok(mgr) => Some(mgr),
            Err(err) => {
                warn!("Wi-Fi init failed (continuing offline): {err:?}");
                None
            }
        },
        None => {
            warn!("No WIFI_SSID configured; running offline");
            None
        }
    };

    let mut ntp: Option<NtpSync> = None;
    let mut mqtt_mgr: Option<MqttManager> = None;
    let mut mqtt_backoff = Backoff::new(WIFI_RETRY_MIN_MS, WIFI_RETRY_MAX_MS);

    let started = Instant::now();
    let mut telemetry_interval_ms = TELEMETRY_INTERVAL_MS;
    let mut next_telemetry_ms = telemetry_interval_ms;
    let mut next_heartbeat_ms = HEARTBEAT_INTERVAL_MS;
    let mut next_health_ms = HEALTH_INTERVAL_MS;
    let mut last_raw = 0u16;
    let mut last_status = SensorStatus::WarmingUp;
    let mut last_alerted_fault: Option<SensorStatus> = None;

    loop {
        let now_ms = started.elapsed().as_millis() as u64;

        // 1. Acquire & process HW-827 sample at 100 Hz (never blocked by network).
        match hw827.read() {
            Ok(sample) => {
                last_raw = sample.raw;
                let _ac_mv = calibrator.update(sample.mv);
                let val_status = validator.push(sample.raw);
                let is_artifact = matches!(val_status, SensorStatus::MotionArtifact)
                    || is_fault(val_status);
                let (_ac, bpm) = processor.update(sample.raw, now_ms, is_artifact);

                last_status = match val_status {
                    SensorStatus::Active if !processor.has_signal() && bpm.is_none() => {
                        SensorStatus::NoSignal
                    }
                    other => other,
                };
            }
            Err(err) => warn!("ADC read error: {err:?}"),
        }

        // 2. Maintain Wi-Fi & start SNTP once connected.
        let mut wifi_up = false;
        if let Some(ref mut mgr) = wifi_mgr {
            let newly_connected = mgr.poll(now_ms);
            wifi_up = mgr.is_connected();
            if newly_connected && ntp.is_none() {
                match NtpSync::start() {
                    Ok(sync) => {
                        info!("SNTP sync started");
                        ntp = Some(sync);
                    }
                    Err(err) => warn!("SNTP start failed: {err:?}"),
                }
            }
        }

        // 3. Connect MQTT over TLS once Wi-Fi is up (with exponential backoff).
        if wifi_up && mqtt_mgr.is_none() {
            if let Some(ref creds) = mqtt_creds {
                if mqtt_backoff.ready(now_ms) {
                    match MqttManager::connect(creds, &health.boot_id) {
                        Ok(mgr) => {
                            mqtt_backoff.reset();
                            mqtt_mgr = Some(mgr);
                        }
                        Err(err) => {
                            let wait = mqtt_backoff.record_failure(now_ms);
                            warn!("MQTT init failed (retry in {wait} ms): {err:?}");
                        }
                    }
                }
            }
        }

        // 4. On each MQTT reconnect: subscribe commands & publish retained online status.
        let rssi = wifi_mgr.as_ref().and_then(WifiManager::rssi_dbm);
        if let Some(ref mut mqtt) = mqtt_mgr {
            if mqtt.take_just_connected() {
                if let Err(err) = mqtt.subscribe_commands() {
                    warn!("Command subscribe failed: {err:?}");
                }
                let ts = current_utc_rfc3339();
                let status_json = format_status_json(
                    DEVICE_ID,
                    &health.boot_id,
                    "online",
                    rssi,
                    health.free_heap_bytes(),
                    ts.as_deref(),
                );
                if let Err(err) = mqtt.publish_qos1(&mqtt.topics.status.clone(), true, &status_json)
                {
                    warn!("Online status publish failed: {err:?}");
                }
                next_heartbeat_ms = now_ms + HEARTBEAT_INTERVAL_MS;
            }

            // 5. Handle strictly allow-listed remote commands.
            while let Some(cmd) = mqtt.next_command() {
                match cmd {
                    DeviceCommand::RequestReading => {
                        info!("cmd: request_reading");
                        next_telemetry_ms = now_ms;
                    }
                    DeviceCommand::RequestDiagnostics => {
                        info!("cmd: request_diagnostics");
                        next_heartbeat_ms = now_ms;
                    }
                    DeviceCommand::SetIntervalMs(ms) => {
                        telemetry_interval_ms =
                            ms.clamp(MIN_TELEMETRY_INTERVAL_MS, MAX_TELEMETRY_INTERVAL_MS);
                        info!("cmd: set_interval -> {telemetry_interval_ms} ms");
                        next_telemetry_ms = now_ms + telemetry_interval_ms;
                    }
                    DeviceCommand::Restart => {
                        warn!("cmd: restart requested; restarting ESP32");
                        let ts = current_utc_rfc3339();
                        let bye = format_status_json(
                            DEVICE_ID,
                            &health.boot_id,
                            "restarting",
                            rssi,
                            health.free_heap_bytes(),
                            ts.as_deref(),
                        );
                        let _ = mqtt.publish_qos1(&mqtt.topics.status.clone(), true, &bye);
                        FreeRtos::delay_ms(300);
                        unsafe { esp_idf_svc::sys::esp_restart() };
                    }
                }
            }
        }

        // 6. Queue telemetry at configured interval.
        if now_ms >= next_telemetry_ms {
            next_telemetry_ms = now_ms + telemetry_interval_ms;
            let packet = TelemetryPacket {
                schema_version: SCHEMA_VERSION,
                device_id: DEVICE_ID.to_string(),
                sensor_id: SENSOR_ID.to_string(),
                boot_id: health.boot_id.clone(),
                sequence: health.next_sequence(),
                timestamp: current_utc_rfc3339(),
                raw_value: last_raw,
                processed_value: processor.current_bpm().map(|b| (b * 10.0).round() / 10.0),
                unit: "bpm",
                sensor_status: last_status.as_str(),
                firmware_version: FIRMWARE_VERSION,
            };
            buffer.push(packet);
        }

        // 7. Drain offline buffer FIFO when MQTT is connected (max 5/loop to keep 100 Hz smooth).
        if let Some(ref mut mqtt) = mqtt_mgr {
            if mqtt.is_connected() {
                let topic = mqtt.topics.telemetry.clone();
                for _ in 0..5 {
                    let Some(pkt) = buffer.pop_front() else {
                        break;
                    };
                    if let Ok(json) = serde_json::to_string(&pkt) {
                        if let Err(err) = mqtt.publish_qos1(&topic, false, &json) {
                            warn!("Telemetry publish failed; re-queuing seq={}: {err:?}", pkt.sequence);
                            buffer.push_front(pkt);
                            break;
                        }
                    }
                }

                // Publish alert once on sensor fault transition.
                if is_fault(last_status) {
                    if last_alerted_fault != Some(last_status) {
                        let ts = current_utc_rfc3339();
                        let alert = format_alert_json(
                            DEVICE_ID,
                            &health.boot_id,
                            last_status.as_str(),
                            "Sensor fault detected on HW-827 ADC1",
                            ts.as_deref(),
                        );
                        if mqtt
                            .publish_qos1(&mqtt.topics.alerts.clone(), false, &alert)
                            .is_ok()
                        {
                            last_alerted_fault = Some(last_status);
                        }
                    }
                } else {
                    last_alerted_fault = None;
                }

                // Retained heartbeat status.
                if now_ms >= next_heartbeat_ms {
                    next_heartbeat_ms = now_ms + HEARTBEAT_INTERVAL_MS;
                    let ts = current_utc_rfc3339();
                    let status_json = format_status_json(
                        DEVICE_ID,
                        &health.boot_id,
                        "online",
                        rssi,
                        health.free_heap_bytes(),
                        ts.as_deref(),
                    );
                    if let Err(err) =
                        mqtt.publish_qos1(&mqtt.topics.status.clone(), true, &status_json)
                    {
                        warn!("Heartbeat publish failed: {err:?}");
                    }
                }
            }
        }

        // 8. Periodic serial diagnostics.
        if now_ms >= next_health_ms {
            next_health_ms = now_ms + HEALTH_INTERVAL_MS;
            let mqtt_up = mqtt_mgr.as_ref().is_some_and(MqttManager::is_connected);
            let ntp_ok = ntp.as_ref().is_some_and(NtpSync::is_synced);
            info!(
                "health: heap={}B wifi={} mqtt={} rssi={:?} ntp={} buf={} dropped={} status={} bpm={:?} bias_mv={:.0}",
                health.free_heap_bytes(),
                wifi_up,
                mqtt_up,
                rssi,
                ntp_ok,
                buffer.len(),
                buffer.dropped_total(),
                last_status.as_str(),
                processor.current_bpm().map(|b| (b * 10.0).round() / 10.0),
                calibrator.baseline_mv().unwrap_or(0.0),
            );
        }

        FreeRtos::delay_ms(SAMPLE_PERIOD_MS);
    }
}
