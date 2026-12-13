//! Admins browse without a shift, post money to the cashier's running shift,
//! and force pause / resume / close other shifts without an OTP.

use std::path::PathBuf;

use super::*;
use crate::models::expense::CreateExpense;
use crate::models::role::RoleProfile;
use crate::models::shift::{ForceShiftAction, OpenShift, ShiftRangeQuery};
use crate::services::expense_service;

fn test_db() -> PathBuf {
    let path = std::env::temp_dir().join(format!("bismi-oversight-{}.db", uuid::Uuid::new_v4()));
    db::run_migrations(&path).expect("migrations");
    path
}

fn expense() -> CreateExpense {
    CreateExpense {
        shift_id: None,
        category: "utilities".into(),
        description: "Gas cylinder".into(),
        amount_paise: 5_000,
        spent_on: "2026-12-02".into(),
        ..Default::default()
    }
}

fn person(path: &Path, username: &str, role: RoleProfile, db_role: &str) -> SessionUser {
    let connection = db::open(path).expect("open");
    let id = tests::ensure_user(&connection, username);
    connection
        .execute("UPDATE users SET role = ?2 WHERE id = ?1", rusqlite::params![id, db_role])
        .expect("role");
    SessionUser::test_as(id, username, username, role, None)
}

fn open_for(path: &Path, username: &str) -> Shift {
    open(
        path,
        OpenShift {
            shift_type: "morning".into(),
            business_date: "2026-12-02".into(),
            opened_by: Some(username.into()),
            opening_cash_paise: 0,
        },
    )
    .expect("open")
}

fn force(shift_id: i64) -> ForceShiftAction {
    ForceShiftAction { shift_id, admin_reason: "Left without closing".into() }
}

#[test]
fn admin_money_needs_a_running_shift_somewhere_and_posts_to_the_cashier() {
    let path = test_db();
    let admin = person(&path, "boss", RoleProfile::Admin, "admin");
    person(&path, "recep", RoleProfile::Reception, "reception");

    let blocked = expense_service::create(&path, expense(), "boss").expect_err("nobody on duty");
    assert_eq!(blocked.code(), "NO_ACTIVE_SHIFT");
    assert!(cashier_for(&path, &admin).expect("cashier").is_none());

    let shift = open_for(&path, "recep");
    expense_service::create(&path, expense(), "boss").expect("cashier's drawer");
    let session = shift_session_repo::cashier_session(&db::open(&path).expect("open")).expect("q");
    assert_eq!(session.map(|s| s.shift_id), Some(shift.id));
    let cashier = cashier_for(&path, &admin).expect("cashier").expect("on duty");
    assert_eq!((cashier.shift_id, cashier.own, cashier.username.as_str()), (shift.id, false, "recep"));

    // A force-paused cashier blocks the admin too, and the owner learns who paused it.
    force_pause_shift(&path, force(shift.id), &admin).expect("force pause");
    let paused = expense_service::create(&path, expense(), "recep").expect_err("paused");
    assert_eq!(paused.code(), "SHIFT_PAUSED");
    assert!(paused.to_string().contains("paused by admin boss"));
    let blocked = expense_service::create(&path, expense(), "boss").expect_err("nobody running");
    assert_eq!(blocked.code(), "NO_ACTIVE_SHIFT");

    force_resume_shift(&path, force(shift.id), &admin).expect("force resume");
    assert_eq!(list_active_shifts(&path, &admin).expect("active")[0].status, "open");
    std::fs::remove_file(path).ok();
}

#[test]
fn force_close_needs_no_otp_and_is_admin_only() {
    let path = test_db();
    let admin = person(&path, "boss", RoleProfile::Admin, "admin");
    let recep = person(&path, "recep", RoleProfile::Reception, "reception");
    let shift = open_for(&path, "recep");

    let refused = force_close_shift(&path, force(shift.id), &recep).expect_err("not admin");
    assert_eq!(refused.code(), "FORBIDDEN");
    let empty = ForceShiftAction { shift_id: shift.id, admin_reason: " ".into() };
    assert!(force_close_shift(&path, empty, &admin).is_err());

    let closed = force_close_shift(&path, force(shift.id), &admin).expect("force close");
    assert_eq!(closed.close_reason.as_deref(), Some("forced"));
    assert_eq!(closed.closing_cash_actual_paise, None);
    assert!(closed.notes.as_deref().unwrap_or("").contains("Force closed by admin boss"));
    assert!(list_active_shifts(&path, &admin).expect("active").is_empty());

    let range = ShiftRangeQuery { from_date: "2026-12-02".into(), to_date: "2026-12-02".into(), user_id: None };
    let rows = list_shifts_range(&path, range, &admin).expect("history");
    assert_eq!((rows.len(), rows[0].role.as_deref()), (1, Some("reception")));
    std::fs::remove_file(path).ok();
}
