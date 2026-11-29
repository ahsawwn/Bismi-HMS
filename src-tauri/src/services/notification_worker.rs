use std::path::Path;
use std::time::Duration;

use crate::db::{self, repositories::notification_queue_repo};
use crate::errors::AppError;
use crate::models::notification::{AppNotification, NewNotification};

use super::events::{AppEvent, EventBus};

/// How often scheduled (future) notifications are checked for delivery.
pub const POLL_INTERVAL: Duration = Duration::from_secs(30);

/// How often today's rosters are scanned for 30-minute shift reminders.
pub const SHIFT_REMINDER_INTERVAL: Duration = Duration::from_secs(15 * 60);

/// The single way to create a notification. It inserts the `notification_queue`
/// row and, when the row is already due, pushes it on the broadcast channel at
/// once; future rows are pushed by `deliver_due` when their time comes.
/// Commands and other services never insert into `notification_queue` directly.
pub fn enqueue_and_broadcast(
    db_path: &Path,
    events: &EventBus,
    input: NewNotification,
) -> Result<AppNotification, AppError> {
    let connection = db::open(db_path)?;
    let (notification, due) = notification_queue_repo::insert(&connection, &input)?;
    if due {
        notification_queue_repo::mark_delivered(&connection, notification.id)?;
        events.publish(event_for(&notification));
    }
    Ok(notification)
}

/// `enqueue_and_broadcast` with de-duplication: when an unread row with the
/// same user, kind and `payload.mergeKey` was created in the last
/// `window_seconds`, that row is rewritten (and re-pushed if due) instead of
/// a new one being inserted. Without a match it is exactly
/// `enqueue_and_broadcast`.
pub fn enqueue_or_merge(
    db_path: &Path,
    events: &EventBus,
    input: NewNotification,
    window_seconds: i64,
) -> Result<AppNotification, AppError> {
    let merge_key = input.payload.get("mergeKey").and_then(|value| value.as_str());
    if let Some(key) = merge_key {
        let connection = db::open(db_path)?;
        let existing = notification_queue_repo::find_mergeable(
            &connection,
            input.user_id,
            &input.kind,
            key,
            window_seconds,
        )?;
        if let Some(id) = existing {
            let (notification, due) =
                notification_queue_repo::replace_content(&connection, id, &input)?;
            if due {
                notification_queue_repo::mark_delivered(&connection, notification.id)?;
                events.publish(event_for(&notification));
            }
            return Ok(notification);
        }
    }
    enqueue_and_broadcast(db_path, events, input)
}

/// Publishes every scheduled row whose time has passed. Returns how many.
pub fn deliver_due(db_path: &Path, events: &EventBus) -> Result<usize, AppError> {
    let connection = db::open(db_path)?;
    let due = notification_queue_repo::due_undelivered(&connection)?;
    for notification in &due {
        notification_queue_repo::mark_delivered(&connection, notification.id)?;
        events.publish(event_for(notification));
    }
    Ok(due.len())
}

/// Runs `deliver_due` forever on the LAN server's runtime.
pub async fn run(db_path: std::path::PathBuf, events: EventBus) {
    let mut interval = tokio::time::interval(POLL_INTERVAL);
    loop {
        interval.tick().await;
        let path = db_path.clone();
        let bus = events.clone();
        match tokio::task::spawn_blocking(move || deliver_due(&path, &bus)).await {
            Ok(Ok(_)) => {}
            Ok(Err(error)) => eprintln!("notification worker: {error}"),
            Err(error) => eprintln!("notification worker task failed: {error}"),
        }
    }
}

/// Second periodic task: every 15 minutes, enqueue "shift starts soon"
/// reminders for rostered shifts (see `roster_service::send_shift_reminders`).
pub async fn run_shift_reminders(db_path: std::path::PathBuf, events: EventBus) {
    let mut interval = tokio::time::interval(SHIFT_REMINDER_INTERVAL);
    loop {
        interval.tick().await;
        let path = db_path.clone();
        let bus = events.clone();
        let task = move || super::roster_service::send_shift_reminders(&path, &bus);
        match tokio::task::spawn_blocking(task).await {
            Ok(Ok(_)) => {}
            Ok(Err(error)) => eprintln!("shift reminder worker: {error}"),
            Err(error) => eprintln!("shift reminder task failed: {error}"),
        }
    }
}

fn event_for(notification: &AppNotification) -> AppEvent {
    AppEvent::Notification {
        user_id: notification.user_id,
        notification_id: notification.id,
        title: notification.title.clone(),
        body: notification.body.clone(),
        kind: notification.kind.clone(),
    }
}
