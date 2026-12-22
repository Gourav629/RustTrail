mod api;
mod config;
mod database;
mod mqtt;
mod security;
mod services;
mod state;
mod websocket;

use anyhow::Result;
use axum::http::{HeaderValue, Method};
use axum::routing::{get, post};
use axum::{Json, Router};
use config::AppConfig;
use serde_json::json;
use state::AppState;
use std::sync::Arc;
use tokio::net::TcpListener;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::info;
use websocket::manager::WsManager;

#[tokio::main]
async fn main() -> Result<()> {
    let _ = dotenvy::dotenv();
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,hw827_backend=debug".into()),
        )
        .init();

    let cfg = Arc::new(AppConfig::from_env()?);
    let db = database::connection::connect_and_migrate(&cfg.database_url).await?;
    let ws = WsManager::default();
    let mqtt = mqtt::subscriber::start_mqtt(&cfg, db.clone(), ws.clone())?;

    let cors = if cfg.cors_origins.is_empty() {
        CorsLayer::new()
            .allow_methods([Method::GET, Method::POST])
            .allow_headers(Any)
    } else {
        let origins: Vec<HeaderValue> = cfg
            .cors_origins
            .iter()
            .filter_map(|o| o.parse().ok())
            .collect();
        CorsLayer::new()
            .allow_origin(origins)
            .allow_methods([Method::GET, Method::POST])
            .allow_headers(Any)
    };

    let state = AppState {
        config: Arc::clone(&cfg),
        db,
        mqtt,
        ws,
    };

    let app = Router::new()
        .route("/health", get(|| async { Json(json!({ "status": "ok" })) }))
        // Auth
        .route("/api/v1/auth/register", post(api::auth::register))
        .route("/api/v1/auth/login", post(api::auth::login))
        .route("/api/v1/auth/refresh", post(api::auth::refresh))
        .route("/api/v1/auth/logout", post(api::auth::logout))
        // Devices
        .route(
            "/api/v1/devices",
            get(api::devices::list_devices).post(api::devices::register_device),
        )
        .route("/api/v1/devices/{device_id}", get(api::devices::get_device))
        .route(
            "/api/v1/devices/{device_id}/status",
            get(api::devices::get_device_status),
        )
        // Telemetry & alerts
        .route(
            "/api/v1/devices/{device_id}/telemetry",
            get(api::telemetry::get_telemetry),
        )
        .route(
            "/api/v1/devices/{device_id}/telemetry/latest",
            get(api::telemetry::get_latest_telemetry),
        )
        .route(
            "/api/v1/devices/{device_id}/alerts",
            get(api::telemetry::get_alerts),
        )
        // Remote commands
        .route(
            "/api/v1/devices/{device_id}/commands",
            post(api::commands::send_command),
        )
        // WebSocket live stream
        .route(
            "/ws/devices/{device_id}",
            get(websocket::handler::ws_device_handler),
        )
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state);

    let listener = TcpListener::bind(&cfg.bind_addr).await?;
    info!("HW-827 backend listening on http://{}", cfg.bind_addr);
    axum::serve(listener, app).await?;
    Ok(())
}
