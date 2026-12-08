use std::path::Path;

use crate::db::{self, repositories::notification_queue_repo};
use crate::errors::AppError;
use crate::models::notification::{AppNotification, NotificationListQuery};
use crate::models::user::SessionUser;

mod calls;

pub use calls::{call_role, call_staff, call_targets, STAFF_CALL_URGENT_KIND};

const DEFAULT_PAGE: i64 = 40;

/// Every user reads only their own notification center.
pub fn list(
    db_path: &Path,
    actor: &SessionUser,
    query: NotificationListQuery,
) -> Result<Vec<AppNotification>, AppError> {
    let limit = query.limit.unwrap_or(DEFAULT_PAGE).clamp(1, 100);
    notification_queue_repo::list_for_user(&db::open(db_path)?, actor.id, limit, query.before_id)
}

pub fn unread_count(db_path: &Path, actor: &SessionUser) -> Result<i64, AppError> {
    notification_queue_repo::unread_count(&db::open(db_path)?, actor.id)
}

pub fn mark_read(db_path: &Path, actor: &SessionUser, id: i64) -> Result<bool, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    notification_queue_repo::mark_read(&db::open(db_path)?, id, actor.id)
}

#[cfg(test)]
mod tests {
    use super::calls::STAFF_CALL_KIND;
    use super::*;
    use crate::models::notification::{CallStaffInput, NewNotification};
    use crate::models::user::Role;
    use crate::services::events::{AppEvent, EventBus};
    use crate::services::notification_worker::{deliver_due, enqueue_and_broadcast};

    fn setup() -> std::path::PathBuf {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("bismi-notify-{unique}.db"));
        db::run_migrations(&path).expect("migrations");
        db::open(&path)
            .expect("open")
            .execute_batch(
                "INSERT INTO users (id, username, display_name, password_hash, role) VALUES \
                 (1, 'doc', 'Dr Ayesha', 'hash', 'doctor'), \
                 (2, 'nurse', 'Nurse Bilal', 'hash', 'reception'), \
                 (3, 'gone', 'Former', 'hash', 'reception'); \
                 UPDATE users SET active = 0 WHERE id = 3;",
            )
            .expect("users");
        path
    }

    fn call(message: &str, target: i64) -> CallStaffInput {
        CallStaffInput {
            target_user_id: target,
            message: message.into(),
            visit_id: None,
            urgent: false,
        }
    }

    #[test]
    fn call_staff_enqueues_and_broadcasts_immediately() {
        let path = setup();
        let bus = EventBus::new();
        let mut receiver = bus.subscribe();
        let doctor = SessionUser::test_as(1, "doc", "Dr Ayesha", Role::Doctor, None);
        let created = call_staff(&path, &bus, &doctor, call("Come to room 3", 2)).expect("call");
        assert_eq!(created.user_id, 2);
        assert_eq!(created.payload["fromUserName"], "Dr Ayesha");

        let AppEvent::Notification {
            user_id,
            notification_id,
            kind,
            ..
        } = receiver.try_recv().expect("broadcast")
        else {
            panic!("expected a notification event");
        };
        assert_eq!(
            (user_id, notification_id, kind.as_str()),
            (2, created.id, STAFF_CALL_KIND)
        );
        // Already delivered: the worker must not push it twice.
        assert_eq!(deliver_due(&path, &bus).expect("worker"), 0);

        let nurse = SessionUser::test_as(2, "nurse", "Nurse Bilal", Role::Reception, None);
        assert_eq!(unread_count(&path, &nurse).expect("count"), 1);
        assert_eq!(unread_count(&path, &doctor).expect("count"), 0);
        assert!(!mark_read(&path, &doctor, created.id).expect("other user"));
        assert!(mark_read(&path, &nurse, created.id).expect("own"));
        assert_eq!(unread_count(&path, &nurse).expect("count"), 0);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn call_staff_is_rate_limited_and_validated() {
        let path = setup();
        let bus = EventBus::new();
        let doctor = SessionUser::test_as(1, "doc", "Dr Ayesha", Role::Doctor, None);
        assert!(call_staff(&path, &bus, &doctor, call("hi", 1)).is_err());
        assert!(call_staff(&path, &bus, &doctor, call("hi", 3)).is_err());
        assert!(call_staff(&path, &bus, &doctor, call("  ", 2)).is_err());
        for _ in 0..3 {
            call_staff(&path, &bus, &doctor, call("Need help with IV", 2)).expect("call");
        }
        let limited = call_staff(&path, &bus, &doctor, call("again", 2));
        assert_eq!(
            limited.err().map(|error| error.code()),
            Some("RATE_LIMITED")
        );
        let targets = call_targets(&path, &doctor).expect("targets");
        assert_eq!(targets.iter().map(|t| t.id).collect::<Vec<_>>(), vec![2]);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn scheduled_notifications_wait_for_the_worker() {
        let path = setup();
        let bus = EventBus::new();
        let mut receiver = bus.subscribe();
        let future = NewNotification {
            user_id: 2,
            sender_user_id: None,
            kind: "roster".into(),
            title: "Shift tomorrow".into(),
            body: "Morning".into(),
            payload: serde_json::json!({}),
            scheduled_for: Some("2999-01-01 08:00:00".into()),
        };
        enqueue_and_broadcast(&path, &bus, future).expect("enqueue");
        assert!(receiver.try_recv().is_err());
        assert_eq!(deliver_due(&path, &bus).expect("worker"), 0);
        let nurse = SessionUser::test_as(2, "nurse", "Nurse Bilal", Role::Reception, None);
        assert_eq!(unread_count(&path, &nurse).expect("count"), 0);
        std::fs::remove_file(path).ok();
    }
}
