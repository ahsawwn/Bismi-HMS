use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::models::chat::CreateChatGroupInput;
use crate::models::user::Role;

fn setup() -> std::path::PathBuf {
    let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-chat-{unique}.db"));
    db::run_migrations(&path).expect("migrations");
    db::open(&path)
        .expect("open")
        .execute_batch(
            "INSERT INTO users (id, username, display_name, password_hash, role) VALUES \
             (1, 'admin', 'Admin', 'hash', 'admin'), \
             (2, 'n1', 'Nadia', 'hash', 'nurse'), \
             (3, 'n2', 'Rabia', 'hash', 'nurse'), \
             (4, 'doc', 'Dr Ayesha', 'hash', 'doctor'), \
             (5, 'c1', 'Asif', 'hash', 'cleaner'), \
             (6, 'n3', 'Gone', 'hash', 'nurse'); \
             UPDATE users SET active = 0 WHERE id = 6;",
        )
        .expect("users");
    path
}

fn admin() -> SessionUser {
    SessionUser::test_as(1, "admin", "Admin", Role::Admin, None)
}
fn nurse(id: i64) -> SessionUser {
    SessionUser::test_as(id, "n", if id == 2 { "Nadia" } else { "Rabia" }, Role::Nurse, None)
}
fn doctor() -> SessionUser {
    SessionUser::test_as(4, "doc", "Dr Ayesha", Role::Doctor, Some(1))
}
fn cleaner() -> SessionUser {
    SessionUser::test_as(5, "c1", "Asif", Role::Cleaner, None)
}

fn group_named(path: &Path, actor: &SessionUser, name: &str) -> i64 {
    list_my_groups(path, actor).expect("groups").into_iter().find(|g| g.name == name).expect(name).id
}

fn custom(name: &str, members: Vec<i64>) -> CreateChatGroupInput {
    CreateChatGroupInput {
        name: name.into(),
        description: None,
        group_type: None,
        role: None,
        ward_id: None,
        member_ids: members,
    }
}

#[test]
fn role_groups_follow_the_role() {
    let path = setup();
    let names: Vec<String> = list_my_groups(&path, &nurse(2)).unwrap().into_iter().map(|g| g.name).collect();
    assert_eq!(names, vec!["All Nurses"]);
    let doctor_groups: Vec<String> = list_my_groups(&path, &doctor()).unwrap().into_iter().map(|g| g.name).collect();
    assert_eq!(doctor_groups, vec!["All Doctors"]);
    let nurses = group_named(&path, &nurse(2), "All Nurses");
    // The inactive nurse is not a member.
    assert_eq!(list_members(&path, &nurse(2), nurses).unwrap().len(), 2);
    assert!(list_my_groups(&path, &admin()).unwrap().iter().any(|g| g.name == "All Admins"));
}

#[test]
fn send_reaches_other_members_only_and_counts_unread() {
    let path = setup();
    let events = EventBus::new();
    let mut receiver = events.subscribe();
    let nurses = group_named(&path, &nurse(2), "All Nurses");
    let sent = send_message(&path, &events, &nurse(2), nurses, "  Bed 4 needs fluids  ", None).unwrap();
    assert_eq!(sent.body, "Bed 4 needs fluids");
    let mut targets = Vec::new();
    while let Ok(AppEvent::ChatMessage { user_id, sender_name, .. }) = receiver.try_recv() {
        assert_eq!(sender_name, "Nadia");
        targets.push(user_id);
    }
    assert_eq!(targets, vec![3]);
    assert_eq!(unread_counts(&path, &nurse(3)).unwrap()[0].unread_count, 1);
    assert_eq!(unread_counts(&path, &nurse(2)).unwrap()[0].unread_count, 0);
    mark_read(&path, &nurse(3), nurses, sent.id).unwrap();
    assert_eq!(unread_counts(&path, &nurse(3)).unwrap()[0].unread_count, 0);
}

#[test]
fn outsiders_cannot_read_or_send() {
    let path = setup();
    let events = EventBus::new();
    let nurses = group_named(&path, &nurse(2), "All Nurses");
    let refused = send_message(&path, &events, &cleaner(), nurses, "hi", None).unwrap_err();
    assert_eq!(refused.code(), "CHAT_NOT_MEMBER");
    assert_eq!(list_messages(&path, &doctor(), nurses, None, None).unwrap_err().code(), "CHAT_NOT_MEMBER");
}

#[test]
fn only_the_sender_edits_and_deletes() {
    let path = setup();
    let events = EventBus::new();
    let nurses = group_named(&path, &nurse(2), "All Nurses");
    let sent = send_message(&path, &events, &nurse(2), nurses, "hello", None).unwrap();
    assert_eq!(edit_message(&path, &events, &nurse(3), sent.id, "x").unwrap_err().code(), "CHAT_NOT_SENDER");
    assert_eq!(delete_message(&path, &events, &nurse(3), sent.id).unwrap_err().code(), "CHAT_NOT_SENDER");
    let edited = edit_message(&path, &events, &nurse(2), sent.id, "hello all").unwrap();
    assert!(edited.edited_at.is_some());
    let reply = send_message(&path, &events, &nurse(3), nurses, "on it", Some(sent.id)).unwrap();
    assert_eq!(reply.reply_to_body.as_deref(), Some("hello all"));
    let deleted = delete_message(&path, &events, &nurse(2), sent.id).unwrap();
    assert!(deleted.deleted_at.is_some());
    assert_eq!(deleted.body, "");
    let page = list_messages(&path, &nurse(3), nurses, None, None).unwrap();
    assert!(page.messages[1].reply_to_deleted);
    assert_eq!(edit_message(&path, &events, &nurse(2), sent.id, "again").unwrap_err().code(), "CHAT_MESSAGE_DELETED");
}

