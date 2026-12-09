use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::models::user::SetupAdmin;

fn fresh_db() -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-seed-test-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    auth_service::setup_admin(
        &path,
        SetupAdmin {
            username: "test_data_admin".into(),
            full_name: "Test Data Admin".into(),
            password: "test-data-pass1".into(),
        },
        crate::services::lan_guard::loopback(),
    )
    .expect("admin");
    path
}

fn count(connection: &Connection, sql: &str) -> i64 {
    connection.query_row(sql, [], |row| row.get(0)).expect(sql)
}

#[test]
fn seeds_once_and_refuses_a_second_run() {
    let path = fresh_db();
    assert!(status(&path).expect("status").can_load);

    let summary = seed_bismi_defaults(&path, "test_data_admin").expect("seed");
    assert_eq!(summary.staff_created.len() + summary.doctors_created.len(), data::STAFF.len() + data::DOCTORS.len());
    assert_eq!(summary.total_beds, data::WARDS.iter().map(|ward| ward.beds).sum::<usize>());

    let connection = db::open(&path).expect("open");
    assert_eq!(count(&connection, "SELECT COUNT(*) FROM users WHERE must_change_password = 1"), 10);
    assert_eq!(count(&connection, "SELECT COUNT(*) FROM users WHERE must_change_password = 0"), 1);
    assert_eq!(count(&connection, "SELECT COUNT(DISTINCT password_hash) FROM users"), 11, "one salt per user");
    assert_eq!(count(&connection, "SELECT COUNT(*) FROM users u JOIN staff s ON s.id = u.staff_id \
        WHERE u.role = 'nurse' AND s.assigned_ward_id IS NULL"), 0);
    assert_eq!(count(&connection, "SELECT COUNT(*) FROM staff WHERE monthly_salary_paise <> 0 OR phone IS NOT NULL"), 0);
    assert_eq!(count(&connection, "SELECT COUNT(*) FROM shifts"), 0);
    assert_eq!(count(&connection, "SELECT COUNT(*) FROM audit_log WHERE event_type = 'seed.loaded'"), 1);

    let after = status(&path).expect("status");
    assert!(after.loaded && !after.can_load && after.loaded_at.is_some());
    let again = seed_bismi_defaults(&path, "test_data_admin").expect_err("second run");
    assert_eq!(again.code(), "SEED_REFUSED");
    std::fs::remove_file(path).ok();
}

#[test]
fn refuses_when_any_record_exists() {
    let path = fresh_db();
    db::open(&path)
        .expect("open")
        .execute("INSERT INTO doctors (name) VALUES ('test_data_doctor')", [])
        .expect("doctor");
    let error = seed_bismi_defaults(&path, "test_data_admin").expect_err("refused");
    assert_eq!(error.code(), "SEED_REFUSED");
    let connection = db::open(&path).expect("open");
    assert_eq!(count(&connection, "SELECT COUNT(*) FROM users"), 1);
    assert_eq!(count(&connection, "SELECT COUNT(*) FROM wards"), 0);
    std::fs::remove_file(path).ok();
}
