use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;

fn test_db_path() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    std::env::temp_dir().join(format!("bismi-expense-test-{nanos}.db"))
}

fn sample_input() -> CreateExpense {
    CreateExpense {
        shift_id: None,
        category: "utilities".into(),
        description: "Electricity bill".into(),
        amount_paise: 12_550,
        spent_on: "2026-11-26".into(),
        attributed_to_type: None,
        attributed_to_id: None,
        expense_kind: "general".into(),
    }
}

#[test]
fn create_list_delete_round_trip() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations to run");
    crate::services::shift_service::open_for_test(&path, "accountant");

    let created = create(&path, sample_input(), "accountant").expect("expense to be created");
    assert_eq!(created.amount_paise, 12_550);
    assert_eq!(list(&path).expect("list").len(), 1);

    assert!(delete(&path, created.id, "accountant").expect("expense to be deleted"));
    assert!(list(&path).expect("list after delete").is_empty());
    let connection = db::open(&path).expect("open");
    let count = |event: &str| -> i64 {
        connection
            .query_row(
                "SELECT COUNT(*) FROM audit_log WHERE event_type = ?1 AND actor = 'accountant'",
                [event],
                |row| row.get(0),
            )
            .expect("audit count")
    };
    assert_eq!(count("expense.create"), 1);
    assert_eq!(count("expense.delete"), 1);
    drop(connection);
    std::fs::remove_file(path).ok();
}

#[test]
fn rejects_invalid_category() {
    let path = test_db_path();
    let mut input = sample_input();
    input.category = "unknown".into();
    assert!(create(&path, input, "accountant").is_err());
}

#[test]
fn rejects_invalid_expense_kind() {
    let path = test_db_path();
    let mut input = sample_input();
    input.expense_kind = "invalid_kind".into();
    assert!(create(&path, input, "accountant").is_err());
}

#[test]
fn attributes_and_filters_expenses() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations to run");
    crate::services::shift_service::open_for_test(&path, "accountant");
    db::open(&path)
        .expect("open")
        .execute_batch(
            "INSERT INTO doctors (id, name) VALUES (1, 'Dr Imad');
             INSERT INTO staff (id, name, role) VALUES (1, 'Nurse Sana', 'nurse');",
        )
        .expect("seed people");

    let mut advance = sample_input();
    advance.attributed_to_type = Some("staff".into());
    advance.attributed_to_id = Some(1);
    advance.expense_kind = "salary_advance".into();
    let advance = create(&path, advance, "accountant").expect("staff expense");
    assert_eq!(advance.attributed_to_type.as_deref(), Some("staff"));
    assert_eq!(advance.attributed_to_id, Some(1));

    let mut refund = sample_input();
    refund.attributed_to_type = Some("doctor".into());
    refund.attributed_to_id = Some(1);
    refund.expense_kind = "reimbursement".into();
    let refund = create(&path, refund, "accountant").expect("doctor expense");

    let mut plain = sample_input();
    plain.attributed_to_type = Some("none".into());
    plain.attributed_to_id = Some(9);
    let plain = create(&path, plain, "accountant").expect("plain expense");
    assert_eq!(plain.attributed_to_type, None);
    assert_eq!(plain.attributed_to_id, None);

    let filter = |kind: Option<&str>, id: Option<i64>, expense_kind: Option<&str>| {
        list_filtered(
            &path,
            ExpenseFilter {
                attributed_to_type: kind.map(Into::into),
                attributed_to_id: id,
                expense_kind: expense_kind.map(Into::into),
                ..ExpenseFilter::default()
            },
        )
        .expect("filter")
        .into_iter()
        .map(|expense| expense.id)
        .collect::<Vec<_>>()
    };
    assert_eq!(filter(Some("staff"), Some(1), None), vec![advance.id]);
    assert_eq!(filter(Some("doctor"), Some(1), None), vec![refund.id]);
    assert_eq!(filter(None, None, Some("general")), vec![plain.id]);
    assert_eq!(filter(None, None, None).len(), 3);
    std::fs::remove_file(path).ok();
}

#[test]
fn refuses_unknown_people() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations to run");
    crate::services::shift_service::open_for_test(&path, "accountant");
    let mut input = sample_input();
    input.attributed_to_type = Some("doctor".into());
    input.attributed_to_id = Some(404);
    assert!(create(&path, input, "accountant").is_err());
    let mut input = sample_input();
    input.attributed_to_type = Some("staff".into());
    assert!(create(&path, input, "accountant").is_err());
    std::fs::remove_file(path).ok();
}
