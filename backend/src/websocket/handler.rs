use crate::database::repository;
use crate::security::jwt::verify_access_token;
use crate::security::permissions::{auth_error, is_valid_device_id};
use crate::state::AppState;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::IntoResponse;
use futures_util::{SinkExt, StreamExt};
use serde::Deserialize;
use std::time::Duration;
use tokio::time::interval;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct WsQuery {
    pub token: Option<String>,
}

pub async fn ws_device_handler(
    State(state): State<AppState>,
    Path(device_id): Path<String>,
    Query(query): Query<WsQuery>,
    headers: HeaderMap,
    ws: WebSocketUpgrade,
) -> impl IntoResponse {
    if !is_valid_device_id(&device_id) {
        return auth_error(StatusCode::BAD_REQUEST, "invalid device_id").into_response();
    }

    let token = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(ToOwned::to_owned)
        .or(query.token);

    let Some(token) = token else {
        return auth_error(StatusCode::UNAUTHORIZED, "missing jwt token").into_response();
    };

    let claims = match verify_access_token(&state.config.jwt_secret, &token) {
        Ok(c) => c,
        Err(_) => return auth_error(StatusCode::UNAUTHORIZED, "invalid or expired token").into_response(),
    };
    let Ok(user_id) = Uuid::parse_str(&claims.sub) else {
        return auth_error(StatusCode::UNAUTHORIZED, "invalid token subject").into_response();
    };

    match repository::user_owns_device(&state.db, user_id, &device_id).await {
        Ok(true) => {}
        Ok(false) => return auth_error(StatusCode::FORBIDDEN, "device access denied").into_response(),
        Err(_) => return auth_error(StatusCode::INTERNAL_SERVER_ERROR, "database error").into_response(),
    }

    let rx = state.ws.subscribe(&device_id);
    ws.on_upgrade(move |socket| handle_socket(socket, rx))
        .into_response()
}

async fn handle_socket(socket: WebSocket, mut rx: tokio::sync::broadcast::Receiver<String>) {
    let (mut sender, mut receiver) = socket.split();
    let mut ping = interval(Duration::from_secs(25));
    ping.tick().await;

    loop {
        tokio::select! {
            msg = rx.recv() => {
                match msg {
                    Ok(text) => {
                        if sender.send(Message::Text(text.into())).await.is_err() {
                            break;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                    Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                }
            }
            _ = ping.tick() => {
                if sender.send(Message::Ping(Vec::new().into())).await.is_err() {
                    break;
                }
            }
            incoming = receiver.next() => {
                match incoming {
                    Some(Ok(Message::Ping(p))) => {
                        if sender.send(Message::Pong(p)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Err(_)) => break,
                    _ => {}
                }
            }
        }
    }
}
