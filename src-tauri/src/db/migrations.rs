use rusqlite::Connection;

use crate::errors::AppError;

// Migration order is authoritative; filenames are labels. The staff/payroll
// script is named 003_staff_payroll_daily.sql as requested but runs as version 4
// because 003_users.sql was already applied in earlier builds.
const MIGRATIONS: [&str; 6] = [
    include_str!("migrations/001_init.sql"),
    include_str!("migrations/002_visits_shifts.sql"),
    include_str!("migrations/003_users.sql"),
    include_str!("migrations/003_staff_payroll_daily.sql"),
    include_str!("migrations/004_clinical_layer.sql"),
    include_str!("migrations/005_currency_pkr.sql"),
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
                               'settings', 'audit_log')",
                [],
                |row| row.get(0),
            )
            .expect("tables");
        assert_eq!(tables, 20);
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
}
