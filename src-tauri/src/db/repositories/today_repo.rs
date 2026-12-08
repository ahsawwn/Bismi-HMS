//! SQL behind the phone Today boards. Money is a plain SUM over the payments
//! ledger (reversals included), never a stored column.

use std::collections::BTreeMap;

use rusqlite::{params, Connection};

use crate::errors::AppError;
use crate::models::today::{ActivityEvent, TodayShift};

mod appointments;
pub use appointments::*;

const PAID: &str =
    "(SELECT COALESCE(SUM(y.amount_paise), 0) FROM payments y WHERE y.charge_id = c.id)";

pub fn open_shifts(conn: &Connection) -> Result<Vec<TodayShift>, AppError> {
    let mut statement = conn.prepare(
        "SELECT id, shift_type, business_date, opened_at, opened_by, \
           CASE WHEN paused_at IS NOT NULL THEN 'paused' ELSE 'open' END \
         FROM shifts WHERE closed_at IS NULL ORDER BY id DESC",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(TodayShift {
            id: row.get(0)?,
            shift_type: row.get(1)?,
            business_date: row.get(2)?,
            opened_at: row.get(3)?,
            opened_by: row.get(4)?,
            status: row.get(5)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// `(patients, visits)` on today's shifts, cancelled visits left out.
pub fn visit_counts(conn: &Connection, date: &str) -> Result<(i64, i64), AppError> {
    Ok(conn.query_row(
        "SELECT COUNT(DISTINCT COALESCE(v.patient_id, -v.id)), COUNT(*) \
         FROM visits v JOIN shifts s ON s.id = v.shift_id \
         WHERE s.business_date = ?1 AND v.status <> 'cancelled'",
        params![date],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?)
}

/// `(issued, waiting, in_consult)` tokens for the date.
pub fn token_counts(conn: &Connection, date: &str) -> Result<(i64, i64, i64), AppError> {
    Ok(conn.query_row(
        "SELECT COUNT(*), COALESCE(SUM(status = 'waiting'), 0), \
           COALESCE(SUM(status = 'in_consult'), 0) \
         FROM visit_tokens WHERE business_date = ?1 AND status <> 'cancelled'",
        params![date],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?)
}

/// `(paise, patients, visits)` still owed; with `date`, only that day's visits.
pub fn outstanding(conn: &Connection, date: Option<&str>) -> Result<(i64, i64, i64), AppError> {
    let sql = format!(
        "SELECT COALESCE(SUM(c.amount_paise - {PAID}), 0), \
           COUNT(DISTINCT COALESCE(v.patient_id, -v.id)), COUNT(DISTINCT v.id) \
         FROM visit_charges c JOIN visits v ON v.id = c.visit_id \
         JOIN shifts s ON s.id = v.shift_id \
         WHERE c.voided_at IS NULL AND v.status <> 'cancelled' AND c.amount_paise > {PAID} \
           AND (?1 IS NULL OR s.business_date = ?1)"
    );
    Ok(conn.query_row(&sql, params![date], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?))
    })?)
}

pub fn revenue_by_method(conn: &Connection, date: &str) -> Result<BTreeMap<String, i64>, AppError> {
    let mut statement = conn.prepare(
        "SELECT p.method, SUM(p.amount_paise) FROM payments p \
         JOIN shifts s ON s.id = p.shift_id WHERE s.business_date = ?1 GROUP BY p.method",
    )?;
    let rows = statement.query_map(params![date], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// `lab_orders.completed_at` is server local time, so it is compared to the
/// local date directly.
pub fn lab_completed_on(conn: &Connection, date: &str) -> Result<i64, AppError> {
    Ok(conn.query_row(
        "SELECT COUNT(*) FROM lab_orders WHERE status = 'completed' AND date(completed_at) = ?1",
        params![date],
        |row| row.get(0),
    )?)
}

pub fn open_tasks(conn: &Connection) -> Result<i64, AppError> {
    Ok(conn.query_row(
        "SELECT COUNT(*) FROM staff_tasks WHERE status = 'open' \
           AND (expires_at IS NULL OR expires_at > datetime('now'))",
        [],
        |row| row.get(0),
    )?)
}

/// Payments, new visits and completed lab orders of the day, newest first.
/// Every stamp comes out as UTC (lab completion is converted from local).
pub fn activity(conn: &Connection, date: &str, limit: i64) -> Result<Vec<ActivityEvent>, AppError> {
    let mut statement = conn.prepare(
        "SELECT * FROM ( \
           SELECT 'payment', p.received_at, v.patient_name, c.description, p.amount_paise, \
             p.method, v.patient_id, v.id \
           FROM payments p JOIN shifts s ON s.id = p.shift_id \
           JOIN visit_charges c ON c.id = p.charge_id JOIN visits v ON v.id = c.visit_id \
           WHERE s.business_date = ?1 \
           UNION ALL \
           SELECT 'visit', v.created_at, v.patient_name, d.name, NULL, NULL, v.patient_id, v.id \
           FROM visits v JOIN shifts s ON s.id = v.shift_id \
           LEFT JOIN doctors d ON d.id = v.doctor_id WHERE s.business_date = ?1 \
           UNION ALL \
           SELECT 'lab', datetime(o.completed_at, 'utc'), v.patient_name, \
             (SELECT group_concat(t.name, ', ') FROM lab_order_items i \
              JOIN lab_tests t ON t.id = i.lab_test_id WHERE i.lab_order_id = o.id), \
             NULL, NULL, v.patient_id, v.id \
           FROM lab_orders o JOIN visits v ON v.id = o.visit_id \
           WHERE o.status = 'completed' AND date(o.completed_at) = ?1 \
         ) ORDER BY 2 DESC LIMIT ?2",
    )?;
    let rows = statement.query_map(params![date, limit], |row| {
        Ok(ActivityEvent {
            kind: row.get(0)?,
            at: row.get(1)?,
            patient_name: row.get(2)?,
            detail: row.get(3)?,
            amount_paise: row.get(4)?,
            method: row.get(5)?,
            patient_id: row.get(6)?,
            visit_id: row.get(7)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}
