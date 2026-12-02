use std::net::{IpAddr, Ipv4Addr};

use super::*;
use crate::models::user::{Role, SessionUser};

fn setup() -> (PathBuf, SessionUser) {
    let path = std::env::temp_dir().join(format!("bismi-push-{}.db", uuid::Uuid::new_v4()));
    db::run_migrations(&path).expect("migrations");
    db::open(&path)
        .expect("open")
        .execute_batch(
            "INSERT INTO users (id, username, display_name, password_hash, role) VALUES \
             (1, 'doc', 'Dr Ayesha', 'hash', 'doctor');",
        )
        .expect("user");
    let user = SessionUser::test_as(1, "doc", "Dr Ayesha", Role::Doctor, None);
    (path, user)
}

fn sign_in(path: &Path, user: &SessionUser) -> String {
    session_service::issue(path, user, IpAddr::V4(Ipv4Addr::LOCALHOST))
        .expect("session")
        .token
}

fn phones(path: &Path) -> Vec<String> {
    push_token_repo::for_user(&db::open(path).expect("open"), 1).expect("tokens")
}

#[test]
fn a_session_has_one_phone_and_a_phone_one_session() {
    let (path, user) = setup();
    let first = sign_in(&path, &user);
    let enabled = register(&path, &first, "phone-a").expect("register");
    assert!(!enabled, "no fcm-key.json beside the test database");
    register(&path, &first, "phone-a").expect("again");
    register(&path, &first, "phone-b").expect("replaced token");
    assert_eq!(phones(&path), vec!["phone-b"]);

    let second = sign_in(&path, &user);
    register(&path, &second, "phone-b").expect("new session");
    assert_eq!(phones(&path), vec!["phone-b"]);
    register(&path, &first, "phone-a").expect("other phone");
    assert_eq!(phones(&path).len(), 2);
    std::fs::remove_file(path).ok();
}

#[test]
fn signing_out_forgets_the_phone() {
    let (path, user) = setup();
    let session = sign_in(&path, &user);
    register(&path, &session, "phone-a").expect("register");
    let connection = db::open(&path).expect("open");
    crate::db::repositories::session_repo::delete(&connection, &session).expect("sign out");
    assert!(phones(&path).is_empty());
    assert!(register(&path, &session, "phone-a").is_err());
    std::fs::remove_file(path).ok();
}

#[test]
fn bad_device_tokens_are_refused() {
    let (path, user) = setup();
    let session = sign_in(&path, &user);
    for token in ["", "has space", "line\nbreak", &"x".repeat(MAX_DEVICE_TOKEN + 1)] {
        assert!(register(&path, &session, token).is_err());
    }
    assert!(phones(&path).is_empty());
    std::fs::remove_file(path).ok();
}

#[test]
fn only_staff_calls_are_pushed() {
    let event = |kind: &str| AppEvent::Notification {
        user_id: 1,
        notification_id: 9,
        title: "t".into(),
        body: "b".into(),
        kind: kind.into(),
    };
    assert_eq!(staff_call(&event("staff_call")), Some((1, 9)));
    assert_eq!(staff_call(&event("roster_assigned")), None);
}
