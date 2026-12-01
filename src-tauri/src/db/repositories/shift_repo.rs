use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::db::repositories::payment_repo;
use crate::models::payment::CASH;
use crate::models::shift::{CloseShift, OpenShift, Shift};

const COLUMNS: &str = "id, shift_type, business_date, opened_at, opened_by, opening_cash_paise, \
                       closed_at, closed_by, closing_cash_expected_paise, closing_cash_actual_paise, notes";

fn map_row(row: &Row<'_>) -> rusqlite::Result<Shift> {
    Ok(Shift {
        id: row.get(0)?,
        shift_type: row.get(1)?,
        business_date: row.get(2)?,
        opened_at: row.get(3)?,
        opened_by: row.get(4)?,
        opening_cash_paise: row.get(5)?,
        closed_at: row.get(6)?,
        closed_by: row.get(7)?,
        closing_cash_expected_paise: row.get(8)?,
        closing_cash_actual_paise: row.get(9)?,
        notes: row.get(10)?,
    })
}

pub fn active(connection: &Connection) -> Result<Option<Shift>, AppError> {
    let sql =
        format!("SELECT {COLUMNS} FROM shifts WHERE closed_at IS NULL ORDER BY id DESC LIMIT 1");
    Ok(connection.query_row(&sql, [], map_row).optional()?)
}

pub fn find_by_id(connection: &Connection, id: i64) -> Result<Option<Shift>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM shifts WHERE id = ?1");
    Ok(connection
        .query_row(&sql, params![id], map_row)
        .optional()?)
}

pub fn list(connection: &Connection) -> Result<Vec<Shift>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM shifts ORDER BY business_date DESC, opened_at DESC");
    let mut statement = connection.prepare(&sql)?;
    let shifts = statement.query_map([], map_row)?;
    Ok(shifts.collect::<Result<Vec<_>, _>>()?)
}

pub fn open(connection: &Connection, input: &OpenShift) -> Result<Shift, AppError> {
    connection.execute(
        "INSERT INTO shifts (shift_type, business_date, opened_by, opening_cash_paise) \
         VALUES (?1, ?2, ?3, ?4)",
        params![
            input.shift_type,
            input.business_date,
            input.opened_by,
            input.opening_cash_paise
        ],
    )?;
    find_by_id(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("created shift".into()))
}

pub fn close(
    connection: &Connection,
    input: &CloseShift,
    closed_by: &str,
) -> Result<Shift, AppError> {
    connection.execute(
        "UPDATE shifts SET closed_at = datetime('now'), closed_by = ?2, \
         closing_cash_expected_paise = ?3, closing_cash_actual_paise = ?4, notes = ?5 \
         WHERE id = ?1 AND closed_at IS NULL",
        params![
            input.shift_id,
            closed_by,
            expected_cash(connection, input.shift_id)?,
            input.actual_cash_paise,
            input.notes
        ],
    )?;
    find_by_id(connection, input.shift_id)?.ok_or_else(|| AppError::NotFound("closed shift".into()))
}

/// What the drawer should hold: opening cash, plus cash received by this shift
/// (less cash returned), less expenses paid out of it. No other method counts.
pub fn expected_cash(connection: &Connection, shift_id: i64) -> Result<i64, AppError> {
    let opening: i64 = connection.query_row(
        "SELECT opening_cash_paise FROM shifts WHERE id = ?1",
        params![shift_id],
        |row| row.get(0),
    )?;
    let cash = payment_repo::totals_for_shift(connection, shift_id)?.get(CASH);
    Ok(opening + cash - expenses_total(connection, shift_id)?)
}

pub fn expenses_total(connection: &Connection, shift_id: i64) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COALESCE(SUM(amount_paise), 0) FROM expenses WHERE shift_id = ?1",
        params![shift_id],
        |row| row.get(0),
    )?)
}

/// Business date of the open shift, used by clinical side effects that post to
/// the daily books. Returns `None` when no shift is open.
pub fn open_business_date(connection: &Connection) -> Result<Option<String>, AppError> {
    Ok(connection
        .query_row(
            "SELECT business_date FROM shifts WHERE closed_at IS NULL ORDER BY id DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .optional()?)
}

pub fn is_open(connection: &Connection, shift_id: i64) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT closed_at IS NULL FROM shifts WHERE id = ?1",
        params![shift_id],
        |row| row.get(0),
    )?)
}

/// Records that would be orphaned if an open shift were removed.
pub fn linked_count(connection: &Connection, shift_id: i64) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT (SELECT COUNT(*) FROM visits WHERE shift_id = ?1) \
              + (SELECT COUNT(*) FROM expenses WHERE shift_id = ?1) \
              + (SELECT COUNT(*) FROM payments WHERE shift_id = ?1)",
        params![shift_id],
        |row| row.get(0),
    )?)
}

pub fn delete(connection: &Connection, shift_id: i64) -> Result<bool, AppError> {
    Ok(connection.execute(
        "DELETE FROM shifts WHERE id = ?1 AND closed_at IS NULL",
        params![shift_id],
    )? > 0)
}

pub fn open_visit_ids(connection: &Connection, shift_id: i64) -> Result<Vec<i64>, AppError> {
    let mut statement = connection
        .prepare("SELECT id FROM visits WHERE shift_id = ?1 AND status = 'open' ORDER BY id")?;
    let ids = statement.query_map(params![shift_id], |row| row.get(0))?;
    Ok(ids.collect::<Result<Vec<_>, _>>()?)
}
