use std::path::PathBuf;

use rusqlite::{params, Connection};

use super::MIGRATIONS;
use crate::db;
use crate::db::repositories::{daily_record_repo, payment_repo, shift_repo};

const PAYMENTS_INDEX: usize = 30;
const DAYS: [&str; 3] = ["2026-11-26", "2026-11-27", "2026-11-28"];

/// What the previous release computed, kept here word for word.
const LEGACY_INCOME: &str = "SELECT COALESCE(SUM(c.amount_paise), 0) FROM visit_charges c \
     JOIN visits v ON v.id = c.visit_id JOIN shifts s ON s.id = v.shift_id \
     WHERE s.business_date = ?1 AND v.status != 'cancelled' AND c.voided_at IS NULL \
       AND c.paid_method IN ('cash', 'card', 'online')";
const LEGACY_CASH: &str = "SELECT s.opening_cash_paise + COALESCE((SELECT SUM(c.amount_paise) \
       FROM visit_charges c JOIN visits v ON v.id = c.visit_id \
       WHERE v.shift_id = s.id AND c.paid_method = 'cash' AND v.status != 'cancelled' \
         AND c.voided_at IS NULL), 0) \
     - COALESCE((SELECT SUM(amount_paise) FROM expenses WHERE shift_id = s.id), 0) \
     FROM shifts s WHERE s.id = ?1";

