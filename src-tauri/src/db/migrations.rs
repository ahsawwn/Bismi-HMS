use rusqlite::Connection;

use crate::errors::AppError;

// Migration order is authoritative; filenames are labels. The staff/payroll
// script is named 003_staff_payroll_daily.sql but runs as version 4 because
// 003_users.sql was already applied in earlier builds. Likewise
// 005_currency_pkr.sql runs as version 6, 005_auth_queue_ui.sql as version 7,
// 006_clinical_links.sql as version 8, 007_ipd_invariants.sql as version 9,
// 008_lab_profiles.sql as version 10 and 009_lab_overhaul.sql as version 11, 010_lab_seed.sql as version 12,
// 011_print_requests.sql as version 13, 012_doctor_duty_notifications.sql as version 14,
// 013_printing_settings.sql as version 15, 014_token_sequences.sql as version 16,
// 015_shift_definitions.sql as version 17, 016_role_permissions.sql as
// version 18, 017_invoice_sequences.sql as version 19, and
// 018_print_delivery.sql as version 20, 019_iv_recordings.sql as version 21,
// 016_pdf_templates.sql as version 22, 017_pdf_engine_per_kind.sql as version 23,
// 020_thermal_receipt_style.sql as version 24, 021_attendance.sql as version 25,
// 022_lan_override.sql as version 26, 023_notification_queue.sql as version 27,
// 024_roster.sql as version 28, 025_push_tokens.sql as version 29,
// 026_lab_signatory.sql as version 30, 027_payments.sql as version 31,
// 028_patient_registration.sql as version 32, 029_billing_handoff.sql as version 33
// 030_emergency_trolley.sql as version 34, 031_night_pharmacy.sql as version 35,
// 032_shift_sessions.sql as version 36, 033_print_documents.sql as version 37
// 034_nursing.sql as version 38, 035_blood_bank.sql as version 39 and 036_ot.sql
// as version 40 (rebuilds visit_charges for the surgery categories) and
// 037_gynec.sql as version 41, 038_staff_tasks.sql as version 42 (rebuilds roles
// for the cleaner profile), 039_chat.sql as version 43 and 040_saved_documents.sql
// as version 44, 041_qr_attendance.sql as version 45, 042_permissions.sql as
// version 46, 043_branding_credit.sql as version 47 and 044_setup_defaults.sql
// as version 48, 045_visit_patient_relation.sql as version 49, 046_walkin_lab.sql
// as version 50, 047_earnings_referrals.sql as version 51, 048_opd_vitals.sql as
// version 52 (rebuilds patient_vitals so OPD rows carry visit_id instead).
// 049_home_visit.sql through 058_prescription_drug_fields.sql run as versions
// 53-62, and 059_bulk_pakistani_names.sql / 060_bulk_common_drugs.sql (bulk
// import of real-dataset names and drug generics, see scripts/import-bulk-data.mjs)
// run as versions 63-64, and 061_search_fts_history.sql (FTS5 indexes for
// pakistani_names/common_drugs + the search_history table, see
// services/catalog_service::history) runs as version 65, and
// 062_doctor_duty_log.sql (off_duty_reason/off_duty_since on doctors +
// duty_status_log) runs as version 66, and 063_nurse_duty.sql
// (users.nurse_duty_status + nurse_duty_log, separate from the doctor
// table above) runs as version 67, and 068_opd_vitals_required.sql (adds
// vitals.opd_required, Settings → Doctors → "OPD vitals") runs as version 68,
// and 069_pdf_template_studio.sql runs as version 73 (rebuilds pdf_templates:
// drops the column UNIQUE on kind, adds is_active + a partial unique index).
// The duplicate 005 label is intentional
// and documented here. Versions 17 and 18 rebuild parent tables, so the runner
// briefly sets foreign_keys=OFF outside its transaction and verifies the schema
// afterwards.
const MIGRATIONS: [&str; 73] = [
    include_str!("migrations/001_init.sql"),
    include_str!("migrations/002_visits_shifts.sql"),
    include_str!("migrations/003_users.sql"),
    include_str!("migrations/003_staff_payroll_daily.sql"),
    include_str!("migrations/004_clinical_layer.sql"),
    include_str!("migrations/005_currency_pkr.sql"),
    include_str!("migrations/005_auth_queue_ui.sql"),
    include_str!("migrations/006_clinical_links.sql"),
    include_str!("migrations/007_ipd_invariants.sql"),
    include_str!("migrations/008_lab_profiles.sql"),
    include_str!("migrations/009_lab_overhaul.sql"),
    include_str!("migrations/010_lab_seed.sql"),
    include_str!("migrations/011_print_requests.sql"),
    include_str!("migrations/012_doctor_duty_notifications.sql"),
    include_str!("migrations/013_printing_settings.sql"),
    include_str!("migrations/014_token_sequences.sql"),
    include_str!("migrations/015_shift_definitions.sql"),
    include_str!("migrations/016_role_permissions.sql"),
    include_str!("migrations/017_invoice_sequences.sql"),
    include_str!("migrations/018_print_delivery.sql"),
    include_str!("migrations/019_iv_recordings.sql"),
    include_str!("migrations/016_pdf_templates.sql"),
    include_str!("migrations/017_pdf_engine_per_kind.sql"),
    include_str!("migrations/020_thermal_receipt_style.sql"),
    include_str!("migrations/021_attendance.sql"),
    include_str!("migrations/022_lan_override.sql"),
    include_str!("migrations/023_notification_queue.sql"),
    include_str!("migrations/024_roster.sql"),
    include_str!("migrations/025_push_tokens.sql"),
    include_str!("migrations/026_lab_signatory.sql"),
    include_str!("migrations/027_payments.sql"),
    include_str!("migrations/028_patient_registration.sql"),
    include_str!("migrations/029_billing_handoff.sql"),
    include_str!("migrations/030_emergency_trolley.sql"),
    include_str!("migrations/031_night_pharmacy.sql"),
    include_str!("migrations/032_shift_sessions.sql"),
    include_str!("migrations/033_print_documents.sql"),
    include_str!("migrations/034_nursing.sql"),
    include_str!("migrations/035_blood_bank.sql"),
    include_str!("migrations/036_ot.sql"),
    include_str!("migrations/037_gynec.sql"),
    include_str!("migrations/038_staff_tasks.sql"),
    include_str!("migrations/039_chat.sql"),
    include_str!("migrations/040_saved_documents.sql"),
    include_str!("migrations/041_qr_attendance.sql"),
    include_str!("migrations/042_permissions.sql"),
    include_str!("migrations/043_branding_credit.sql"),
    include_str!("migrations/044_setup_defaults.sql"),
    include_str!("migrations/045_visit_patient_relation.sql"),
    include_str!("migrations/046_walkin_lab.sql"),
    include_str!("migrations/047_earnings_referrals.sql"),
    include_str!("migrations/048_opd_vitals.sql"),
    include_str!("migrations/049_home_visit.sql"),
    include_str!("migrations/050_lab_vials.sql"),
    include_str!("migrations/051_lab_vial_collection.sql"),
    include_str!("migrations/052_lab_external_cost.sql"),
    include_str!("migrations/053_lab_interpretations.sql"),
    include_str!("migrations/054_expenses_attribution.sql"),
    include_str!("migrations/055_consult_suggestions.sql"),
    include_str!("migrations/056_common_drugs_extended.sql"),
    include_str!("migrations/057_pakistani_names.sql"),
    include_str!("migrations/058_prescription_drug_fields.sql"),
    include_str!("migrations/059_bulk_pakistani_names.sql"),
    include_str!("migrations/060_bulk_common_drugs.sql"),
    include_str!("migrations/061_search_fts_history.sql"),
    include_str!("migrations/062_doctor_duty_log.sql"),
    include_str!("migrations/063_nurse_duty.sql"),
    include_str!("migrations/064_iv_catalog_tracking.sql"),
    include_str!("migrations/065_role_change_audit.sql"),
    include_str!("migrations/066_premium_documents.sql"),
    include_str!("migrations/067_prescription_drug_purpose_gate.sql"),
    include_str!("migrations/068_opd_vitals_required.sql"),
    include_str!("migrations/069_pdf_template_studio.sql"),
];
const CURRENT_VERSION: u32 = MIGRATIONS.len() as u32;

