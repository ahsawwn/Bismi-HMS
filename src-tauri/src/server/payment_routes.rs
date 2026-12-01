use std::collections::HashMap;

use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::{Extension, Json};
use serde_json::{json, Value};

use crate::db::AppState;

use super::auth::{AuthUser, ClientIp};
use super::dispatch;
use super::error::ApiError;

// REST-shaped aliases for the payment commands. Each only reshapes its
// arguments and goes through `dispatch::call`, so role checks and the service
// call are identical to `/api/<command>` and the Tauri command.

type Caller = (Extension<AuthUser>, Extension<ClientIp>);

pub async fn record(
    State(state): State<AppState>,
    caller: Caller,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    call(&state, caller, "record_payment", serde_json::from_slice(&body)?)
}

pub async fn reverse(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<i64>,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    let body = serde_json::from_slice::<Value>(&body)?;
    let reason = body.get("reason").or_else(|| body.pointer("/input/reason"));
    let args = json!({ "id": id, "input": { "reason": reason } });
    call(&state, caller, "reverse_payment", args)
}

pub async fn raast_qr(
    State(state): State<AppState>,
    caller: Caller,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    call(&state, caller, "generate_raast_qr", serde_json::from_slice(&body)?)
}

pub async fn summary(
    State(state): State<AppState>,
    caller: Caller,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Value>, ApiError> {
    let args = json!({ "date": query.get("date") });
    call(&state, caller, "get_payments_summary", args)
}

pub async fn charge_state(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    call(&state, caller, "get_charge_state", json!({ "id": id }))
}

pub async fn for_visit(
    State(state): State<AppState>,
    caller: Caller,
    Path(id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    call(&state, caller, "list_visit_payments", json!({ "id": id }))
}

fn call(
    state: &AppState,
    (Extension(user), Extension(ClientIp(ip))): Caller,
    command: &str,
    args: Value,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(dispatch::call(state, &user.0, ip, command, args)?))
}
