use std::time::{SystemTime, UNIX_EPOCH};

use super::notify::{TASK_BROADCAST_KIND, TASK_TAKEN_KIND, TASK_URGENT_KIND};
use super::*;
use crate::models::task::CreateTaskInput;
use crate::services::events::AppEvent;

fn setup() -> std::path::PathBuf {
    let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-tasks-{unique}.db"));
    db::run_migrations(&path).expect("migrations");
    db::open(&path)
        .expect("open")
        .execute_batch(
            "INSERT INTO users (id, username, display_name, password_hash, role) VALUES \
             (1, 'admin', 'Admin', 'hash', 'admin'), \
             (2, 'c1', 'Asif', 'hash', 'cleaner'), \
             (3, 'c2', 'Bano', 'hash', 'cleaner'), \
             (4, 'n1', 'Nadia', 'hash', 'nurse'), \
             (5, 'doc', 'Dr Ayesha', 'hash', 'doctor'), \
             (6, 'c3', 'Gone', 'hash', 'cleaner'); \
             UPDATE users SET active = 0 WHERE id = 6;",
        )
        .expect("users");
    path
}

fn admin() -> SessionUser {
    SessionUser::test_as(1, "admin", "Admin", Role::Admin, None)
}
fn cleaner(id: i64, name: &str) -> SessionUser {
    SessionUser::test_as(id, name, name, Role::Cleaner, None)
}
fn nurse() -> SessionUser {
    SessionUser::test_as(4, "n1", "Nadia", Role::Nurse, None)
}

fn input(target_type: &str, priority: &str) -> CreateTaskInput {
    CreateTaskInput {
        title: "Clean Room 3".into(),
        description: None,
        priority: priority.into(),
        target_type: target_type.into(),
        target_user_id: None,
        target_role: Some("cleaner".into()),
        target_group_id: None,
        target_visit_id: None,
        target_bed_id: None,
        expires_in_minutes: None,
    }
}

fn kinds(receiver: &mut tokio::sync::broadcast::Receiver<AppEvent>) -> Vec<(i64, String)> {
    let mut seen = Vec::new();
    while let Ok(AppEvent::Notification { user_id, kind, .. }) = receiver.try_recv() {
        seen.push((user_id, kind));
    }
    seen
}

fn code(error: AppError) -> &'static str {
    error.code()
}

#[test]
fn role_task_reaches_active_cleaners_and_first_accept_wins() {
    let path = setup();
    let bus = EventBus::new();
    let mut receiver = bus.subscribe();
    let task = create_task(&path, &bus, &admin(), input("role", "normal")).expect("create");
    assert_eq!(task.status, "open");
    assert_eq!(kinds(&mut receiver), vec![(2, TASK_BROADCAST_KIND.into()), (3, TASK_BROADCAST_KIND.into())]);
    assert_eq!(list_my_tasks(&path, &cleaner(3, "Bano")).unwrap().open.len(), 1);
    assert!(list_my_tasks(&path, &nurse()).unwrap().open.is_empty());

    let won = accept_task(&path, &bus, &cleaner(2, "Asif"), task.id).expect("accept");
    assert_eq!((won.status.as_str(), won.assigned_to_user_id), ("assigned", Some(2)));
    let seen = kinds(&mut receiver);
    assert!(seen.contains(&(3, TASK_TAKEN_KIND.into())));
    assert!(!seen.iter().any(|(user, kind)| *user == 2 && kind == TASK_TAKEN_KIND));

    let lost = accept_task(&path, &bus, &cleaner(3, "Bano"), task.id).unwrap_err();
    assert_eq!(code(lost), "TASK_ALREADY_TAKEN");
    assert!(list_my_tasks(&path, &cleaner(3, "Bano")).unwrap().open.is_empty());
    std::fs::remove_file(path).ok();
}

#[test]
fn concurrent_accepts_have_exactly_one_winner() {
    let path = setup();
    let bus = EventBus::new();
    let task = create_task(&path, &bus, &admin(), input("role", "normal")).expect("create");
    let handles: Vec<_> = [(2, "Asif"), (3, "Bano")]
        .into_iter()
        .map(|(id, name)| {
            let (path, bus) = (path.clone(), bus.clone());
            std::thread::spawn(move || accept_task(&path, &bus, &cleaner(id, name), task.id))
        })
        .collect();
    let results: Vec<_> = handles.into_iter().map(|handle| handle.join().unwrap()).collect();
    assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
    let loser = results.into_iter().find_map(Result::err).expect("one loser");
    assert_eq!(code(loser), "TASK_ALREADY_TAKEN");
    std::fs::remove_file(path).ok();
}

