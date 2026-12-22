use anyhow::{anyhow, Context, Result};
use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub bind_addr: String,
    pub database_url: String,
    pub jwt_secret: String,
    pub jwt_access_ttl_secs: i64,
    pub jwt_refresh_ttl_secs: i64,
    pub mqtt_host: String,
    pub mqtt_port: u16,
    pub mqtt_client_id: String,
    pub mqtt_username: String,
    pub mqtt_password: String,
    pub mqtt_ca_cert_path: String,
    pub cors_origins: Vec<String>,
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        let jwt_secret = require_env("JWT_SECRET")?;
        if jwt_secret.len() < 32 {
            return Err(anyhow!("JWT_SECRET must be at least 32 characters"));
        }

        let mqtt_port = env::var("MQTT_PORT")
            .unwrap_or_else(|_| "8883".to_string())
            .parse::<u16>()
            .context("invalid MQTT_PORT")?;

        let jwt_access_ttl_secs = env::var("JWT_ACCESS_TTL_SECS")
            .unwrap_or_else(|_| "900".to_string())
            .parse::<i64>()
            .context("invalid JWT_ACCESS_TTL_SECS")?;

        let jwt_refresh_ttl_secs = env::var("JWT_REFRESH_TTL_SECS")
            .unwrap_or_else(|_| "604800".to_string())
            .parse::<i64>()
            .context("invalid JWT_REFRESH_TTL_SECS")?;

        let cors_origins = env::var("CORS_ORIGINS")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
            .collect();

        Ok(Self {
            bind_addr: env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".to_string()),
            database_url: require_env("DATABASE_URL")?,
            jwt_secret,
            jwt_access_ttl_secs,
            jwt_refresh_ttl_secs,
            mqtt_host: require_env("MQTT_HOST")?,
            mqtt_port,
            mqtt_client_id: env::var("MQTT_CLIENT_ID")
                .unwrap_or_else(|_| "hw827_backend".to_string()),
            mqtt_username: require_env("MQTT_USERNAME")?,
            // Empty allowed for token-as-username brokers (e.g. flespi).
            mqtt_password: env::var("MQTT_PASSWORD").unwrap_or_default(),
            mqtt_ca_cert_path: require_env("MQTT_CA_CERT_PATH")?,
            cors_origins,
        })
    }
}

fn require_env(name: &str) -> Result<String> {
    let val = env::var(name).with_context(|| format!("missing required env var {name}"))?;
    if val.trim().is_empty() {
        return Err(anyhow!("env var {name} must not be empty"));
    }
    Ok(val)
}
