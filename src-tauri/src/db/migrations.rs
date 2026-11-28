use rusqlite::Connection;

use crate::errors::AppError;

// Migration order is authoritative; filenames are labels. The staff/payroll
// script is named 003_staff_payroll_daily.sql but runs as version 4 because
// 003_users.sql was already applied in earlier builds. Likewise
// 005_currency_pkr.sql runs as version 6, 005_auth_queue_ui.sql as version 7,
// 006_clinical_links.sql as version 8, 007_ipd_invariants.sql as version 9,
// 008_lab_profiles.sql as version 10 and 009_lab_overhaul.sql as version 11, 010_lab_seed.sql as version 12,
// 011_print_requests.sql as version 13, 012_doctor_duty_notifications.sql as version 14,
// 013_printing_settings.sql as version 15 and 014_token_sequences.sql as version 16;
// the duplicate 005 label is intentional and documented here.
const MIGRATIONS: [&str; 16] = [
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
];
const CURRENT_VERSION: u32 = MIGRATIONS.len() as u32;

pub fn run(connection: &mut Connection) -> Result<(), AppError> {
    let version: u32 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if version >= CURRENT_VERSION {
        return Ok(());
    }

    let transaction = connection.transaction()?;
    for (index, sql) in MIGRATIONS.iter().enumerate().skip(version as usize) {
        transaction.execute_batch(sql)?;
        transaction.pragma_update(None, "user_version", (index + 1) as u32)?;
    }
    transaction.commit()?;
    Ok(())
}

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
                               'lab_reference_ranges', 'print_requests')",
                [],
                |row| row.get(0),
            )
            .expect("tables");
        assert_eq!(tables, 31);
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
                .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| row.get(0))
                .expect("setting")
        };
        assert_eq!(value("print.auto_token_slip"), "false");
        assert_eq!(value("print.auto_invoice_receipt"), "false");
        assert_eq!(value("print.thermal_footer_message"), "Thank you for visiting!");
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
            connection.execute_batch(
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
