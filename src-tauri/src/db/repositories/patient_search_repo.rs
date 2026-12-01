//! Finding patients: by CNIC or phone digits, by name, by phone owner, and the
//! per-user "recent patients" list.

use rusqlite::{params, Connection, ToSql};

use super::patient_repo::{map_row, CNIC_KEY, COLUMNS, PHONE_KEY};
use crate::errors::AppError;
use crate::models::patient::{CreatePatient, Patient};

/// Escapes LIKE wildcards so `%` and `_` in a name search literally.
fn contains(value: &str) -> String {
    let escaped = value
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

fn query(
    connection: &Connection,
    sql: &str,
    values: &[&dyn ToSql],
) -> Result<Vec<Patient>, AppError> {
    let mut statement = connection.prepare(sql)?;
    let rows = statement.query_map(values, map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// CNIC or phone fragment, dashes ignored; an exact CNIC or phone comes first.
/// `local_phone` is the same number spelled the local way (0300… for +92300…).
pub fn by_digits(
    connection: &Connection,
    digits: &str,
    local_phone: &str,
    limit: i64,
) -> Result<Vec<Patient>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM patients \
         WHERE {CNIC_KEY} LIKE ?1 OR {PHONE_KEY} LIKE ?1 OR {PHONE_KEY} LIKE ?2 \
            OR name LIKE ?1 \
         ORDER BY CASE WHEN {CNIC_KEY} = ?3 THEN 0 WHEN {PHONE_KEY} IN (?3, ?4) THEN 1 \
                  ELSE 2 END, name COLLATE NOCASE LIMIT ?5"
    );
    let any = format!("%{digits}%");
    let local = format!("%{local_phone}%");
    query(connection, &sql, &[&any, &local, &digits, &local_phone, &limit])
}

/// Every word must appear in the name, in any order.
pub fn by_name(connection: &Connection, text: &str, limit: i64) -> Result<Vec<Patient>, AppError> {
    let words: Vec<String> = text.split_whitespace().take(6).map(contains).collect();
    if words.is_empty() {
        return Ok(Vec::new());
    }
    let clause = vec!["name LIKE ? ESCAPE '\\'"; words.len()].join(" AND ");
    let sql = format!(
        "SELECT {COLUMNS} FROM patients WHERE {clause} ORDER BY name COLLATE NOCASE LIMIT ?"
    );
    let mut values: Vec<&dyn ToSql> = words.iter().map(|word| word as &dyn ToSql).collect();
    values.push(&limit);
    query(connection, &sql, &values)
}

/// Everyone registered with this phone, oldest first. `keys` are the spellings
/// of one number (0300…, 92300…), digits only.
pub fn by_phone(connection: &Connection, keys: &[String]) -> Result<Vec<Patient>, AppError> {
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    let marks = vec!["?"; keys.len()].join(", ");
    let sql = format!("SELECT {COLUMNS} FROM patients WHERE {PHONE_KEY} IN ({marks}) ORDER BY id");
    let values: Vec<&dyn ToSql> = keys.iter().map(|key| key as &dyn ToSql).collect();
    query(connection, &sql, &values)
}

/// The same paper record from an earlier import (rows with no CNIC only).
pub fn already_imported(
    connection: &Connection,
    input: &CreatePatient,
    newest_before: i64,
) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM patients WHERE imported_at IS NOT NULL AND id <= ?1 \
           AND cnic IS NULL AND name = ?2 COLLATE NOCASE AND phone IS ?3 \
           AND gender IS ?4 AND age_years IS ?5)",
        params![newest_before, input.name, input.phone, input.gender, input.age_years],
        |row| row.get(0),
    )?)
}

pub fn max_id(connection: &Connection) -> Result<i64, AppError> {
    let sql = "SELECT COALESCE(MAX(id), 0) FROM patients";
    Ok(connection.query_row(sql, [], |row| row.get(0))?)
}

/// Remembers that the user worked with this patient.
pub fn record_view(connection: &Connection, user_id: i64, id: i64) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO patient_views (user_id, patient_id, viewed_at) \
         SELECT ?1, ?2, strftime('%Y-%m-%d %H:%M:%f', 'now', 'localtime') \
         WHERE EXISTS (SELECT 1 FROM users WHERE id = ?1) \
         ON CONFLICT (user_id, patient_id) DO UPDATE SET viewed_at = excluded.viewed_at",
        params![user_id, id],
    )?;
    Ok(())
}

pub fn recent(
    connection: &Connection,
    user_id: i64,
    today_only: bool,
) -> Result<Vec<Patient>, AppError> {
    let columns = COLUMNS
        .split(',')
        .map(|column| format!("p.{}", column.trim()))
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "SELECT {columns} FROM patient_views w JOIN patients p ON p.id = w.patient_id \
         WHERE w.user_id = ?1 AND (?2 = 0 OR w.viewed_at >= date('now', 'localtime')) \
         ORDER BY w.viewed_at DESC LIMIT 50"
    );
    query(connection, &sql, &[&user_id, &today_only])
}
