use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::{review, reviewed_for};
use crate::db;

fn fresh_db() -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-interpretations-test-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    path
}

/// The HGB test seeded by migration 010/053 so we have a `lab_test_id` with
/// interpretation rows to query against.
fn hgb_test_id(connection: &rusqlite::Connection) -> i64 {
    connection
        .query_row("SELECT id FROM lab_tests WHERE code = 'HGB'", [], |row| row.get(0))
        .expect("HGB test seeded")
}

fn insert_doctor(connection: &rusqlite::Connection, name: &str) -> i64 {
    connection
        .execute("INSERT INTO doctors (name) VALUES (?1)", rusqlite::params![name])
        .expect("insert doctor");
    connection.last_insert_rowid()
}

#[test]
fn unreviewed_interpretation_is_excluded_from_reviewed_for() {
    let path = fresh_db();
    let connection = db::open(&path).expect("open");
    let test_id = hgb_test_id(&connection);

    // The raw 053 seed rows ship with reviewed_at NULL, so none should
    // appear for this test id yet.
    let rows = reviewed_for(&connection, &[test_id]).expect("reviewed_for");
    assert!(
        rows.is_empty(),
        "unreviewed interpretations must never be returned: {rows:?}"
    );

    drop(connection);
    std::fs::remove_file(path).ok();
}

#[test]
fn review_then_reviewed_for_includes_it() {
    let path = fresh_db();
    let connection = db::open(&path).expect("open");
    let test_id = hgb_test_id(&connection);
    let doctor_id = insert_doctor(&connection, "Dr. Medical Director");

    let interpretation_id: i64 = connection
        .query_row(
            "SELECT id FROM lab_test_interpretations WHERE lab_test_id = ?1 AND flag = 'low'",
            rusqlite::params![test_id],
            |row| row.get(0),
        )
        .expect("HGB low interpretation seeded");

    review(&connection, interpretation_id, doctor_id, "admin_tester").expect("review");

    let rows = reviewed_for(&connection, &[test_id]).expect("reviewed_for");
    assert!(
        rows.iter().any(|row| row.id == interpretation_id
            && row.reviewed_at.is_some()
            && row.reviewed_by_doctor_id == Some(doctor_id)),
        "reviewed row must be returned once reviewed: {rows:?}"
    );

    let audited: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM audit_log WHERE event_type = 'lab.interpretation.review' \
             AND entity_id = ?1 AND actor = 'admin_tester'",
            rusqlite::params![interpretation_id.to_string()],
            |row| row.get(0),
        )
        .expect("audit count");
    assert_eq!(
        audited, 1,
        "review must write exactly one audit row, with the real caller as actor"
    );

    drop(connection);
    std::fs::remove_file(path).ok();
}
