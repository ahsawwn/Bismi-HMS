use std::path::Path;
use std::time::Duration;

use crate::db::{self, repositories::notification_queue_repo};
use crate::errors::AppError;
use crate::models::notification::{AppNotification, NewNotification};

use super::events::{AppEvent, EventBus};

/// How often scheduled (future) notifications are checked for delivery.
pub const POLL_INTERVAL: Duration = Duration::from_secs(30);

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

fn event_for(notification: &AppNotification) -> AppEvent {
    AppEvent::Notification {
        user_id: notification.user_id,
        notification_id: notification.id,
        title: notification.title.clone(),
        body: notification.body.clone(),
        kind: notification.kind.clone(),
    }
}
