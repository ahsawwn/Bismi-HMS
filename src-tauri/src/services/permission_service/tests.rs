use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::auth::{capabilities_for, permissions::permission_for};
use crate::models::permission::{GrantPermission, RevokeUserGrant, RoleDefaultChange};
use crate::models::role::Capability;
use crate::models::user::Role;

fn test_db() -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let path = std::env::temp_dir().join(format!("bch-perm-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    db::open(&path)
        .expect("open")
        .execute_batch(
            "INSERT INTO users (id, username, display_name, password_hash, role) VALUES
             (1, 'admin', 'Admin', 'x', 'admin'), (2, 'desk', 'Desk', 'x', 'reception'),
             (3, 'doc', 'Doc', 'x', 'doctor'), (4, 'tech', 'Tech', 'x', 'lab'),
             (5, 'desk2', 'Desk Two', 'x', 'reception');",
        )
        .expect("users");
    path
}

fn user(id: i64, role: Role) -> SessionUser {
    SessionUser::test_as(id, "u", "U", role, None)
}

fn code(error: AppError) -> &'static str {
    error.code()
}

/// Every command with a permission, as the dispatcher sees it.
const WIRED: [&str; 37] = [
    "record_payment", "collect_bulk_payments", "void_visit_charge", "reverse_payment",
    "finalize_daily_record", "reopen_daily_record", "match_blood_units", "verify_crossmatch",
    "create_user", "update_user", "deactivate_user", "reset_user_password", "set_setting",
    "set_pdf_engine", "create_template", "update_template", "duplicate_template",
    "delete_template", "set_active_template", "reset_template_to_builtin",
    "import_template_json", "reload_builtin_templates", "grant_permission",
    "revoke_user_grant", "revoke_role_default", "restore_role_default", "backup_database",
    "restore_database", "generate_shift_report", "generate_daily_report", "generate_monthly_report",
    "generate_doctor_performance_report", "generate_expense_report", "generate_day_book_report",
    "generate_payroll_summary_report", "generate_shift_history_report", "update_patient",
];

#[test]
fn seeded_defaults_keep_every_role_able_to_do_what_it_does_today() {
    let path = test_db();
    let connection = db::open(&path).unwrap();
    for command in WIRED {
        let permission = permission_for(command).expect(command);
        assert!(permission_repo::find(&connection, permission).unwrap().is_some(), "{permission} seeded");
        let groups = capabilities_for(command).expect(command);
        for profile in RoleProfile::ALL {
            let reaches = groups.iter().any(|group: &Capability| Capability::allowed_for(profile, *group));
            if reaches {
                let defaults = permission_repo::role_defaults(&connection, profile.as_str()).unwrap();
                assert!(defaults.iter().any(|name| name == permission), "{} lacks {permission} for {command}", profile.as_str());
            }
        }
    }
}

#[test]
fn role_defaults_grants_and_revocations() {
    let path = test_db();
    let desk = user(2, Role::Reception);
    let tech = user(4, Role::Lab);
    let admin = user(1, Role::Admin);
    assert!(has(&path, &desk, "record_payment").unwrap());
    assert!(!has(&path, &tech, "record_payment").unwrap());
    assert_eq!(code(require(&path, &tech, "record_payment").unwrap_err()), "PERMISSION_DENIED");

    let change = |name: &str| RoleDefaultChange { role: Role::Reception, permission_name: name.into(), notes: None };
    revoke_role_default(&path, &admin, change("record_payment")).unwrap();
    assert!(!has(&path, &desk, "record_payment").unwrap());
    assert!(!has(&path, &user(5, Role::Reception), "record_payment").unwrap());

    // A user grant gives it back to one person only.
    let grant_in = GrantPermission { user_id: 2, permission_name: "record_payment".into(), notes: Some("head cashier".into()) };
    grant(&path, &admin, grant_in).unwrap();
    assert!(has(&path, &desk, "record_payment").unwrap());
    assert!(!has(&path, &user(5, Role::Reception), "record_payment").unwrap());
    let mine = for_user(&path, &desk, 2).unwrap();
    assert_eq!(mine.user_grants.len(), 1);
    assert!(mine.effective.contains(&"record_payment".to_owned()));

    revoke_user_grant(&path, &admin, RevokeUserGrant { user_id: 2, permission_name: "record_payment".into(), notes: None }).unwrap();
    assert!(!has(&path, &desk, "record_payment").unwrap());
    restore_role_default(&path, &admin, change("record_payment")).unwrap();
    assert!(has(&path, &desk, "record_payment").unwrap());

    let log = audit(&path, PermissionAuditFilter::default()).unwrap();
    assert_eq!(log.len(), 4);
    assert_eq!(log.iter().filter(|row| row.role.as_deref() == Some("reception")).count(), 2);
    let by_user = audit(&path, PermissionAuditFilter { user_id: Some(2), ..Default::default() }).unwrap();
    assert_eq!(by_user.len(), 2);
}

#[test]
fn admin_is_implicit_and_others_cannot_read_foreign_sets() {
    let path = test_db();
    let admin = user(1, Role::Admin);
    assert!(has(&path, &admin, "anything_at_all").unwrap());
    let to_admin = GrantPermission { user_id: 1, permission_name: "use_chat".into(), notes: None };
    assert_eq!(code(grant(&path, &admin, to_admin).unwrap_err()), "ADMIN_IMPLICIT");
    let admin_role = RoleDefaultChange { role: Role::Admin, permission_name: "use_chat".into(), notes: None };
    assert_eq!(code(revoke_role_default(&path, &admin, admin_role).unwrap_err()), "ADMIN_IMPLICIT");
    assert_eq!(code(for_user(&path, &user(3, Role::Doctor), 2).unwrap_err()), "FORBIDDEN");
    assert!(for_user(&path, &admin, 1).unwrap().is_admin);
    let unknown = GrantPermission { user_id: 3, permission_name: "fly".into(), notes: None };
    assert_eq!(code(grant(&path, &admin, unknown).unwrap_err()), "UNKNOWN_PERMISSION");
    let twice = || GrantPermission { user_id: 3, permission_name: "export_data".into(), notes: None };
    grant(&path, &admin, twice()).unwrap();
    assert_eq!(code(grant(&path, &admin, twice()).unwrap_err()), "PERMISSION_ALREADY_GRANTED");
}

#[test]
fn permission_audit_is_append_only() {
    let path = test_db();
    let admin = user(1, Role::Admin);
    grant(&path, &admin, GrantPermission { user_id: 3, permission_name: "export_data".into(), notes: None }).unwrap();
    let connection = db::open(&path).unwrap();
    assert!(connection.execute("UPDATE permission_audit SET notes = 'x'", []).is_err());
    assert!(connection.execute("DELETE FROM permission_audit", []).is_err());
}
