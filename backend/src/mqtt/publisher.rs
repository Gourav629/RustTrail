use anyhow::{anyhow, Result};
use rumqttc::{AsyncClient, QoS};

#[derive(Clone)]
pub struct MqttPublisher {
    client: AsyncClient,
}

impl MqttPublisher {
    pub fn new(client: AsyncClient) -> Self {
        Self { client }
    }

    pub async fn publish_command(&self, device_id: &str, payload: &str) -> Result<()> {
        let topic = format!("hw827/v1/devices/{device_id}/commands");
        self.client
            .publish(topic, QoS::AtLeastOnce, false, payload.as_bytes())
            .await
            .map_err(|e| anyhow!("mqtt publish failed: {e}"))
    }
}
