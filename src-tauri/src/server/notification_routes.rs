use std::collections::HashMap;

use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::{Extension, Json};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::db::AppState;
use crate::services::push_service;

use super::auth::{bearer, AuthUser, ClientIp};
use super::dispatch;
use super::error::ApiError;

// REST-shaped aliases for the notification commands. Each one only reshapes
// its arguments and goes through `dispatch::call`, so role checks and the
// service call are identical to `/api/<command>` and the Tauri command.

pub async fn list(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Extension(ClientIp(ip)): Extension<ClientIp>,
    Query(query): Query<HashMap<String, i64>>,
) -> Result<Json<Value>, ApiError> {
    let args: Map<String, Value> = query
        .into_iter()
        .map(|(k, v)| (k, Value::from(v)))
        .collect();
    call(&state, &user, ip, "list_notifications", Value::Object(args))
}

pub async fn unread_count(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Extension(ClientIp(ip)): Extension<ClientIp>,
) -> Result<Json<Value>, ApiError> {
    call(
        &state,
        &user,
        ip,
        "notification_unread_count",
        Value::Object(Map::new()),
    )
}

pub async fn mark_read(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Extension(ClientIp(ip)): Extension<ClientIp>,
    Path(id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    call(
        &state,
        &user,
        ip,
        "mark_notification_read",
        serde_json::json!({ "id": id }),
    )
}

pub async fn call_staff(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Extension(ClientIp(ip)): Extension<ClientIp>,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    let args = serde_json::from_slice::<Value>(&body)?;
    call(&state, &user, ip, "call_staff", args)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterPhone {
    device_token: String,
}

/// Called by the Android listener, never by the SPA, so it has no command.
pub async fn register_phone(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    let input = serde_json::from_slice::<RegisterPhone>(&body)?;
    let enabled = push_service::register(&state.db_path, bearer(&headers)?, &input.device_token)?;
    Ok(Json(serde_json::json!({ "pushEnabled": enabled })))
}

fn call(
    state: &AppState,
    user: &AuthUser,
    ip: std::net::IpAddr,
    command: &str,
    args: Value,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(dispatch::call(state, &user.0, ip, command, args)?))
}
