use rusqlite::{params, Connection, Row};

use crate::errors::AppError;
use crate::models::visit::Visit;

pub fn local_today(connection: &Connection) -> Result<String, AppError> {
    Ok(connection.query_row("SELECT date('now', 'localtime')", [], |row| row.get(0))?)
}

pub fn visit_totals(connection: &Connection, date: &str) -> Result<(i64, i64, i64, i64), AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(*), \
         COALESCE(SUM(CASE WHEN status = 'completed' THEN 1 ELSE 0 END), 0), \
         COALESCE(SUM(total), 0), \
         (SELECT COALESCE(SUM(p.amount_paise), 0) FROM payments p \
            JOIN shifts s ON s.id = p.shift_id \
            WHERE p.method = 'cash' AND s.business_date = ?1) \
         FROM ( \
           SELECT v.id, v.status, \
             COALESCE(SUM(c.amount_paise), 0) AS total \
           FROM visits v JOIN shifts s ON s.id = v.shift_id \
           LEFT JOIN visit_charges c ON c.visit_id = v.id AND c.voided_at IS NULL \
           WHERE s.business_date = ?1 \
           GROUP BY v.id \
         ) WHERE status != 'cancelled'",
        params![date],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    )?)
}

pub fn day_totals(connection: &Connection, date: &str) -> Result<(i64, i64), AppError> {
    Ok(connection.query_row(
        "SELECT COALESCE(SUM(c.amount_paise), 0), COUNT(DISTINCT v.id) \
         FROM visits v JOIN shifts s ON s.id = v.shift_id \
         LEFT JOIN visit_charges c ON c.visit_id = v.id AND c.voided_at IS NULL \
         WHERE s.business_date = ?1 AND v.status != 'cancelled'",
        params![date],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?)
}

pub fn expenses_on(connection: &Connection, date: &str) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COALESCE(SUM(amount_paise), 0) FROM expenses WHERE spent_on = ?1",
        params![date],
        |row| row.get(0),
    )?)
}

pub fn category_split(connection: &Connection, date: &str) -> Result<Vec<(String, i64)>, AppError> {
    let mut statement = connection.prepare(
        "SELECT c.category, COALESCE(SUM(c.amount_paise), 0) \
         FROM visit_charges c JOIN visits v ON v.id = c.visit_id \
         JOIN shifts s ON s.id = v.shift_id \
         WHERE s.business_date = ?1 AND v.status != 'cancelled' AND c.voided_at IS NULL \
         GROUP BY c.category ORDER BY SUM(c.amount_paise) DESC",
    )?;
    let rows = statement.query_map(params![date], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn top_doctors(
    connection: &Connection,
    start_date: &str,
) -> Result<Vec<(String, i64, i64)>, AppError> {
    let mut statement = connection.prepare(
        "SELECT d.name, COUNT(DISTINCT v.id), COALESCE(SUM(c.amount_paise), 0) \
         FROM visits v JOIN shifts s ON s.id = v.shift_id \
         JOIN doctors d ON d.id = v.doctor_id \
         LEFT JOIN visit_charges c ON c.visit_id = v.id AND c.voided_at IS NULL \
         WHERE s.business_date >= ?1 AND v.status != 'cancelled' \
         GROUP BY d.id ORDER BY SUM(c.amount_paise) DESC LIMIT 5",
    )?;
    let rows = statement.query_map(params![start_date], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?))
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn open_visit_count(connection: &Connection) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(*) FROM visits WHERE status = 'open'",
        [],
        |row| row.get(0),
    )?)
}

fn map_visit(row: &Row<'_>) -> rusqlite::Result<Visit> {
    Ok(Visit {
        id: row.get(0)?,
        shift_id: row.get(1)?,
        patient_id: row.get(2)?,
        patient_name: row.get(3)?,
        patient_phone: row.get(4)?,
        patient_age: row.get(5)?,
        patient_gender: row.get(6)?,
        doctor_id: row.get(7)?,
        doctor_name: row.get(8)?,
        status: row.get(9)?,
        invoice_number: row.get(10)?,
        invoice_generated_at: row.get(11)?,
        notes: row.get(12)?,
        created_at: row.get(13)?,
        total_paise: row.get(14)?,
        patient_cnic: None,
        visit_type: row.get(15)?,
    })
}

pub fn recent_visits(connection: &Connection, limit: i64) -> Result<Vec<Visit>, AppError> {
    let sql = "SELECT v.id, v.shift_id, v.patient_id, v.patient_name, v.patient_phone, \
               v.patient_age, v.patient_gender, v.doctor_id, d.name, v.status, \
               v.invoice_number, v.invoice_generated_at, v.notes, v.created_at, \
               COALESCE(SUM(c.amount_paise), 0), v.visit_type \
               FROM visits v \
               LEFT JOIN doctors d ON d.id = v.doctor_id \
               LEFT JOIN visit_charges c ON c.visit_id = v.id AND c.voided_at IS NULL \
               GROUP BY v.id ORDER BY v.id DESC LIMIT ?1";
    let mut statement = connection.prepare(sql)?;
    let rows = statement.query_map(params![limit], map_visit)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
