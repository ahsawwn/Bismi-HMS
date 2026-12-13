//! Money and stock actions need the actor's running session; reads never do.

use std::path::PathBuf;

use super::*;
use crate::models::expense::CreateExpense;
use crate::models::income::CreateIncome;
use crate::models::role::RoleProfile;
use crate::models::shift::{OpenShift, PauseShift, ResumeShift};
use crate::services::{expense_service, income_service};

fn test_db() -> PathBuf {
    let path = std::env::temp_dir().join(format!("bismi-gate-{}.db", uuid::Uuid::new_v4()));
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

fn income() -> CreateIncome {
    CreateIncome {
        source: "Donation".into(),
        description: "Box".into(),
        amount_paise: 1_000,
        payment_method: "cash".into(),
        received_on: "2026-12-02".into(),
    }
}

#[test]
fn writes_need_a_running_session_and_reads_never_do() {
    let path = test_db();
    let id = tests::ensure_user(&db::open(&path).expect("open"), "recep");
    let recep = SessionUser::test_as(id, "recep", "Recep", RoleProfile::Reception, None);
    tests::ensure_user(&db::open(&path).expect("open"), "idle");

    // No shift at all.
    let blocked = expense_service::create(&path, expense(), "recep").expect_err("no shift");
    assert_eq!(blocked.code(), "NO_ACTIVE_SHIFT");

    let shift = open(
        &path,
        OpenShift {
            shift_type: "morning".into(),
            business_date: "2026-12-02".into(),
            opened_by: Some("recep".into()),
            opening_cash_paise: 0,
        },
    )
    .expect("open");
    expense_service::create(&path, expense(), "recep").expect("active session writes");
    // Someone else's shift does not cover a user without one.
    let other = income_service::create(&path, income(), "idle").expect_err("not their shift");
    assert_eq!(other.code(), "NO_ACTIVE_SHIFT");

    let pause = PauseShift { shift_id: shift.id, reason: "break".into(), notes: None };
    pause_shift(&path, pause, &recep).expect("pause");
    let paused = expense_service::create(&path, expense(), "recep").expect_err("paused");
    assert_eq!(paused.code(), "SHIFT_PAUSED");
    let paused = income_service::create(&path, income(), "recep").expect_err("paused");
    assert_eq!(paused.code(), "SHIFT_PAUSED");
    assert_eq!(expense_service::list(&path).expect("reads work while paused").len(), 1);
    assert!(get_shift_state(&path, shift.id, &recep).expect("state").sessions.len() == 1);

    resume_shift(&path, ResumeShift { shift_id: shift.id }, &recep).expect("resume");
    income_service::create(&path, income(), "recep").expect("resumed writes");
    let state = get_shift_state(&path, shift.id, &recep).expect("state");
    assert!(state.is_active);
    assert_eq!((state.sessions.len(), state.pause_count), (2, 1));
    std::fs::remove_file(path).ok();
}
