use rusqlite::{params, Connection};

use super::*;
use crate::db::repositories::{lab_repo, settings_repo};

fn database() -> (std::path::PathBuf, Connection) {
    let path = std::env::temp_dir().join(format!(
        "bismi-lab-history-{}.db",
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()
    ));
    crate::db::run_migrations(&path).expect("migrate");
    let conn = Connection::open(&path).expect("open");
    conn.execute_batch(
        "INSERT INTO patients (id, name, gender, age_years) VALUES
           (1, 'Muhammad Abdullah', 'male', 42), (2, 'Muhammad Abdullah', 'male', 42);
         INSERT INTO shifts (id, shift_type, business_date) VALUES (1, 'morning', '2025-09-01');",
    )
    .expect("seed");
    (path, conn)
}

/// One order with the given results; `status` 'completed' stamps `completed_at`.
fn order(
    conn: &Connection,
    id: i64,
    patient: i64,
    at: &str,
    status: &str,
    results: &[(&str, &str)],
) {
    conn.execute(
        "INSERT INTO visits (id, shift_id, patient_id, patient_name) VALUES (?1, 1, ?2, 'Muhammad Abdullah')",
        params![id, patient],
    )
    .expect("visit");
    let done = (status == "completed").then_some(at);
    conn.execute(
        "INSERT INTO lab_orders (id, visit_id, status, ordered_at, completed_at) VALUES (?1, ?1, ?2, ?3, ?4)",
        params![id, status, at, done],
    )
    .expect("order");
    for (code, value) in results {
        conn.execute(
            "INSERT INTO lab_order_items (lab_order_id, lab_test_id, result_value, completed_at)
             SELECT ?1, id, ?2, ?3 FROM lab_tests WHERE code = ?4",
            params![id, value, at, code],
        )
        .expect(code);
    }
}

fn history(conn: &Connection, id: i64) -> ReportLabHistory {
    let order = lab_repo::find_order(conn, id)
        .expect("read")
        .expect("order");
    history_for(conn, &order, None).expect("history")
}

