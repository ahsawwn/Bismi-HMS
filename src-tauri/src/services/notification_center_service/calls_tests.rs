use super::*;
use crate::models::user::Role;
use crate::services::events::AppEvent;

fn setup() -> std::path::PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-calls-{unique}.db"));
    db::run_migrations(&path).expect("migrations");
    db::open(&path)
        .expect("open")
        .execute_batch(
            "INSERT INTO users (id, username, display_name, password_hash, role) VALUES \
             (1, 'doc', 'Dr Ayesha', 'hash', 'doctor'), \
             (2, 'desk1', 'Bilal', 'hash', 'reception'), \
             (3, 'desk2', 'Sana', 'hash', 'reception'), \
             (4, 'lab', 'Imran', 'hash', 'lab'), \
             (5, 'gone', 'Former', 'hash', 'reception'); \
             UPDATE users SET active = 0 WHERE id = 5;",
        )
        .expect("users");
    path
}

fn doctor() -> SessionUser {
    SessionUser::test_as(1, "doc", "Dr Ayesha", Role::Doctor, None)
}

fn role_call(role: &str, urgent: bool) -> CallRoleInput {
    CallRoleInput {
        role: role.into(),
        message: "Need help in room 3".into(),
        visit_id: None,
        urgent,
    }
}

fn kinds(receiver: &mut tokio::sync::broadcast::Receiver<AppEvent>) -> Vec<(i64, String)> {
    let mut seen = Vec::new();
    while let Ok(AppEvent::Notification { user_id, kind, .. }) = receiver.try_recv() {
        seen.push((user_id, kind));
    }
    seen
}

#[test]
fn role_call_reaches_every_active_user_of_the_role_once() {
    let path = setup();
    let bus = EventBus::new();
    let mut receiver = bus.subscribe();
    let sent = call_role(&path, &bus, &doctor(), role_call("reception", false)).expect("call");
    assert_eq!(sent.sent, 2);
    assert_eq!(
        kinds(&mut receiver),
        vec![(2, STAFF_CALL_KIND.into()), (3, STAFF_CALL_KIND.into())]
    );
    std::fs::remove_file(path).ok();
}

#[test]
fn emergency_is_urgent_to_everyone_but_the_caller() {
    let path = setup();
    let bus = EventBus::new();
    let mut receiver = bus.subscribe();
    let sent = call_role(&path, &bus, &doctor(), role_call("all", true)).expect("call");
    assert_eq!(sent.sent, 3);
    let seen = kinds(&mut receiver);
    assert!(seen
        .iter()
        .all(|(user, kind)| *user != 1 && kind == STAFF_CALL_URGENT_KIND));
    std::fs::remove_file(path).ok();
}

#[test]
fn urgent_single_call_uses_the_urgent_kind() {
    let path = setup();
    let bus = EventBus::new();
    let input = CallStaffInput {
        target_user_id: 4,
        message: "Sample spilled".into(),
        visit_id: None,
        urgent: true,
    };
    let created = call_staff(&path, &bus, &doctor(), input).expect("call");
    assert_eq!(created.kind, STAFF_CALL_URGENT_KIND);
    assert!(created.title.starts_with("URGENT"));
    assert_eq!(created.payload["urgent"], true);
    std::fs::remove_file(path).ok();
}

#[test]
fn role_calls_count_once_against_the_rate_limit_and_unknown_roles_fail() {
    let path = setup();
    let bus = EventBus::new();
    assert!(call_role(&path, &bus, &doctor(), role_call("matron", false)).is_err());
    for _ in 0..3 {
        call_role(&path, &bus, &doctor(), role_call("reception", false)).expect("call");
    }
    let limited = call_role(&path, &bus, &doctor(), role_call("lab", true));
    assert_eq!(
        limited.err().map(|error| error.code()),
        Some("RATE_LIMITED")
    );
    std::fs::remove_file(path).ok();
}
