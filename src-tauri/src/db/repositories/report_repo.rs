use rusqlite::{params, Connection, Row};

use crate::errors::AppError;
use crate::models::expense::Expense;
use crate::models::visit::Visit;

const VISIT_SELECT: &str =
    "SELECT v.id, v.shift_id, v.patient_id, v.patient_name, v.patient_phone, \
     v.patient_age, v.patient_gender, v.doctor_id, d.name, v.status, \
     v.invoice_number, v.invoice_generated_at, v.notes, v.created_at, \
     COALESCE(SUM(c.amount_paise), 0), v.visit_type \
     FROM visits v \
     JOIN shifts s ON s.id = v.shift_id \
     LEFT JOIN doctors d ON d.id = v.doctor_id \
     LEFT JOIN visit_charges c ON c.visit_id = v.id AND c.voided_at IS NULL";

const EXPENSE_COLUMNS: &str =
    "id, shift_id, category, description, amount_paise, spent_on, created_at";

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

fn map_expense(row: &Row<'_>) -> rusqlite::Result<Expense> {
    Ok(Expense {
        id: row.get(0)?,
        shift_id: row.get(1)?,
        category: row.get(2)?,
        description: row.get(3)?,
        amount_paise: row.get(4)?,
        spent_on: row.get(5)?,
        created_at: row.get(6)?,
    })
}

pub fn visits_between(
    connection: &Connection,
    start: &str,
    end: &str,
) -> Result<Vec<Visit>, AppError> {
    let sql = format!(
        "{VISIT_SELECT} WHERE s.business_date BETWEEN ?1 AND ?2 \
         AND v.status != 'cancelled' GROUP BY v.id ORDER BY v.id"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![start, end], map_visit)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Visits, completed visits, billed total and cash received. Billed follows the
/// visit's date, cash the date it was received.
pub fn totals_between(
    connection: &Connection,
    start: &str,
    end: &str,
) -> Result<(i64, i64, i64, i64), AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(*), COALESCE(SUM(CASE WHEN status = 'completed' THEN 1 ELSE 0 END), 0), \
         COALESCE(SUM(total), 0), \
         (SELECT COALESCE(SUM(p.amount_paise), 0) FROM payments p \
            JOIN shifts s ON s.id = p.shift_id \
            WHERE p.method = 'cash' AND s.business_date BETWEEN ?1 AND ?2) \
         FROM ( \
           SELECT v.id, v.status, COALESCE(SUM(c.amount_paise), 0) AS total \
           FROM visits v JOIN shifts s ON s.id = v.shift_id \
           LEFT JOIN visit_charges c ON c.visit_id = v.id AND c.voided_at IS NULL \
           WHERE s.business_date BETWEEN ?1 AND ?2 \
           GROUP BY v.id \
         ) WHERE status != 'cancelled'",
        params![start, end],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    )?)
}

pub fn shift_totals(
    connection: &Connection,
    shift_id: i64,
) -> Result<(i64, i64, i64, i64), AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(*), COALESCE(SUM(CASE WHEN status = 'completed' THEN 1 ELSE 0 END), 0), \
         COALESCE(SUM(total), 0), \
         (SELECT COALESCE(SUM(p.amount_paise), 0) FROM payments p \
            WHERE p.method = 'cash' AND p.shift_id = ?1) \
         FROM ( \
           SELECT v.id, v.status, COALESCE(SUM(c.amount_paise), 0) AS total \
           FROM visits v LEFT JOIN visit_charges c ON c.visit_id = v.id AND c.voided_at IS NULL \
           WHERE v.shift_id = ?1 GROUP BY v.id \
         ) WHERE status != 'cancelled'",
        params![shift_id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
    )?)
}

