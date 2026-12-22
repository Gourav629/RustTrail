use crate::config::AppConfig;
use crate::mqtt::publisher::MqttPublisher;
use crate::websocket::manager::WsManager;
use sqlx::PgPool;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: PgPool,
    pub mqtt: MqttPublisher,
    pub ws: WsManager,
}
