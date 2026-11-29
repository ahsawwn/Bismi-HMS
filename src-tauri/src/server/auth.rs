use std::net::{IpAddr, SocketAddr};

use axum::extract::{ConnectInfo, Request, State};
use axum::http::header::AUTHORIZATION;
use axum::http::HeaderMap;
use axum::middleware::Next;
use axum::response::Response;

use crate::auth;
use crate::db::AppState;
use crate::models::user::SessionUser;
use crate::services::{lan_guard, session_service};

use super::error::ApiError;

#[derive(Clone)]
pub struct AuthUser(pub SessionUser);

pub fn bearer(headers: &HeaderMap) -> Result<&str, ApiError> {
    let header = headers
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .ok_or_else(ApiError::unauthorized)?;
    header
        .strip_prefix("Bearer ")
        .or_else(|| header.strip_prefix("bearer "))
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .ok_or_else(ApiError::unauthorized)
}

/// Bearer authentication for every protected `/api/*` command. Token
/// validation, inactivity refresh, role reload and the 12h/7d limits all live
/// in `session_service`, so HTTP and Tauri cannot drift apart.
pub async fn require_auth(
    State(state): State<AppState>,
    mut request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let token = bearer(request.headers())?.to_owned();
    let user = session_service::authorize(&state.db_path, &token, &auth::ALL_ROLES)?;
    request.extensions_mut().insert(AuthUser(user));
    Ok(next.run(request).await)
}

/// The peer address of an HTTP request, inserted by `lan_only`.
#[derive(Clone, Copy)]
pub struct ClientIp(pub IpAddr);

/// LAN restriction for every non-public `/api` route: the peer must be
/// loopback or in the server's /24, else `403 LAN_ONLY`. A request without
/// connect info is refused rather than trusted.
pub async fn lan_only(mut request: Request, next: Next) -> Result<Response, ApiError> {
    let peer = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(address)| address.ip())
        .ok_or_else(ApiError::forbidden)?;
    lan_guard::ensure_lan(peer)?;
    request.extensions_mut().insert(ClientIp(peer));
    Ok(next.run(request).await)
}