pub fn expenses_for_shift(
    connection: &Connection,
    shift_id: i64,
) -> Result<Vec<Expense>, AppError> {
    let sql =
        format!("SELECT {EXPENSE_COLUMNS} FROM expenses WHERE shift_id = ?1 ORDER BY spent_on, id");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![shift_id], map_expense)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn expenses_between(
    connection: &Connection,
    start: &str,
    end: &str,
) -> Result<Vec<Expense>, AppError> {
    let sql = format!(
        "SELECT {EXPENSE_COLUMNS} FROM expenses WHERE spent_on BETWEEN ?1 AND ?2 \
         ORDER BY spent_on, id"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![start, end], map_expense)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn expense_categories_between(
    connection: &Connection,
    start: &str,
    end: &str,
) -> Result<Vec<(String, i64)>, AppError> {
    let mut statement = connection.prepare(
        "SELECT category, COALESCE(SUM(amount_paise), 0) FROM expenses \
         WHERE spent_on BETWEEN ?1 AND ?2 GROUP BY category ORDER BY SUM(amount_paise) DESC",
    )?;
    let rows = statement.query_map(params![start, end], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn category_split_between(
    connection: &Connection,
    start: &str,
    end: &str,
) -> Result<Vec<(String, i64)>, AppError> {
    let mut statement = connection.prepare(
        "SELECT c.category, COALESCE(SUM(c.amount_paise), 0) \
         FROM visit_charges c JOIN visits v ON v.id = c.visit_id \
         JOIN shifts s ON s.id = v.shift_id \
         WHERE s.business_date BETWEEN ?1 AND ?2 AND v.status != 'cancelled' \
           AND c.voided_at IS NULL \
         GROUP BY c.category ORDER BY SUM(c.amount_paise) DESC",
    )?;
    let rows = statement.query_map(params![start, end], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn doctor_rows_between(
    connection: &Connection,
    start: &str,
    end: &str,
) -> Result<Vec<(String, i64, i64, i64)>, AppError> {
    let mut statement = connection.prepare(
        "SELECT d.name, COUNT(DISTINCT v.id), COALESCE(SUM(c.amount_paise), 0), \
         (SELECT COALESCE(SUM(p.amount_paise), 0) FROM payments p \
            JOIN shifts ps ON ps.id = p.shift_id \
            JOIN visit_charges pc ON pc.id = p.charge_id \
            JOIN visits pv ON pv.id = pc.visit_id \
            WHERE p.method = 'cash' AND pv.doctor_id = d.id \
              AND ps.business_date BETWEEN ?1 AND ?2) \
         FROM visits v JOIN shifts s ON s.id = v.shift_id \
         JOIN doctors d ON d.id = v.doctor_id \
         LEFT JOIN visit_charges c ON c.visit_id = v.id AND c.voided_at IS NULL \
         WHERE s.business_date BETWEEN ?1 AND ?2 AND v.status != 'cancelled' \
         GROUP BY d.id ORDER BY SUM(c.amount_paise) DESC",
    )?;
    let rows = statement.query_map(params![start, end], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn daily_between(
    connection: &Connection,
    start: &str,
    end: &str,
) -> Result<Vec<(String, i64, i64, i64)>, AppError> {
    let mut statement = connection.prepare(
        "WITH days(day) AS ( \
           SELECT ?1 UNION ALL SELECT date(day, '+1 day') FROM days WHERE day < ?2 \
         ) \
         SELECT days.day, \
           COALESCE((SELECT SUM(c.amount_paise) FROM visits v \
             JOIN shifts s ON s.id = v.shift_id \
             LEFT JOIN visit_charges c ON c.visit_id = v.id AND c.voided_at IS NULL \
             WHERE s.business_date = days.day AND v.status != 'cancelled'), 0), \
           COALESCE((SELECT SUM(amount_paise) FROM expenses WHERE spent_on = days.day), 0), \
           (SELECT COUNT(*) FROM visits v JOIN shifts s ON s.id = v.shift_id \
             WHERE s.business_date = days.day AND v.status != 'cancelled') \
         FROM days ORDER BY days.day",
    )?;
    let rows = statement.query_map(params![start, end], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