pub fn run(connection: &mut Connection) -> Result<(), AppError> {
    let version: u32 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if version >= CURRENT_VERSION {
        return Ok(());
    }

    // SQLite cannot drop/rebuild a parent table while foreign keys are enabled.
    // This runs before the transaction and is always restored, even on failure.
    connection.execute_batch("PRAGMA foreign_keys = OFF;")?;
    let applied = apply(connection, version);
    connection.execute_batch("PRAGMA foreign_keys = ON;")?;
    applied?;
    verify_foreign_keys(connection)?;
    Ok(())
}

fn apply(connection: &mut Connection, version: u32) -> rusqlite::Result<()> {
    let transaction = connection.transaction()?;
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(version as usize) {
        transaction.execute_batch(sql)?;
        transaction.pragma_update(None, "user_version", (index + 1) as u32)?;
    }
    transaction.commit()
}

fn verify_foreign_keys(connection: &Connection) -> Result<(), AppError> {
    let mut statement = connection.prepare("PRAGMA foreign_key_check")?;
    let violations = statement.query_map([], |_| Ok(()))?.count();
    if violations == 0 {
        Ok(())
    } else {
        Err(AppError::Domain {
            code: "MIGRATION_FOREIGN_KEY_VIOLATION",
            message: format!("migration left {violations} foreign key violations"),
        })
    }
}