fn values(history: &ReportLabHistory, code: &str) -> Vec<String> {
    history
        .tests
        .iter()
        .find(|test| test.test_code == code)
        .map(|test| {
            test.prior_results
                .iter()
                .map(|p| p.result_value.clone())
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn priors_are_the_same_patient_and_test_oldest_first() {
    let (path, conn) = database();
    order(
        &conn,
        10,
        1,
        "2019-01-01 09:00:00",
        "completed",
        &[("HGB", "8.0")],
    );
    order(
        &conn,
        11,
        1,
        "2025-09-01 10:00:00",
        "completed",
        &[("HGB", "10.2"), ("NS1", "Negative"), ("BLOOD-GRP", "B+")],
    );
    order(
        &conn,
        12,
        1,
        "2025-10-01 10:00:00",
        "cancelled",
        &[("HGB", "1.0")],
    );
    order(
        &conn,
        13,
        2,
        "2025-10-15 10:00:00",
        "completed",
        &[("HGB", "15.0")],
    );
    order(
        &conn,
        14,
        1,
        "2025-11-15 10:00:00",
        "completed",
        &[("HGB", "9.8")],
    );
    order(
        &conn,
        15,
        1,
        "2025-12-01 10:00:00",
        "completed",
        &[("HGB", "12.4"), ("NS1", "Positive"), ("BLOOD-GRP", "B+")],
    );
    order(
        &conn,
        16,
        1,
        "2025-12-20 10:00:00",
        "completed",
        &[("HGB", "13.0")],
    );

    let report = history(&conn, 15);
    assert!(report.enabled);
    // Not the 2019 result (> 5 years), the cancelled order, the other patient or a later one.
    assert_eq!(values(&report, "HGB"), ["10.2", "9.8"]);
    let hgb = &report
        .tests
        .iter()
        .find(|t| t.test_code == "HGB")
        .expect("hgb")
        .prior_results;
    assert_eq!(hgb[0].order_date, "2025-09-01");
    assert_eq!(hgb[0].numeric_value, Some(10.2));
    assert_eq!(hgb[0].flag.as_deref(), Some("LOW"));
    assert_eq!(values(&report, "NS1"), ["Negative"]);
    assert!(
        values(&report, "BLOOD-GRP").is_empty(),
        "text tests have no trend"
    );

    // A first order has nothing to compare with.
    assert!(history(&conn, 11)
        .tests
        .iter()
        .all(|t| t.test_code != "HGB"));

    settings_repo::set(&conn, "lab.prior_results_count", "1").expect("count");
    assert_eq!(values(&history(&conn, 15), "HGB"), ["9.8"]);
    settings_repo::set(&conn, "lab.show_prior_results", "false").expect("off");
    let off = history(&conn, 15);
    assert!(!off.enabled && off.tests.is_empty());
    std::fs::remove_file(&path).ok();
}

#[test]
fn report_meta_defaults_referred_by_to_self_for_a_walkin_lab_visit() {
    let (path, conn) = database();
    // `order()` inserts a visit with no `doctor_id`, same as a walk-in lab visit.
    order(
        &conn,
        40,
        1,
        "2025-09-01 10:00:00",
        "completed",
        &[("HGB", "13.0")],
    );

    let report = history(&conn, 40);

    assert_eq!(report.meta.referred_by.as_deref(), Some("Self"));
    std::fs::remove_file(&path).ok();
}

#[test]
fn report_meta_carries_the_order_qr() {
    let (path, conn) = database();
    order(
        &conn,
        41,
        1,
        "2025-09-01 10:00:00",
        "completed",
        &[("HGB", "13.0")],
    );

    let report = history(&conn, 41);

    assert!(report.meta.qr_data_uri.starts_with("data:image/png;base64,"));
    // Deterministic from `document_verification::qr`, which is itself the
    // thing that encodes "BISMI-LAB:{id}:{hash}" into the QR image.
    let expected = crate::services::document_verification::qr("BISMI-LAB", 41).expect("qr");
    assert_eq!(report.meta.qr_data_uri, expected);
    std::fs::remove_file(&path).ok();
}

/// Regression test: `delta_flags_for`/`history_for` must find the genuine
/// earlier order, not the order being reported itself. Unlike the
/// `compute_delta_flags` tests below (which pass a synthetic "current" value
/// that is never saved anywhere), this persists the order being reported —
/// completed, with its own numeric result in the database — exactly the
/// state production is always in by the time a report is printed. Before
/// `delta_flags_for` excluded `order.id` from the lookup, that saved order
/// always won its own "most recent completed prior" search (0% change,
/// never significant), silently hiding the real delta against the true
/// earlier order.
#[test]
fn delta_flags_for_the_current_order_finds_the_true_prior_not_itself() {
    let (path, conn) = database();
    // The genuine, earlier prior: a different, completed order.
    order(&conn, 50, 1, "2025-09-01 10:00:00", "completed", &[("HGB", "85")]);
    // The order being reported: also already completed and saved, with its
    // own result in the database — same as every real report print.
    order(&conn, 51, 1, "2025-12-01 10:00:00", "completed", &[("HGB", "120")]);

    let report = history(&conn, 51);

    let flag = report.delta_flags.get("HGB").expect("HGB delta flag present (HGB is tracked by default)");
    assert!(
        flag.significant,
        "a 41% change against the true prior (85) must be significant"
    );
    assert!(
        (flag.percent_change - 41.176).abs() < 0.01,
        "percent_change must be computed against the real prior (85), not the \
         order's own saved value (120, which would give 0%): {}",
        flag.percent_change
    );
    std::fs::remove_file(&path).ok();
}

fn current(code: &str, value: f64) -> std::collections::HashMap<String, f64> {
    std::collections::HashMap::from([(code.to_owned(), value)])
}

/// "Now" as the anchor, for a `compute_delta_flags` call with no real order of its own
/// (the synthetic "current" value is never saved anywhere in these tests).
fn now(conn: &Connection) -> String {
    conn.query_row(
        "SELECT strftime('%Y-%m-%d %H:%M:%S', 'now', 'localtime')",
        [],
        |row| row.get(0),
    )
    .expect("now")
}

/// Regression test: the "most recent prior" lookup must anchor on the order actually being
/// printed/reported, not on "now". Reprinting an OLDER order after a newer one already exists
/// must still find the true, older prior — never the later order's "future" value.
#[test]
fn reprinting_an_older_order_does_not_anchor_on_a_later_order() {
    let (path, conn) = database();
    // The true, older prior.
    order(&conn, 60, 1, "2024-12-01 09:00:00", "completed", &[("HGB", "80")]);
    // The order being (re)printed.
    order(&conn, 61, 1, "2025-01-15 09:00:00", "completed", &[("HGB", "100")]);
    // Completed AFTER the order being reprinted — must never be treated as its prior.
    order(&conn, 62, 1, "2025-03-01 09:00:00", "completed", &[("HGB", "200")]);

    let report = history(&conn, 61);

    let flag = report
        .delta_flags
        .get("HGB")
        .expect("HGB delta flag present (HGB is tracked by default)");
    assert!(
        (flag.percent_change - 25.0).abs() < 0.01,
        "must compare the reprinted order (100) against its true older prior (80, \
         a 25% change), not the later order's value (200, which would give 50%): {}",
        flag.percent_change
    );
    std::fs::remove_file(&path).ok();
}

// `HGB` is in migration 066's default `lab.delta_check_min_tests`
// (`["CREAT","HGB","K"]`), so these tests exercise the real seeded default
// without having to set the setting themselves.

#[test]
fn large_change_on_a_tracked_test_is_significant() {
    let (path, conn) = database();
    order(
        &conn,
        20,
        1,
        "2025-09-01 10:00:00",
        "completed",
        &[("HGB", "85")],
    );

    let anchor = now(&conn);
    let flags = compute_delta_flags(&conn, 1, &["HGB".to_owned()], &current("HGB", 120.0), None, &anchor)
        .expect("flags");

    let flag = flags.get("HGB").expect("flag present");
    assert!(flag.significant);
    assert!((flag.percent_change - 41.176).abs() < 0.01);
    std::fs::remove_file(&path).ok();
}

#[test]
fn small_change_is_not_significant() {
    let (path, conn) = database();
    order(
        &conn,
        21,
        1,
        "2025-09-01 10:00:00",
        "completed",
        &[("HGB", "85")],
    );

    let anchor = now(&conn);
    let flags =
        compute_delta_flags(&conn, 1, &["HGB".to_owned()], &current("HGB", 90.0), None, &anchor).expect("flags");

    let flag = flags.get("HGB").expect("flag present");
    assert!(!flag.significant);
    std::fs::remove_file(&path).ok();
}

#[test]
fn test_with_no_prior_result_is_absent_from_the_map() {
    let (path, conn) = database();

    let anchor = now(&conn);
    let flags = compute_delta_flags(&conn, 1, &["HGB".to_owned()], &current("HGB", 100.0), None, &anchor)
        .expect("flags");

    assert!(flags.is_empty());
    std::fs::remove_file(&path).ok();
}

#[test]
fn respects_the_configured_percent_setting() {
    let (path, conn) = database();
    order(
        &conn,
        22,
        1,
        "2025-09-01 10:00:00",
        "completed",
        &[("HGB", "100")],
    );
    settings_repo::set(&conn, "lab.delta_check_percent", "50").expect("percent");

    // A 30% change no longer clears the raised 50% threshold.
    let anchor = now(&conn);
    let flags = compute_delta_flags(&conn, 1, &["HGB".to_owned()], &current("HGB", 130.0), None, &anchor)
        .expect("flags");

    let flag = flags.get("HGB").expect("flag present");
    assert!(!flag.significant);
    std::fs::remove_file(&path).ok();
}

#[test]
fn only_codes_in_the_configured_min_tests_list_are_checked() {
    let (path, conn) = database();
    // ALT is not in the default lab.delta_check_min_tests ("CREAT","HGB","K"),
    // so a large change on it must be ignored even though the caller asks
    // for it and a qualifying prior result exists.
    order(
        &conn,
        23,
        1,
        "2025-09-01 10:00:00",
        "completed",
        &[("ALT", "85"), ("HGB", "85")],
    );

    let mut requested = std::collections::HashMap::new();
    requested.insert("ALT".to_owned(), 120.0);
    requested.insert("HGB".to_owned(), 120.0);

    let anchor = now(&conn);
    let flags = compute_delta_flags(
        &conn,
        1,
        &["ALT".to_owned(), "HGB".to_owned()],
        &requested,
        None,
        &anchor,
    )
    .expect("flags");

    assert!(
        !flags.contains_key("ALT"),
        "ALT is not in lab.delta_check_min_tests"
    );
    assert!(flags.contains_key("HGB"), "HGB is in lab.delta_check_min_tests");

    // Explicitly configuring ALT in too brings it into scope.
    settings_repo::set(&conn, "lab.delta_check_min_tests", r#"["ALT","HGB","K"]"#)
        .expect("min tests");
    let flags = compute_delta_flags(
        &conn,
        1,
        &["ALT".to_owned(), "HGB".to_owned()],
        &requested,
        None,
        &anchor,
    )
    .expect("flags");
    assert!(flags.contains_key("ALT"));
    assert!(flags.contains_key("HGB"));
    std::fs::remove_file(&path).ok();
}
