//! Delivery shared by the lab and print hand-offs.

use std::path::Path;
use std::sync::{Mutex, PoisonError};

use crate::db::{
    self,
    repositories::{notification_queue_repo, user_repo},
};
use crate::errors::AppError;
use crate::models::notification::NewNotification;
use crate::models::user::{SessionUser, User};
use crate::services::events::EventBus;
use crate::services::notification_worker::enqueue_and_broadcast;

/// Makes "already told?" and the insert one step when requests overlap.
static SENDING: Mutex<()> = Mutex::new(());

pub struct Notice<'a> {
    pub kind: &'a str,
    /// Payload field that identifies the subject; one row per user and subject.
    pub key: &'a str,
    pub subject_id: i64,
    pub title: String,
    pub body: String,
    pub payload: serde_json::Value,
}

/// One row per matching active user, never the actor, never the same subject twice.
pub fn send(
    db_path: &Path,
    events: &EventBus,
    notice: Notice,
    actor: &SessionUser,
    to: impl Fn(&User) -> bool,
) -> Result<(), AppError> {
    let _one_at_a_time = SENDING.lock().unwrap_or_else(PoisonError::into_inner);
    let connection = db::open(db_path)?;
    for user in user_repo::list(&connection)? {
        if !user.active || user.id == actor.id || !to(&user) {
            continue;
        }
        if notification_queue_repo::exists_about(
            &connection,
            user.id,
            notice.kind,
            notice.key,
            notice.subject_id,
        )? {
            continue;
        }
        let input = NewNotification {
            user_id: user.id,
            sender_user_id: Some(actor.id),
            kind: notice.kind.into(),
            title: notice.title.clone(),
            body: notice.body.clone(),
            payload: notice.payload.clone(),
            scheduled_for: None,
        };
        enqueue_and_broadcast(db_path, events, input)?;
    }
    Ok(())
}

pub fn clear(db_path: &Path, kind: &str, key: &str, id: i64) -> Result<(), AppError> {
    notification_queue_repo::mark_read_about(&db::open(db_path)?, kind, key, id)
}

pub fn log(result: Result<(), AppError>) {
    if let Err(error) = result {
        eprintln!("lab notification: {error}");
    }
}

/// A lab walk-in has no token.
pub fn token_or_visit(token: &Option<String>, visit_id: i64) -> String {
    token
        .clone()
        .unwrap_or_else(|| format!("Visit #{visit_id}"))
}