#[cfg(test)]
#[path = "payments_migration_tests.rs"]
mod payments_migration_tests;

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::db;

    fn test_db_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-migration-test-{nanos}.db"))
    }

    #[test]
    fn applies_all_migrations_to_fresh_database() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations to run");
        let connection = Connection::open(&path).expect("open");
        let version: u32 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .expect("version");
        assert_eq!(version, CURRENT_VERSION);
        let tables: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' \
                 AND name IN ('expenses', 'incomes', 'doctors', 'shifts', 'visits', \
                              'visit_charges', 'users', 'staff', 'salary_payments', \
                              'daily_records', 'patients', 'prescriptions', \
                               'prescription_items', 'lab_tests', 'lab_orders', \
                               'lab_order_items', 'pharmacy_items', 'pharmacy_movements', \
                               'settings', 'audit_log', 'sessions', 'visit_tokens', \
                               'consultations', 'wards', 'beds', 'admissions', \
                               'bed_transfers', 'lab_profiles', 'lab_profile_items',
                               'lab_reference_ranges', 'print_requests',
                               'shift_definitions', 'roles', 'role_permissions', \
                               'pdf_templates')",
                [],
                |row| row.get(0),
            )
            .expect("tables");
        assert_eq!(tables, 35);
        let has_column = |table: &str, column: &str| -> bool {
            connection
                .query_row(
                    "SELECT COUNT(*) FROM pragma_table_info(?1) WHERE name = ?2",
                    [table, column],
                    |row| row.get::<_, i64>(0),
                )
                .expect("column lookup")
                == 1
        };
        assert!(has_column("consultations", "red_flags"));
        assert!(has_column("common_drugs", "indication"));
        assert!(has_column("lab_tests", "method"));
        assert!(has_column("lab_reference_ranges", "critical_low"));
        assert!(has_column("lab_reference_ranges", "critical_high"));
        let setting = |key: &str| -> String {
            connection
                .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
                    row.get(0)
                })
                .expect("setting seeded")
        };
        assert_eq!(setting("prescription.valid_days"), "30");
        assert_eq!(setting("lab.delta_check_percent"), "20");
        assert_eq!(setting("lab.delta_check_min_tests"), r#"["CREAT","HGB","K"]"#);
        assert_eq!(setting("lab.accreditation_text"), "");
        assert_eq!(setting("lab.report_footer_extra"), "");
        assert_eq!(setting("prescription.show_drug_purpose"), "false");
        // Seeded false, not true: day-1 doctors must not be blocked on a
        // workflow nurses haven't been trained for (migration 068).
        assert_eq!(setting("vitals.opd_required"), "false");
        assert_eq!(setting("vitals.waiver_roles"), r#"["admin"]"#);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn shared_connections_use_wal_for_lan_concurrency() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations to run");
        let connection = db::open(&path).expect("open");
        let journal: String = connection
            .query_row("PRAGMA journal_mode", [], |row| row.get(0))
            .expect("journal mode");
        assert_eq!(journal, "wal");
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn lab_seed_creates_profiles_with_members() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations to run");
        let connection = db::open(&path).expect("open");
        let count = |code: &str| -> i64 {
            connection
                .query_row(
                    "SELECT COUNT(*) FROM lab_profile_items i JOIN lab_profiles p                      ON p.id = i.profile_id WHERE p.code = ?1",
                    [code],
                    |row| row.get(0),
                )
                .expect("count")
        };
        assert_eq!(count("CBC"), 8);
        assert_eq!(count("FEVER"), 11);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn printing_settings_are_seeded() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations to run");
        let connection = Connection::open(&path).expect("open");
        let value = |key: &str| -> String {
            connection
                .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
                    row.get(0)
                })
                .expect("setting")
        };
        assert_eq!(value("print.auto_token_slip"), "true");
        assert_eq!(value("print.auto_invoice_receipt"), "false");
        assert_eq!(value("print.invoice_format"), "80mm");
        assert_eq!(
            value("print.thermal_footer_message"),
            "Thank you for visiting!"
        );
        assert_eq!(value("print.thermal_logo_enabled"), "true");
        assert_eq!(value("print.thermal_hospital_font"), "bold");
        assert_eq!(value("print.thermal_line_gap_dots"), "4");
        assert_eq!(value("print.thermal_paper_width"), "80mm");
        assert_eq!(value("queue.display_show_full_name"), "false");
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn token_numbers_are_scoped_to_a_doctor() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations to run");
        let connection = Connection::open(&path).expect("open");
        let definition: String = connection
            .query_row(
                "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'visit_tokens'",
                [],
                |row| row.get(0),
            )
            .expect("token table");
        assert!(definition.contains("UNIQUE (business_date, doctor_id, token_number)"));
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn token_sequence_upgrade_preserves_existing_queue_data() {
        let path = test_db_path();
        {
            let connection = Connection::open(&path).expect("open");
            for sql in MIGRATIONS.iter().take(15) {
                connection.execute_batch(sql).expect("v15 migration");
            }
            connection
                .execute_batch(
                    "INSERT INTO doctors (id, name) VALUES (1, 'Dr One'), (2, 'Dr Two'); \
                 INSERT INTO shifts (id, shift_type, business_date) \
                   VALUES (1, 'morning', '2026-11-28'); \
                 INSERT INTO visits (id, shift_id, patient_name, doctor_id) \
                   VALUES (1, 1, 'Ayesha', 1); \
                 INSERT INTO visit_tokens (id, visit_id, doctor_id, token_number, business_date) \
                   VALUES (1, 1, 1, 1, '2026-11-28'); \
                 INSERT INTO doctor_notifications (id, doctor_id, token_id, kind, title, body) \
                   VALUES (1, 1, 1, 'token_issued', 'New patient', 'T-001');",
                )
                .expect("v15 queue data");
            connection
                .pragma_update(None, "user_version", 15_u32)
                .expect("version");
        }

        db::run_migrations(&path).expect("upgrade to v16");
        let connection = Connection::open(&path).expect("open");
        let (visit_id, status): (i64, String) = connection
            .query_row(
                "SELECT visit_id, status FROM visit_tokens WHERE id = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("preserved token");
        assert_eq!(visit_id, 1);
        assert_eq!(status, "waiting");
        let notification_token: i64 = connection
            .query_row(
                "SELECT token_id FROM doctor_notifications WHERE id = 1",
                [],
                |row| row.get(0),
            )
            .expect("preserved notification");
        assert_eq!(notification_token, 1);
        connection
            .execute_batch(
                "INSERT INTO visits (id, shift_id, patient_name, doctor_id) \
                   VALUES (2, 1, 'Sana', 2); \
                 INSERT INTO visit_tokens (visit_id, doctor_id, token_number, business_date) \
                   VALUES (2, 2, 1, '2026-11-28');",
            )
            .expect("another doctor can start at T-001");
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn shift_definitions_are_seeded_and_referenced() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations to run");
        let connection = Connection::open(&path).expect("open");
        let count: i64 = connection
            .query_row("SELECT COUNT(*) FROM shift_definitions", [], |row| {
                row.get(0)
            })
            .expect("definition count");
        assert_eq!(count, 3);
        let label: String = connection
            .query_row(
                "SELECT label FROM shift_definitions WHERE code = 'evening'",
                [],
                |row| row.get(0),
            )
            .expect("seeded label");
        assert_eq!(label, "Evening");
        let definition: String = connection
            .query_row(
                "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'shifts'",
                [],
                |row| row.get(0),
            )
            .expect("shifts table");
        assert!(definition.contains("REFERENCES shift_definitions(code)"));
        let triggers: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'trigger' \
                 AND name = 'prevent_closed_shift_delete'",
                [],
                |row| row.get(0),
            )
            .expect("shift trigger");
        assert_eq!(triggers, 1);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn shift_definition_upgrade_preserves_shifts_and_children() {
        let path = test_db_path();
        {
            let connection = Connection::open(&path).expect("open");
            for sql in MIGRATIONS.iter().take(16) {
                connection.execute_batch(sql).expect("v16 migration");
            }
            connection
                .execute_batch(
                    "INSERT INTO shifts (id, shift_type, business_date, closed_at) \
                       VALUES (1, 'morning', '2026-11-28', '2026-11-28 18:00:00'); \
                     INSERT INTO visits (id, shift_id, patient_name) \
                       VALUES (1, 1, 'Ayesha'); \
                     INSERT INTO expenses (category, description, amount_paise, spent_on, shift_id) \
                       VALUES ('supplies', 'Gloves', 100, '2026-11-28', 1);",
                )
                .expect("v16 shift data");
            connection
                .pragma_update(None, "user_version", 16_u32)
                .expect("version");
        }

        db::run_migrations(&path).expect("upgrade to v17");
        let connection = Connection::open(&path).expect("open");
        let shift_type: String = connection
            .query_row("SELECT shift_type FROM shifts WHERE id = 1", [], |row| {
                row.get(0)
            })
            .expect("preserved shift");
        assert_eq!(shift_type, "morning");
        let visits: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM visits WHERE shift_id = 1",
                [],
                |row| row.get(0),
            )
            .expect("preserved visits");
        assert_eq!(visits, 1);
        let expenses: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM expenses WHERE shift_id = 1",
                [],
                |row| row.get(0),
            )
            .expect("preserved expenses");
        assert_eq!(expenses, 1);
        let violations: i64 = connection
            .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| {
                row.get(0)
            })
            .expect("foreign key check");
        assert_eq!(violations, 0);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn invoice_sequence_upgrade_backfills_existing_numbers() {
        let path = test_db_path();
        {
            let connection = Connection::open(&path).expect("open");
            for sql in MIGRATIONS.iter().take(18) {
                connection.execute_batch(sql).expect("v18 migration");
            }
            connection
                .execute_batch(
                    "INSERT INTO shifts (id, shift_type, business_date) \
                       VALUES (1, 'morning', '2026-11-28'); \
                     INSERT INTO visits (id, shift_id, patient_name, invoice_number) \
                       VALUES (1, 1, 'Ayesha', 'BCH-20261128-0003'), \
                              (2, 1, 'Sana', 'BCH-20261128-0007');",
                )
                .expect("v18 invoice data");
            connection
                .pragma_update(None, "user_version", 18_u32)
                .expect("version");
        }

        db::run_migrations(&path).expect("upgrade to v19");
        let connection = Connection::open(&path).expect("open");
        let last_seq: i64 = connection
            .query_row(
                "SELECT last_seq FROM invoice_sequences WHERE business_date = '2026-11-28'",
                [],
                |row| row.get(0),
            )
            .expect("backfilled sequence");
        assert_eq!(last_seq, 7);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn billing_handoff_rebuild_keeps_print_requests_and_their_counter() {
        let path = test_db_path();
        let mut connection = db::open(&path).expect("open");
        for sql in &MIGRATIONS[..32] {
            connection.execute_batch("PRAGMA foreign_keys = OFF").expect("fk");
            connection.execute_batch(sql).expect("script");
        }
        connection.pragma_update(None, "user_version", 32_u32).expect("version");
        connection
            .execute_batch(
                "INSERT INTO shifts (id, shift_type, business_date) VALUES (1, 'morning', '2026-12-01'); \
                 INSERT INTO visits (id, shift_id, patient_name) VALUES (1, 1, 'Ayesha'); \
                 INSERT INTO print_requests (id, visit_id, kind, requested_by, status, reason) \
                   VALUES (4, 1, 'invoice', 'desk', 'rejected', 'wrong'), (9, 1, 'packet', 'desk', 'approved', NULL); \
                 DELETE FROM print_requests WHERE id = 9;",
            )
            .expect("seed");
        run(&mut connection).expect("upgrade");
        let kept: (i64, String, String) = connection
            .query_row("SELECT id, kind, reason FROM print_requests", [], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })
            .expect("kept");
        assert_eq!(kept, (4, "invoice".into(), "wrong".into()));
        connection
            .execute(
                "INSERT INTO print_requests (visit_id, kind, requested_by) \
                 VALUES (1, 'billing_handoff', 'lab')",
                [],
            )
            .expect("handoff");
        assert_eq!(connection.last_insert_rowid(), 10);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn pdf_templates_has_is_active_and_partial_unique_index() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations to run");
        let connection = Connection::open(&path).expect("open");
        let has_column: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('pdf_templates') WHERE name = 'is_active'",
                [],
                |row| row.get(0),
            )
            .expect("column lookup");
        assert_eq!(has_column, 1);
        let index_sql: String = connection
            .query_row(
                "SELECT sql FROM sqlite_master WHERE type = 'index' AND name = 'idx_pdf_templates_active_kind'",
                [],
                |row| row.get(0),
            )
            .expect("partial unique index exists");
        assert!(index_sql.contains("UNIQUE"));
        assert!(index_sql.contains("WHERE is_active = 1"));
        // The column-level UNIQUE on kind is gone: two inactive rows of one kind are allowed.
        connection
            .execute_batch(
                "INSERT INTO pdf_templates (kind, name, paper_width_mm, paper_height_mm, template_json, is_active) \
                   VALUES ('zz_test', 'a', 210, 297, '{}', 0), ('zz_test', 'b', 210, 297, '{}', 0);",
            )
            .expect("two inactive rows of one kind");
        // ...but only one active row per kind.
        connection
            .execute("UPDATE pdf_templates SET is_active = 1 WHERE name = 'a'", [])
            .expect("first active");
        let dup = connection.execute("UPDATE pdf_templates SET is_active = 1 WHERE name = 'b'", []);
        assert!(dup.is_err(), "second active row for one kind must be refused");
    }

    #[test]
    fn upgrades_version_one_database() {
        let path = test_db_path();
        {
            let connection = Connection::open(&path).expect("open");
            connection.execute_batch(MIGRATIONS[0]).expect("init");
            connection
                .pragma_update(None, "user_version", 1_u32)
                .expect("version");
        }
        db::run_migrations(&path).expect("upgrade");
        let connection = Connection::open(&path).expect("open");
        let shift_id_column: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM pragma_table_info('expenses') WHERE name = 'shift_id'",
                [],
                |row| row.get(0),
            )
            .expect("shift_id column");
        assert_eq!(shift_id_column, 1);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn normalizes_currency_to_pkr() {
        let path = test_db_path();
        {
            let connection = Connection::open(&path).expect("open");
            connection.execute_batch(MIGRATIONS[0]).expect("init");
            connection.execute_batch(MIGRATIONS[1]).expect("visits");
            connection.execute_batch(MIGRATIONS[2]).expect("users");
            connection.execute_batch(MIGRATIONS[3]).expect("staff");
            connection.execute_batch(MIGRATIONS[4]).expect("clinical");
            connection
                .pragma_update(None, "user_version", 5_u32)
                .expect("version");
        }
        db::run_migrations(&path).expect("migrate");
        let connection = Connection::open(&path).expect("open");
        let currency: String = connection
            .query_row(
                "SELECT value FROM settings WHERE key = 'currency'",
                [],
                |row| row.get(0),
            )
            .expect("currency");
        assert_eq!(currency, "PKR");
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn backfills_patients_from_existing_visits() {
        let path = test_db_path();
        {
            let connection = Connection::open(&path).expect("open");
            connection.execute_batch(MIGRATIONS[0]).expect("init");
            connection.execute_batch(MIGRATIONS[1]).expect("visits");
            connection.execute_batch(MIGRATIONS[2]).expect("users");
            connection.execute_batch(MIGRATIONS[3]).expect("staff");
            connection
                .execute(
                    "INSERT INTO shifts (shift_type, business_date, opened_at) \
                     VALUES ('morning', '2026-11-20', '2026-11-20 08:00:00')",
                    [],
                )
                .expect("shift");
            connection
                .execute(
                    "INSERT INTO visits (shift_id, patient_name, patient_phone, patient_age, \
                     patient_gender, created_at) VALUES \
                     (1, 'Backfill One', '03001234567', 30, 'female', '2026-11-20 09:00:00'), \
                     (1, 'Backfill One', '03001234567', 30, 'female', '2026-11-21 09:00:00'), \
                     (1, 'Backfill Two', NULL, 40, 'male', '2026-11-21 10:00:00')",
                    [],
                )
                .expect("visits");
            connection
                .pragma_update(None, "user_version", 4_u32)
                .expect("version");
        }

        db::run_migrations(&path).expect("migrate");
        let connection = Connection::open(&path).expect("open");
        let patient_count: i64 = connection
            .query_row("SELECT COUNT(*) FROM patients", [], |row| row.get(0))
            .expect("patient count");
        assert_eq!(patient_count, 2);
        let linked_count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM visits WHERE patient_id IS NOT NULL",
                [],
                |row| row.get(0),
            )
            .expect("linked count");
        assert_eq!(linked_count, 3);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn upgrades_version_six_database_to_auth_schema() {
        let path = test_db_path();
        {
            let connection = Connection::open(&path).expect("open");
            for (index, sql) in MIGRATIONS.iter().enumerate().take(6) {
                connection.execute_batch(sql).expect("base migration");
                connection
                    .pragma_update(None, "user_version", (index + 1) as u32)
                    .expect("version");
            }
            connection
                .execute(
                    "INSERT INTO users (username, full_name, password_hash, role) \
                     VALUES ('old.manager', 'Old Manager', 'hash', 'manager')",
                    [],
                )
                .expect("legacy user");
        }

        db::run_migrations(&path).expect("migrate");
        let connection = Connection::open(&path).expect("open");
        let version: u32 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .expect("version");
        assert_eq!(version, CURRENT_VERSION);
        let role: String = connection
            .query_row(
                "SELECT role FROM users WHERE username = 'old.manager'",
                [],
                |row| row.get(0),
            )
            .expect("migrated role");
        assert_eq!(role, "reception");
        let sessions: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' \
                 AND name = 'sessions'",
                [],
                |row| row.get(0),
            )
            .expect("sessions table");
        assert_eq!(sessions, 1);
        let port: String = connection
            .query_row(
                "SELECT value FROM settings WHERE key = 'server.port'",
                [],
                |row| row.get(0),
            )
            .expect("port");
        assert_eq!(port, "3777");
        drop(connection);
        std::fs::remove_file(path).ok();
    }
}