#[test]
fn only_eligible_assignee_moves_the_task_forward() {
    let path = setup();
    let bus = EventBus::new();
    let task = create_task(&path, &bus, &admin(), input("role", "normal")).expect("create");
    assert_eq!(code(accept_task(&path, &bus, &nurse(), task.id).unwrap_err()), "TASK_NOT_YOURS");
    accept_task(&path, &bus, &cleaner(2, "Asif"), task.id).expect("accept");
    assert_eq!(code(start_task(&path, &cleaner(3, "Bano"), task.id).unwrap_err()), "TASK_NOT_YOURS");
    assert_eq!(start_task(&path, &cleaner(2, "Asif"), task.id).unwrap().status, "in_progress");
    let done = complete_task(&path, &bus, &cleaner(2, "Asif"), task.id, Some(" Mopped ".into())).unwrap();
    assert_eq!((done.status.as_str(), done.completed_notes.as_deref()), ("completed", Some("Mopped")));
    let detail = get_task(&path, &admin(), task.id).unwrap();
    let events: Vec<_> = detail.events.iter().map(|event| event.event_type.as_str()).collect();
    assert_eq!(events, ["created", "broadcast", "accepted", "started", "completed"]);
    assert_eq!(code(cancel_task(&path, &bus, &admin(), task.id, "x").unwrap_err()), "TASK_NOT_ACTIVE");
    std::fs::remove_file(path).ok();
}

#[test]
fn urgent_tasks_ring_and_broadcast_skips_admins() {
    let path = setup();
    let bus = EventBus::new();
    let mut receiver = bus.subscribe();
    let doctor = SessionUser::test_as(5, "doc", "Dr Ayesha", Role::Doctor, None);
    create_task(&path, &bus, &doctor, input("broadcast", "urgent")).expect("create");
    let users: Vec<i64> = kinds(&mut receiver)
        .into_iter()
        .inspect(|(_, kind)| assert_eq!(kind, TASK_URGENT_KIND))
        .map(|(user, _)| user)
        .collect();
    assert_eq!(users, vec![2, 3, 4]);
    std::fs::remove_file(path).ok();
}

#[test]
fn cancel_reassign_and_expiry_rules() {
    let path = setup();
    let bus = EventBus::new();
    let task = create_task(&path, &bus, &admin(), input("role", "low")).expect("create");
    assert_eq!(code(cancel_task(&path, &bus, &cleaner(2, "Asif"), task.id, "no").unwrap_err()), "FORBIDDEN");
    accept_task(&path, &bus, &cleaner(2, "Asif"), task.id).unwrap();
    assert_eq!(code(reassign_task(&path, &bus, &cleaner(2, "Asif"), task.id, 3).unwrap_err()), "FORBIDDEN");
    let moved = reassign_task(&path, &bus, &admin(), task.id, 3).expect("reassign");
    assert_eq!((moved.status.as_str(), moved.assigned_to_user_id), ("assigned", Some(3)));
    assert_eq!(cancel_task(&path, &bus, &admin(), task.id, "Not needed").unwrap().status, "cancelled");

    let mut expiring = input("role", "normal");
    expiring.expires_in_minutes = Some(5);
    let expiring = create_task(&path, &bus, &admin(), expiring).unwrap();
    db::open(&path)
        .unwrap()
        .execute("UPDATE staff_tasks SET expires_at = datetime('now', '-1 minute') WHERE id = ?1", [expiring.id])
        .unwrap();
    assert_eq!(code(accept_task(&path, &bus, &cleaner(2, "Asif"), expiring.id).unwrap_err()), "TASK_NOT_ACTIVE");
    assert_eq!(worker::expire_overdue_tasks(&path, &bus).unwrap(), 1);
    assert_eq!(get_task(&path, &admin(), expiring.id).unwrap().task.status, "expired");
    std::fs::remove_file(path).ok();
}

#[test]
fn creation_validates_targets() {
    let path = setup();
    let bus = EventBus::new();
    let mut bad_role = input("role", "normal");
    bad_role.target_role = Some("pharmacy".into());
    assert_eq!(code(create_task(&path, &bus, &admin(), bad_role).unwrap_err()), "VALIDATION_ERROR");
    let mut to_user = input("user", "normal");
    to_user.target_user_id = Some(6);
    assert_eq!(code(create_task(&path, &bus, &admin(), to_user).unwrap_err()), "NOT_FOUND");
    let mut group = input("group", "normal");
    group.target_group_id = Some(2); // seeded "All Cleaners"
    assert!(create_task(&path, &bus, &admin(), group).is_ok());
    std::fs::remove_file(path).ok();
}