/// Visit, amount, paid_method, voided_at, created_at.
type LegacyCharge = (i64, i64, Option<&'static str>, Option<&'static str>, &'static str);

/// A database as the previous release left it, with every odd kind of charge.
fn legacy_database() -> PathBuf {
    let path = std::env::temp_dir().join(format!("bismi-pay-{}.db", uuid::Uuid::new_v4()));
    let connection = Connection::open(&path).expect("open");
    for (index, sql) in MIGRATIONS.iter().enumerate().take(PAYMENTS_INDEX) {
        connection.execute_batch(sql).expect("legacy migration");
        connection
            .pragma_update(None, "user_version", (index + 1) as u32)
            .expect("version");
    }
    connection
        .execute_batch(
            "INSERT INTO shifts (id, shift_type, business_date, opening_cash_paise, opened_at, \
                                 closed_at) VALUES \
               (1, 'morning', '2026-11-26', 10000, '2026-11-26 03:00:00', '2026-11-26 10:00:00'), \
               (2, 'night', '2026-11-27', 5000, '2026-11-27 15:00:00', '2026-11-28 02:00:00'), \
               (3, 'morning', '2026-11-28', 0, '2026-11-28 03:00:00', NULL); \
             INSERT INTO expenses (category, description, amount_paise, spent_on, shift_id) \
               VALUES ('supplies', 'Gloves', 1500, '2026-11-26', 1); \
             INSERT INTO visits (id, shift_id, patient_name, status) VALUES \
               (1, 1, 'A', 'completed'), (2, 1, 'B', 'cancelled'), (3, 2, 'C', 'completed'), \
               (4, 3, 'D', 'open'); \
             INSERT INTO daily_records (business_date, opening_balance_paise, \
               total_income_paise, closing_balance_paise, status) \
               VALUES ('2026-11-26', 10000, 777, 10777, 'finalized');",
        )
        .expect("legacy rows");
    let charges: [LegacyCharge; 11] = [
        (1, 50_000, Some("cash"), None, "2026-11-26 04:00:00"),
        (1, 30_000, Some("card"), None, "2026-11-26 04:05:00"),
        (1, 20_000, Some("online"), None, "2026-11-26 04:10:00"),
        (1, 15_000, Some("unpaid"), None, "2026-11-26 04:15:00"),
        (1, 9_000, None, None, "2026-11-26 04:20:00"),
        // Free consultation, marked paid.
        (1, 0, Some("cash"), None, "2026-11-26 04:25:00"),
        // Paid, then voided; paid on a visit that was then cancelled.
        (1, 4_000, Some("cash"), Some("2026-11-26 05:00:00"), "2026-11-26 04:30:00"),
        (2, 6_000, Some("cash"), None, "2026-11-26 04:35:00"),
        // Night shift: after midnight UTC, still the 27th's money.
        (3, 70_000, Some("cash"), None, "2026-11-28 01:00:00"),
        (4, 12_345, Some("card"), None, "2026-11-28 04:00:00"),
        (4, 500, Some("unpaid"), None, "2026-11-28 04:00:00"),
    ];
    for (visit, amount, method, voided, created) in charges {
        connection
            .execute(
                "INSERT INTO visit_charges (visit_id, category, description, amount_paise, \
                 paid_method, voided_at, created_at) VALUES (?1, 'other', 'x', ?2, ?3, ?4, ?5)",
                params![visit, amount, method, voided, created],
            )
            .expect("charge");
    }
    path
}

fn number(connection: &Connection, sql: &str) -> i64 {
    connection.query_row(sql, [], |row| row.get(0)).expect(sql)
}

fn legacy_totals(connection: &Connection) -> (Vec<i64>, Vec<i64>) {
    let income = DAYS
        .iter()
        .map(|day| connection.query_row(LEGACY_INCOME, [day], |row| row.get(0)))
        .collect::<Result<_, _>>()
        .expect("income");
    let cash = (1..=3)
        .map(|shift| connection.query_row(LEGACY_CASH, [shift], |row| row.get(0)))
        .collect::<Result<_, _>>()
        .expect("cash");
    (income, cash)
}

#[test]
fn backfill_gives_every_paid_charge_a_payment_and_keeps_every_total() {
    let path = legacy_database();
    let before = legacy_totals(&Connection::open(&path).expect("open"));
    assert_eq!(before.0, vec![100_000, 70_000, 12_345]);
    assert_eq!(before.1, vec![58_500, 75_000, 0]);

    db::run_migrations(&path).expect("migrate");
    let connection = db::open(&path).expect("open");
    let income: Vec<i64> = DAYS
        .iter()
        .map(|day| daily_record_repo::charge_income_total(&connection, day).expect("income"))
        .collect();
    let cash: Vec<i64> = (1..=3)
        .map(|shift| shift_repo::expected_cash(&connection, shift).expect("cash"))
        .collect();
    assert_eq!((income, cash), before);

    // Exactly one original payment per paid, non-free charge, for its amount.
    assert_eq!(
        number(
            &connection,
            "SELECT COUNT(*) FROM visit_charges c WHERE c.paid_method IN ('cash','card','online') \
               AND c.amount_paise > 0 AND (SELECT COUNT(*) FROM payments p \
                 WHERE p.charge_id = c.id AND p.reversal_of_payment_id IS NULL \
                   AND p.amount_paise = c.amount_paise) != 1",
        ),
        0
    );
    assert_eq!(number(&connection, "SELECT COUNT(*) FROM payments WHERE amount_paise > 0"), 7);
    assert_eq!(number(&connection, "SELECT COUNT(*) FROM payments WHERE amount_paise < 0"), 2);
    let day = payment_repo::totals_for_date(&connection, "2026-11-26").expect("methods");
    assert_eq!(day.get("cash"), 50_000);
    assert_eq!(day.get("card"), 30_000);
    assert_eq!(day.get("bank_transfer"), 20_000);
    assert_eq!(
        number(&connection, "SELECT total_income_paise FROM daily_records"),
        777,
        "finalized days are not recomputed"
    );
    drop(connection);
    std::fs::remove_file(path).ok();
}

#[test]
fn dropping_the_ledger_restores_the_legacy_totals() {
    let path = legacy_database();
    let before = legacy_totals(&Connection::open(&path).expect("open"));
    db::run_migrations(&path).expect("migrate");
    let connection = db::open(&path).expect("open");
    connection
        .execute_batch(
            // Versions 68 (IV catalog + tracking), 67 (nurse duty), 66 (doctor duty log), 62 (prescription drug fields), 61 (names), 60 (drug prefill), 59 (consult suggestions), 58 (expense attribution), 57 (lab interpretations), 56 (external cost), 55 (vial collection, dispatch), 54 (vial types), 53 (home visit), 52 (OPD vitals), 51 (earnings, referrals), 50 (walk-in lab), 49 (visit relation), 46 (permissions), 45 (QR attendance), 44 (saved documents), 43 (chat), 42 (staff tasks, cleaner role), 41 (gynec), 40 (OT), 39 (blood bank), 38 (nursing), 37 (print documents), 36 (shift sessions), 35 (night
            // pharmacy), 34 (emergency trolley) and 32 (patient registration) sit on top and
            // go first. staff.assigned_ward_id is a foreign key, so staff is rebuilt.
            "PRAGMA foreign_keys = OFF; \
             DROP TRIGGER iv_notes_no_update; DROP TRIGGER iv_notes_no_delete; DROP TABLE iv_notes; \
             DROP TABLE iv_recording_additives; \
             ALTER TABLE iv_recordings DROP COLUMN completed_at; ALTER TABLE iv_recordings DROP COLUMN pause_reason; \
             ALTER TABLE iv_recordings DROP COLUMN paused_at; ALTER TABLE iv_recordings DROP COLUMN started_at; \
             ALTER TABLE iv_recordings DROP COLUMN rate_ml_hr; ALTER TABLE iv_recordings DROP COLUMN volume_ml; \
             ALTER TABLE iv_recordings DROP COLUMN fluid_id; \
             DROP TABLE iv_fluids; DROP TABLE iv_additives; \
             DROP TABLE nurse_duty_log; ALTER TABLE users DROP COLUMN nurse_duty_status; \
             ALTER TABLE doctors DROP COLUMN off_duty_since; ALTER TABLE doctors DROP COLUMN off_duty_reason; DROP TABLE duty_status_log; \
             ALTER TABLE prescription_items DROP COLUMN is_preferred; ALTER TABLE prescription_items DROP COLUMN pregnancy_safe; ALTER TABLE prescription_items DROP COLUMN strength; ALTER TABLE prescription_items DROP COLUMN form; ALTER TABLE prescription_items DROP COLUMN generic_name; ALTER TABLE prescription_items DROP COLUMN brand_name; ALTER TABLE prescription_items DROP COLUMN drug_id; \
             DROP TRIGGER pakistani_names_ai; DROP TRIGGER pakistani_names_ad; DROP TRIGGER pakistani_names_au; DROP TABLE pakistani_names_fts; \
             DROP TABLE search_history; \
             DROP TABLE pakistani_names; DROP TABLE consult_suggestions; DROP INDEX idx_expenses_attributed; ALTER TABLE expenses DROP COLUMN expense_kind; ALTER TABLE expenses DROP COLUMN attributed_to_id; ALTER TABLE expenses DROP COLUMN attributed_to_type; DROP TABLE lab_test_interpretations; ALTER TABLE lab_tests DROP COLUMN external_cost_paise; DROP TABLE external_dispatch_vials; DROP TABLE external_lab_dispatches; DROP TABLE test_vial_assignments; DROP TABLE visit_vials; DROP TABLE lab_test_vials; DROP TABLE vial_types; DELETE FROM settings WHERE key = 'lab.vial_barcode_required' OR key LIKE 'home_visit.%'; DROP INDEX idx_visits_home; ALTER TABLE visits DROP COLUMN home_visit_charge_paise; ALTER TABLE visits DROP COLUMN home_visit_duration_minutes; ALTER TABLE visits DROP COLUMN home_visit_nurse_id; ALTER TABLE visits DROP COLUMN home_visit_ended_at; ALTER TABLE visits DROP COLUMN home_visit_started_at; ALTER TABLE visits DROP COLUMN home_visit_scheduled_at; ALTER TABLE visits DROP COLUMN home_visit_address; DELETE FROM settings WHERE key LIKE 'prescription.show_%'; DROP TABLE share_rates; DELETE FROM lab_tests WHERE code IN ('VITD', 'VITB12'); ALTER TABLE lab_tests DROP COLUMN visibility; ALTER TABLE lab_orders DROP COLUMN is_referral; ALTER TABLE lab_orders DROP COLUMN referral_shared_at; ALTER TABLE lab_orders DROP COLUMN referral_sample_collected; ALTER TABLE doctors DROP COLUMN share_enabled; ALTER TABLE doctors DROP COLUMN consultation_share_percent; ALTER TABLE doctors DROP COLUMN lab_share_percent; ALTER TABLE doctors DROP COLUMN home_visit_share_percent; ALTER TABLE doctors DROP COLUMN home_visit_enabled; ALTER TABLE doctors DROP COLUMN base_salary_paise; DELETE FROM settings WHERE key LIKE 'whatsapp.%' OR key = 'earning.snapshot_locked'; DROP TRIGGER trg_visits_type_insert; DROP TRIGGER trg_visits_type_update;              ALTER TABLE lab_tests DROP COLUMN turnaround_hours; ALTER TABLE lab_orders DROP COLUMN report_due_at;              DELETE FROM settings WHERE key LIKE 'lab.turnaround.%' OR key = 'pdf.engine.walkin_lab_receipt_80mm';              ALTER TABLE visits DROP COLUMN patient_relation;              DROP TABLE permission_audit; DROP TABLE role_default_permissions;              DROP TABLE user_permissions; DROP TABLE permissions;              DROP TABLE attendance_override_requests; DROP TABLE attendance_events;              DROP TABLE qr_code_failures; DROP TABLE qr_attendance_tokens;              DELETE FROM settings WHERE key LIKE 'qr_attendance.%';              DROP TABLE saved_documents; DROP TABLE message_attachments; DROP TABLE chat_group_members_read; DROP TABLE chat_messages;              DROP TABLE staff_task_recipients; DROP TABLE staff_task_events; DROP TABLE staff_tasks;              DROP TABLE staff_group_members; DROP TABLE staff_groups;              DELETE FROM role_permissions WHERE role_code = 'cleaner'; DELETE FROM roles WHERE code = 'cleaner';              DROP TABLE deliveries; DROP TABLE ultrasound_reports; DROP TABLE anc_visits;              DROP TABLE pregnancies; \
             DROP TRIGGER common_drugs_ai; DROP TRIGGER common_drugs_ad; DROP TRIGGER common_drugs_au; DROP TABLE common_drugs_fts; \
             DROP TABLE common_drugs; ALTER TABLE doctors DROP COLUMN specialty_detail;              DROP TABLE surgery_consent_scans; DROP TABLE surgery_blood_requests;              DROP TABLE post_op_rounds; DROP TABLE surgery_consumables;              DROP TABLE surgical_checklists; DROP TABLE surgeries; DROP TABLE ot_rooms;              DELETE FROM settings WHERE key LIKE 'ot.%' OR key = 'bloodbank.crossmatch_for_surgery';              DROP TABLE donor_screenings; DROP TABLE transfusions; DROP TABLE cross_matches;              DROP TABLE blood_requests; DROP TABLE blood_units;              DELETE FROM settings WHERE key LIKE 'bloodbank.%';              DROP TABLE admission_notes; DROP TABLE patient_vitals;              ALTER TABLE iv_recordings DROP COLUMN status_updated_by;              ALTER TABLE iv_recordings DROP COLUMN status_updated_at;              ALTER TABLE iv_recordings DROP COLUMN status;              CREATE TABLE staff_v37 (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL,                role TEXT NOT NULL, phone TEXT, monthly_salary_paise INTEGER NOT NULL DEFAULT 0,                joined_on TEXT, active INTEGER NOT NULL DEFAULT 1, notes TEXT,                created_at TEXT NOT NULL DEFAULT (datetime('now')));              INSERT INTO staff_v37 SELECT id, name, role, phone, monthly_salary_paise, joined_on,                active, notes, created_at FROM staff;              DROP TABLE staff; ALTER TABLE staff_v37 RENAME TO staff;              PRAGMA foreign_keys = ON;              DROP INDEX idx_visits_slip_code; ALTER TABLE visits DROP COLUMN slip_code;              ALTER TABLE doctors DROP COLUMN pmdc_number;              DELETE FROM settings WHERE key = 'pdf.engine.iv_order_80mm';              DROP VIEW v_user_working_hours; DROP TABLE shift_sessions; \
             DROP INDEX idx_one_open_shift_per_user; DROP INDEX idx_shifts_user_date; \
             ALTER TABLE shifts DROP COLUMN user_id; ALTER TABLE shifts DROP COLUMN pause_reason; \
             ALTER TABLE shifts DROP COLUMN paused_at; ALTER TABLE shifts DROP COLUMN paused_by; \
             ALTER TABLE shifts DROP COLUMN scheduled_start_time; \
             ALTER TABLE shifts DROP COLUMN late_minutes; \
             ALTER TABLE shifts DROP COLUMN total_worked_minutes; \
             ALTER TABLE shifts DROP COLUMN close_reason; \
             ALTER TABLE attendance DROP COLUMN shift_session_id; \
             CREATE UNIQUE INDEX idx_one_open_shift ON shifts((1)) WHERE closed_at IS NULL; \
             DROP TABLE night_pharmacy_movements; DROP TABLE night_pharmacy_stock; \
             DROP TABLE night_pharmacy_cycles; DROP TABLE night_pharmacy_items; \
             DROP TABLE trolley_restocks; DROP TABLE trolley_consumption; DROP TABLE trolley_stock;              DROP TABLE trolley_items; DROP TABLE patient_views; ALTER TABLE patients DROP COLUMN imported_at;              DROP TABLE payments; ALTER TABLE audit_log DROP COLUMN metadata; \
             ALTER TABLE consultations DROP COLUMN red_flags; ALTER TABLE lab_tests DROP COLUMN method; \
             ALTER TABLE lab_tests DROP COLUMN is_external; ALTER TABLE lab_tests DROP COLUMN source; \
             ALTER TABLE lab_reference_ranges DROP COLUMN critical_high; ALTER TABLE lab_reference_ranges DROP COLUMN critical_low; \
             ALTER TABLE lab_order_items DROP COLUMN manual_override_reason; ALTER TABLE lab_order_items DROP COLUMN manual_override_by; ALTER TABLE lab_order_items DROP COLUMN manual_override_at; \
             DELETE FROM settings WHERE key IN ('prescription.valid_days', 'prescription.default_red_flag_text', 'lab.delta_check_percent', 'lab.delta_check_min_tests', 'lab.accreditation_text', 'lab.report_footer_extra'); \
             PRAGMA user_version = 30;",
        )
        .expect("roll back");
    assert_eq!(legacy_totals(&connection), before);
    drop(connection);
    // And forward again: the same backfill on the rolled-back file.
    db::run_migrations(&path).expect("migrate again");
    let connection = db::open(&path).expect("open");
    let income: Vec<i64> = DAYS
        .iter()
        .map(|day| daily_record_repo::charge_income_total(&connection, day).expect("income"))
        .collect();
    assert_eq!(income, before.0);
    drop(connection);
    std::fs::remove_file(path).ok();
}

#[test]
fn ledger_rows_cannot_be_deleted_or_edited() {
    let path = legacy_database();
    db::run_migrations(&path).expect("migrate");
    let connection = db::open(&path).expect("open");
    for sql in [
        "DELETE FROM payments WHERE id = 1",
        "UPDATE payments SET amount_paise = 1 WHERE id = 1",
        "UPDATE payments SET method = 'card' WHERE id = 1",
        "DELETE FROM visit_charges WHERE id = 1",
        "DELETE FROM visits WHERE id = 1",
        "UPDATE payments SET reversed_at = NULL WHERE reversed_at IS NOT NULL",
        "INSERT INTO payments (charge_id, shift_id, amount_paise, method) VALUES (1, 1, 0, 'cash')",
    ] {
        assert!(connection.execute(sql, []).is_err(), "{sql}");
    }
    drop(connection);
    std::fs::remove_file(path).ok();
}
