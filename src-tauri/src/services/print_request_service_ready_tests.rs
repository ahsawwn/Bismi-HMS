//! Which finished consults show under "Prescriptions ready".

use rusqlite::params;

use super::{ask, seed_visit, test_db_path};
use crate::db;
use crate::db::repositories::print_ready_repo::list_ready_prescriptions;

/// The seeded shift's business date is 2026-11-26.
const SINCE: &str = "2026-11-01";

fn run(path: &std::path::Path, sql: &str, visit_id: i64) {
    db::open(path)
        .expect("connection")
        .execute(sql, params![visit_id])
        .expect(sql);
}

fn prescribe(path: &std::path::Path, visit_id: i64) {
    run(
        path,
        "INSERT INTO prescriptions (visit_id, diagnosis) VALUES (?1, 'Flu')",
        visit_id,
    );
}

fn finish_consult(path: &std::path::Path, visit_id: i64) {
    db::open(path)
        .expect("connection")
        .execute("INSERT INTO doctors (name) VALUES ('Dr Test')", [])
        .expect("doctor");
    run(
        path,
        "INSERT INTO consultations (visit_id, doctor_id, completed_at)
         VALUES (?1, (SELECT MAX(id) FROM doctors), datetime('now'))",
        visit_id,
    );
}

fn order_lab(path: &std::path::Path, visit_id: i64, status: &str) {
    let sql = format!("INSERT INTO lab_orders (visit_id, status) VALUES (?1, '{status}')");
    run(path, &sql, visit_id);
}

fn ready(path: &std::path::Path) -> Vec<i64> {
    let conn = db::open(path).expect("connection");
    list_ready_prescriptions(&conn, SINCE)
        .expect("ready")
        .into_iter()
        .map(|row| row.visit_id)
        .collect()
}

#[test]
fn prescription_only_consult_is_ready() {
    let path = test_db_path();
    let visit = seed_visit(&path);
    prescribe(&path, visit);
    finish_consult(&path, visit);
    assert_eq!(ready(&path), vec![visit]);
}

#[test]
fn unfinished_consult_is_not_ready() {
    let path = test_db_path();
    let visit = seed_visit(&path);
    prescribe(&path, visit);
    assert!(ready(&path).is_empty());
}

#[test]
fn pending_labs_hold_the_prescription_until_done() {
    let path = test_db_path();
    let visit = seed_visit(&path);
    prescribe(&path, visit);
    finish_consult(&path, visit);
    order_lab(&path, visit, "ordered");
    order_lab(&path, visit, "cancelled");
    assert!(ready(&path).is_empty());
    run(
        &path,
        "UPDATE lab_orders SET status = 'in_progress' WHERE visit_id = ?1 AND status = 'ordered'",
        visit,
    );
    assert!(ready(&path).is_empty());
    run(
        &path,
        "UPDATE lab_orders SET status = 'completed' WHERE visit_id = ?1 AND status = 'in_progress'",
        visit,
    );
    assert_eq!(ready(&path), vec![visit]);
}

#[test]
fn no_prescription_means_nothing_to_print() {
    let path = test_db_path();
    let visit = seed_visit(&path);
    finish_consult(&path, visit);
    assert!(ready(&path).is_empty());
}

#[test]
fn requesting_the_print_takes_it_off_the_list() {
    let path = test_db_path();
    let visit = seed_visit(&path);
    prescribe(&path, visit);
    finish_consult(&path, visit);
    let request = ask(&path, visit, "prescription");
    assert_eq!(request.status, "approved");
    assert!(ready(&path).is_empty());
}

#[test]
fn old_visits_drop_off() {
    let path = test_db_path();
    let visit = seed_visit(&path);
    prescribe(&path, visit);
    finish_consult(&path, visit);
    let conn = db::open(&path).expect("connection");
    assert!(list_ready_prescriptions(&conn, "2026-11-27")
        .expect("ready")
        .is_empty());
}
