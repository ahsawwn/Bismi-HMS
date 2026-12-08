//! Wakes phones whose background listener the system has frozen. The push
//! carries a notification id and nothing else; SSE stays the normal channel.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio::sync::broadcast::error::RecvError;

use crate::auth;
use crate::db::{self, repositories::push_token_repo};
use crate::errors::AppError;

use super::events::{AppEvent, EventBus};
use super::fcm_client::{Delivery, FcmClient};
use super::session_service;

const KEY_FILE: &str = "fcm-key.json";
const MAX_DEVICE_TOKEN: usize = 4096;

/// Remembers the phone behind a session; called by the phone itself. Returns
/// whether this server can push at all, so the phone can warn staff when
/// background calls depend on an open socket alone.
pub fn register(db_path: &Path, session_token: &str, device_token: &str) -> Result<bool, AppError> {
    session_service::authorize(db_path, session_token, &auth::ALL_ROLES)?;
    let valid = !device_token.is_empty()
        && device_token.len() <= MAX_DEVICE_TOKEN
        && device_token.chars().all(|c| c.is_ascii_graphic());
    if !valid {
        return Err(AppError::Validation("Invalid device token".into()));
    }
    let mut connection = db::open(db_path)?;
    push_token_repo::save(&mut connection, session_token, device_token)?;
    Ok(db_path.with_file_name(KEY_FILE).is_file())
}

/// Pushes every staff call. The key sits beside the database and is read at
/// start, so restart the app after adding it.
pub async fn run(db_path: PathBuf, events: EventBus) {
    let key = db_path.with_file_name(KEY_FILE);
    let client = match FcmClient::load(&key) {
        Ok(Some(client)) => Arc::new(client),
        Ok(None) => return eprintln!("push: off (no {KEY_FILE})"),
        Err(error) => return eprintln!("push: off ({KEY_FILE}: {error})"),
    };
    let mut receiver = events.subscribe();
    loop {
        match receiver.recv().await {
            Ok(event) => {
                if let Some((user_id, notification_id)) = staff_call(&event) {
                    tokio::spawn(wake_user(
                        client.clone(),
                        db_path.clone(),
                        user_id,
                        notification_id,
                    ));
                }
            }
            Err(RecvError::Lagged(missed)) => eprintln!("push: skipped {missed} events"),
            Err(RecvError::Closed) => return,
        }
    }
}

fn staff_call(event: &AppEvent) -> Option<(i64, i64)> {
    match event {
        AppEvent::Notification {
            user_id,
            notification_id,
            kind,
            ..
        } if matches!(
            kind.as_str(),
            "staff_call" | "staff_call_urgent" | "task_urgent" | "task_broadcast"
        ) => {
            Some((*user_id, *notification_id))
        }
        _ => None,
    }
}

async fn wake_user(client: Arc<FcmClient>, db_path: PathBuf, user_id: i64, notification_id: i64) {
    let tokens = match db::open(&db_path).and_then(|c| push_token_repo::for_user(&c, user_id)) {
        Ok(tokens) => tokens,
        Err(error) => return eprintln!("push: {error}"),
    };
    for token in tokens {
        match client.wake(&token, notification_id).await {
            Ok(Delivery::Sent) => {}
            Ok(Delivery::Gone) => {
                let removed = db::open(&db_path).and_then(|c| push_token_repo::delete(&c, &token));
                if let Err(error) = removed {
                    eprintln!("push: {error}");
                }
            }
            Err(error) => eprintln!("push: call {notification_id} not sent: {error}"),
        }
    }
}

#[cfg(test)]
#[path = "push_service_tests.rs"]
mod tests;