#[test]
fn edit_and_delete_windows_are_enforced_by_service_and_trigger() {
    let path = setup();
    let events = EventBus::new();
    let nurses = group_named(&path, &nurse(2), "All Nurses");
    let sent = send_message(&path, &events, &nurse(2), nurses, "old", None).unwrap();
    let connection = db::open(&path).unwrap();
    // Backdate by rebuilding the trigger-protected stamp the way only a
    // migration could: drop the trigger, move the time, restore it.
    connection
        .execute_batch(&format!(
            "DROP TRIGGER chat_messages_fixed; \
             UPDATE chat_messages SET created_at = datetime('now', '-20 minutes') WHERE id = {}; \
             CREATE TRIGGER chat_messages_fixed BEFORE UPDATE OF group_id, sender_id, reply_to_id, created_at \
               ON chat_messages BEGIN SELECT RAISE(ABORT, 'fixed'); END;",
            sent.id
        ))
        .unwrap();
    assert_eq!(edit_message(&path, &events, &nurse(2), sent.id, "new").unwrap_err().code(), "CHAT_EDIT_WINDOW");
    assert_eq!(delete_message(&path, &events, &nurse(2), sent.id).unwrap_err().code(), "CHAT_DELETE_WINDOW");
    assert!(connection.execute("UPDATE chat_messages SET body = 'forged' WHERE id = ?1", [sent.id]).is_err());
    assert!(connection.execute("UPDATE chat_messages SET deleted_at = datetime('now') WHERE id = ?1", [sent.id]).is_err());
    assert!(connection.execute("DELETE FROM chat_messages WHERE id = ?1", [sent.id]).is_err());
}

#[test]
fn custom_groups_and_membership_management() {
    let path = setup();
    let events = EventBus::new();
    let group = create_custom_group(&path, &admin(), custom("Night Shift", vec![2, 3, 4])).unwrap();
    assert_eq!(group.member_count, 4); // + the creator
    for user in [nurse(2), nurse(3), doctor()] {
        assert!(list_my_groups(&path, &user).unwrap().iter().any(|g| g.id == group.id));
    }
    assert_eq!(create_custom_group(&path, &nurse(2), custom("night shift", vec![])).unwrap_err().code(), "CHAT_GROUP_NAME_TAKEN");
    let mut role_group = custom("Pharmacy", vec![]);
    role_group.group_type = Some("role".into());
    role_group.role = Some("pharmacy".into());
    assert_eq!(create_custom_group(&path, &nurse(2), role_group).unwrap_err().code(), "FORBIDDEN");
    // A nurse's own group: she manages it, others cannot.
    let mine = create_custom_group(&path, &nurse(2), custom("Ward B", vec![3])).unwrap();
    assert!(mine.can_manage);
    assert_eq!(add_member(&path, &nurse(3), mine.id, 5).unwrap_err().code(), "FORBIDDEN");
    add_member(&path, &nurse(2), mine.id, 5).unwrap();
    send_message(&path, &events, &cleaner(), mine.id, "joined", None).unwrap();
    remove_member(&path, &nurse(2), mine.id, 5).unwrap();
    assert_eq!(send_message(&path, &events, &cleaner(), mine.id, "x", None).unwrap_err().code(), "CHAT_NOT_MEMBER");
    let nurses = group_named(&path, &nurse(2), "All Nurses");
    assert_eq!(add_member(&path, &admin(), nurses, 5).unwrap_err().code(), "CHAT_ROLE_GROUP");
}

#[test]
fn pages_load_older_messages() {
    let path = setup();
    let events = EventBus::new();
    let nurses = group_named(&path, &nurse(2), "All Nurses");
    for index in 0..60 {
        send_message(&path, &events, &nurse(2), nurses, &format!("m{index}"), None).unwrap();
    }
    let first = list_messages(&path, &nurse(3), nurses, None, None).unwrap();
    assert_eq!(first.messages.len(), 50);
    assert!(first.has_more);
    assert_eq!(first.messages.last().unwrap().body, "m59");
    let older = list_messages(&path, &nurse(3), nurses, Some(first.messages[0].id), None).unwrap();
    assert_eq!(older.messages.len(), 10);
    assert!(!older.has_more);
    assert_eq!(older.messages[0].body, "m0");
}

#[test]
fn previews_are_flat_and_short() {
    assert_eq!(preview("a\n  b"), "a b");
    assert_eq!(preview(&"x".repeat(200)).chars().count(), 80);
}
