//! Catalog maintenance SQL: usage checks, delete, bulk edits and the seed.
use rusqlite::{params, Connection};

use crate::errors::AppError;

/// Codes and formulas of every test, for "who references this code" checks.
pub fn formulas(connection: &Connection) -> Result<Vec<(i64, String, String)>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, name, formula FROM lab_tests WHERE formula IS NOT NULL AND formula <> ''",
    )?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Names of the profiles a test belongs to.
pub fn profile_names_for_test(connection: &Connection, test_id: i64) -> Result<Vec<String>, AppError> {
    let mut statement = connection.prepare(
        "SELECT p.name FROM lab_profile_items i JOIN lab_profiles p ON p.id = i.profile_id \
         WHERE i.lab_test_id = ?1 ORDER BY p.name",
    )?;
    let rows = statement.query_map(params![test_id], |row| row.get(0))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Removes a test that no order uses (ranges cascade).
pub fn delete_test(connection: &Connection, test_id: i64) -> Result<usize, AppError> {
    connection.execute("DELETE FROM lab_reference_ranges WHERE lab_test_id = ?1", params![test_id])?;
    Ok(connection.execute("DELETE FROM lab_tests WHERE id = ?1", params![test_id])?)
}

pub fn set_price(connection: &Connection, test_id: i64, price_paise: i64) -> Result<(), AppError> {
    connection.execute(
        "UPDATE lab_tests SET price_paise = ?2 WHERE id = ?1",
        params![test_id, price_paise],
    )?;
    Ok(())
}

pub fn set_category(
    connection: &Connection,
    test_id: i64,
    category: Option<&str>,
) -> Result<(), AppError> {
    connection.execute(
        "UPDATE lab_tests SET category = ?2 WHERE id = ?1",
        params![test_id, category],
    )?;
    Ok(())
}

pub fn set_active(connection: &Connection, test_id: i64, active: bool) -> Result<(), AppError> {
    connection.execute(
        "UPDATE lab_tests SET active = ?2 WHERE id = ?1",
        params![test_id, i64::from(active)],
    )?;
    Ok(())
}

pub fn set_external(connection: &Connection, test_id: i64, is_external: bool) -> Result<(), AppError> {
    connection.execute(
        "UPDATE lab_tests SET is_external = ?2 WHERE id = ?1",
        params![test_id, i64::from(is_external)],
    )?;
    Ok(())
}

pub fn count_tests(connection: &Connection) -> Result<i64, AppError> {
    Ok(connection.query_row("SELECT COUNT(*) FROM lab_tests", [], |row| row.get(0))?)
}

pub fn count_profiles(connection: &Connection) -> Result<i64, AppError> {
    Ok(connection.query_row("SELECT COUNT(*) FROM lab_profiles", [], |row| row.get(0))?)
}

pub fn max_test_id(connection: &Connection) -> Result<i64, AppError> {
    Ok(connection.query_row("SELECT COALESCE(MAX(id), 0) FROM lab_tests", [], |row| row.get(0))?)
}

/// The shipped seed (migration 010) plus a Urine Complete profile. Every
/// insert is `OR IGNORE` on code/name, so existing rows are never touched.
pub fn run_seed(connection: &Connection) -> Result<(), AppError> {
    connection.execute_batch("DROP TABLE IF EXISTS temp._seed_pre;")?;
    connection.execute_batch(include_str!("../migrations/010_lab_seed.sql"))?;
    connection.execute_batch(
        "INSERT OR IGNORE INTO lab_profiles (code, name, category, sample_type, price_paise) \
         VALUES ('URINE-CE', 'Urine Complete Examination', 'urinalysis', 'urine', 50000); \
         INSERT OR IGNORE INTO lab_profile_items (profile_id, lab_test_id) \
         SELECT p.id, t.id FROM lab_profiles p, lab_tests t WHERE p.code = 'URINE-CE' \
         AND t.code IN ('URINE-PROT', 'URINE-GLU', 'URINE-WBC', 'URINE-RBC');",
    )?;
    Ok(())
}

/// Seeded tests (id above `before_id`) whose name an older test already uses,
/// compared case-insensitively. They are duplicates under another code.
pub fn seeded_name_duplicates(connection: &Connection, before_id: i64) -> Result<Vec<i64>, AppError> {
    let mut statement = connection.prepare(
        "SELECT n.id FROM lab_tests n WHERE n.id > ?1 AND EXISTS (SELECT 1 FROM lab_tests o \
         WHERE o.id <= ?1 AND LOWER(TRIM(o.name)) = LOWER(TRIM(n.name)))",
    )?;
    let rows = statement.query_map(params![before_id], |row| row.get(0))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Drops a just-seeded duplicate together with its profile memberships.
pub fn drop_seeded(connection: &Connection, test_id: i64) -> Result<(), AppError> {
    connection.execute("DELETE FROM lab_profile_items WHERE lab_test_id = ?1", params![test_id])?;
    delete_test(connection, test_id)?;
    Ok(())
}

/// Active tests ordered on their own (not through a profile) most often this
/// calendar month, cancelled orders left out.
pub fn frequent_tests(
    connection: &Connection,
    limit: i64,
) -> Result<Vec<crate::models::today::FrequentLabTest>, AppError> {
    let mut statement = connection.prepare(
        "SELECT i.lab_test_id, COUNT(*) FROM lab_order_items i \
         JOIN lab_orders o ON o.id = i.lab_order_id JOIN lab_tests t ON t.id = i.lab_test_id \
         WHERE t.active = 1 AND o.status <> 'cancelled' AND i.ordered_via_profile_id IS NULL \
           AND o.ordered_at >= datetime('now', 'localtime', 'start of month', 'utc') \
         GROUP BY i.lab_test_id ORDER BY 2 DESC, t.name LIMIT ?1",
    )?;
    let rows = statement.query_map(rusqlite::params![limit], |row| {
        Ok(crate::models::today::FrequentLabTest {
            lab_test_id: row.get(0)?,
            order_count: row.get(1)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}
