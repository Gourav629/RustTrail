use crate::config::AppConfig;
use crate::mqtt::handler::dispatch_message;
use crate::mqtt::publisher::MqttPublisher;
use crate::services::telemetry_service::SequenceTracker;
use crate::websocket::manager::WsManager;
use anyhow::{Context, Result};
use rumqttc::{AsyncClient, Event, MqttOptions, Packet, QoS, TlsConfiguration, Transport};
use sqlx::PgPool;
use std::fs;
use std::time::Duration;
use tracing::{info, warn};

pub fn start_mqtt(
    cfg: &AppConfig,
    pool: PgPool,
    ws: WsManager,
) -> Result<MqttPublisher> {
    let ca_bytes = fs::read(&cfg.mqtt_ca_cert_path)
        .with_context(|| format!("failed reading MQTT CA cert at {}", cfg.mqtt_ca_cert_path))?;

    let mut opts = MqttOptions::new(&cfg.mqtt_client_id, &cfg.mqtt_host, cfg.mqtt_port);
    opts.set_credentials(&cfg.mqtt_username, &cfg.mqtt_password);
    opts.set_keep_alive(Duration::from_secs(30));
    opts.set_transport(Transport::Tls(TlsConfiguration::Simple {
        ca: ca_bytes,
        alpn: None,
        client_auth: None,
    }));

    let (client, mut eventloop) = AsyncClient::new(opts, 64);
    let sub_client = client.clone();
    let tracker = SequenceTracker::default();

    // Separate task: MQTT ingestion stays independent from HTTP/WS request handling.
    tokio::spawn(async move {
        let mut backoff = Duration::from_secs(2);
        loop {
            match eventloop.poll().await {
                Ok(Event::Incoming(Packet::ConnAck(_))) => {
                    info!("Backend MQTT TLS connected; subscribing to hw827/v1/devices/+/...");
                    backoff = Duration::from_secs(2);
                    for suffix in ["telemetry", "status", "alerts"] {
                        let topic = format!("hw827/v1/devices/+/{suffix}");
                        if let Err(err) = sub_client.subscribe(&topic, QoS::AtLeastOnce).await {
                            warn!("Failed subscribing to {topic}: {err:?}");
                        }
                    }
                }
                Ok(Event::Incoming(Packet::Publish(p))) => {
                    let db = pool.clone();
                    let ws_clone = ws.clone();
                    let tr = tracker.clone();
                    let topic = p.topic;
                    let payload = p.payload;
                    // Handle each message off the eventloop task so DB latency never stalls MQTT pings.
                    tokio::spawn(async move {
                        dispatch_message(&db, &ws_clone, &tr, &topic, &payload).await;
                    });
                }
                Ok(_) => {}
                Err(err) => {
                    warn!("MQTT eventloop error: {err:?} (retrying in {}s)", backoff.as_secs());
                    tokio::time::sleep(backoff).await;
                    backoff = (backoff * 2).min(Duration::from_secs(60));
                }
            }
        }
    });

    Ok(MqttPublisher::new(client))
}
