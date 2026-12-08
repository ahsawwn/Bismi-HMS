//! The HTTP door applies the permission gate after the role gate.

use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use crate::db::{self, AppState};
use crate::models::role::Capability;
use crate::models::user::{Role, SessionUser};

fn state() -> AppState {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
    let state = AppState {
        db_path: std::env::temp_dir().join(format!("bismi-dispatch-perm-{nanos}.db")),
        session: Arc::new(Mutex::new(None)),
        events: crate::services::events::EventBus::new(),
    };
    db::run_migrations(&state.db_path).expect("migrations");
    db::open(&state.db_path)
        .expect("open")
        .execute_batch(
            "INSERT INTO users (id, username, display_name, password_hash, role) VALUES
             (1, 'admin', 'Admin', 'x', 'admin'), (2, 'desk', 'Desk', 'x', 'reception'),
             (3, 'desk2', 'Desk Two', 'x', 'reception'), (4, 'tech', 'Tech', 'x', 'lab');",
        )
        .expect("users");
    state
}

fn user(id: i64, role: Role) -> SessionUser {
    SessionUser { permissions: Capability::ceiling(role).to_vec(), ..SessionUser::test_as(id, "u", "U", role, None) }
}

fn code(state: &AppState, who: &SessionUser, command: &str, args: Value) -> String {
    match super::call(state, who, crate::services::lan_guard::loopback(), command, args) {
        Ok(_) => "OK".into(),
        Err(error) => error.code,
    }
}

#[test]
fn revoked_role_default_blocks_http_and_a_user_grant_restores_one_person() {
    let state = state();
    let (admin, desk, desk2, tech) =
        (user(1, Role::Admin), user(2, Role::Reception), user(3, Role::Reception), user(4, Role::Lab));
    let pay = json!({ "chargeId": 999, "amountPaise": 100, "method": "cash" });
    // Role gate first: lab never reaches the permission check.
    assert_eq!(code(&state, &tech, "record_payment", pay.clone()), "FORBIDDEN");
    // Reception passes both gates (then fails on the missing charge / shift).
    assert_ne!(code(&state, &desk, "record_payment", pay.clone()), "PERMISSION_DENIED");

    let role_change = json!({ "role": "reception", "permissionName": "record_payment", "notes": "test" });
    assert_eq!(code(&state, &desk, "revoke_role_default", role_change.clone()), "FORBIDDEN");
    assert_eq!(code(&state, &admin, "revoke_role_default", role_change.clone()), "OK");
    assert_eq!(code(&state, &desk, "record_payment", pay.clone()), "PERMISSION_DENIED");
    assert_eq!(code(&state, &desk2, "collect_bulk_payments", json!({})), "PERMISSION_DENIED");

    let grant = json!({ "userId": 2, "permissionName": "record_payment", "notes": "head cashier" });
    assert_eq!(code(&state, &admin, "grant_permission", grant), "OK");
    assert_ne!(code(&state, &desk, "record_payment", pay.clone()), "PERMISSION_DENIED");
    assert_eq!(code(&state, &desk2, "record_payment", pay.clone()), "PERMISSION_DENIED");

    assert_eq!(code(&state, &admin, "restore_role_default", role_change), "OK");
    assert_ne!(code(&state, &desk2, "record_payment", pay), "PERMISSION_DENIED");

    // Reads: own set for anyone, someone else's only for admin.
    assert_eq!(code(&state, &desk, "get_user_permissions", json!({ "userId": 2 })), "OK");
    assert_eq!(code(&state, &desk, "get_user_permissions", json!({ "userId": 1 })), "FORBIDDEN");
    let admin_role = json!({ "role": "admin", "permissionName": "use_chat" });
    assert_eq!(code(&state, &admin, "revoke_role_default", admin_role), "ADMIN_IMPLICIT");
    assert_eq!(code(&state, &admin, "list_permission_audit", json!({ "userId": 2 })), "OK");
}
