use std::collections::HashMap;

use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::{Extension, Json};
use serde_json::{json, Value};

use crate::db::AppState;

use super::auth::{AuthUser, ClientIp};
use super::dispatch;
use super::error::ApiError;

// REST-shaped aliases for the roster commands. Each only reshapes its
// arguments and goes through `dispatch::call`, so role checks and the service
// call are identical to `/api/<command>` and the Tauri command.

fn range(query: &HashMap<String, String>) -> Value {
    json!({ "from": query.get("from"), "to": query.get("to") })
}

pub async fn list(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Extension(ClientIp(ip)): Extension<ClientIp>,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Value>, ApiError> {
    call(&state, &user, ip, "list_roster", range(&query))
}

pub async fn mine(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Extension(ClientIp(ip)): Extension<ClientIp>,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Value>, ApiError> {
    call(&state, &user, ip, "get_my_roster", range(&query))
}

pub async fn save(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Extension(ClientIp(ip)): Extension<ClientIp>,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    let args = serde_json::from_slice::<Value>(&body)?;
    call(&state, &user, ip, "save_roster_entry", args)
}

pub async fn bulk(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Extension(ClientIp(ip)): Extension<ClientIp>,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    let args = serde_json::from_slice::<Value>(&body)?;
    call(&state, &user, ip, "bulk_assign_roster", args)
}

pub async fn delete(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Extension(ClientIp(ip)): Extension<ClientIp>,
    Path(id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    call(
        &state,
        &user,
        ip,
        "delete_roster_entry",
        json!({ "id": id }),
    )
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
