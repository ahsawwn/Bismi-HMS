use std::convert::Infallible;
use std::time::Duration;

use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::sse::{Event, KeepAlive, Sse};
use futures_util::stream::{self, Stream};
use serde::Deserialize;
use tokio::sync::broadcast::error::RecvError;

use crate::auth;
use crate::db::AppState;
use crate::services::session_service;

use super::auth::bearer;
use super::error::ApiError;

const KEEP_ALIVE: Duration = Duration::from_secs(15);

#[derive(Debug, Deserialize)]
pub struct EventsQuery {
    token: Option<String>,
}

/// `GET /api/events` — the per-user real-time stream (LAN-only).
/// Browsers' `EventSource` cannot send headers, so the bearer token may also
/// arrive as `?token=`. The session is re-checked before every event, so a
/// logged-out or expired session stops receiving pushes and the stream ends.
pub async fn events(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<EventsQuery>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, ApiError> {
    let token = match bearer(&headers) {
        Ok(token) => token.to_owned(),
        Err(error) => query.token.filter(|token| !token.is_empty()).ok_or(error)?,
    };
    let user = session_service::authorize(&state.db_path, &token, &auth::ALL_ROLES)?;
    let receiver = state.events.subscribe();
    let ready = Event::default().event("ready").data("{}");

    let pushes = stream::unfold(
        (receiver, state, token, user.id),
        |(mut receiver, state, token, user_id)| async move {
            loop {
                let event = match receiver.recv().await {
                    Ok(event) if event.is_for(user_id) => event,
                    Ok(_) => continue,
                    // Missed events: tell the client to refetch over HTTP.
                    Err(RecvError::Lagged(_)) => {
                        let resync = Event::default().event("resync").data("{}");
                        return Some((Ok(resync), (receiver, state, token, user_id)));
                    }
                    Err(RecvError::Closed) => return None,
                };
                if session_service::authorize(&state.db_path, &token, &auth::ALL_ROLES).is_err() {
                    return None;
                }
                let Ok(payload) = Event::default().event(event.name()).json_data(&event) else {
                    continue;
                };
                return Some((Ok(payload), (receiver, state, token, user_id)));
            }
        },
    );
    let stream = futures_util::StreamExt::chain(stream::once(async { Ok(ready) }), pushes);
    Ok(Sse::new(stream).keep_alive(KeepAlive::new().interval(KEEP_ALIVE)))
}
