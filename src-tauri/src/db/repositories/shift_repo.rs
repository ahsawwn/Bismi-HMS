use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::db::repositories::payment_repo;
use crate::errors::AppError;
use crate::models::payment::CASH;
use crate::models::shift::{OpenShift, Shift};

mod lifecycle;
mod recovery;
pub use lifecycle::*;
pub use recovery::*;

const COLUMNS: &str = "id, shift_type, business_date, opened_at, opened_by, opening_cash_paise, \
     closed_at, closed_by, closing_cash_expected_paise, closing_cash_actual_paise, notes, user_id, \
     CASE WHEN closed_at IS NOT NULL THEN \
       CASE WHEN close_reason = 'auto' THEN 'abandoned' ELSE 'closed' END \
     WHEN paused_at IS NOT NULL THEN 'paused' ELSE 'open' END, \
     paused_at, pause_reason, paused_by, scheduled_start_time, COALESCE(late_minutes, 0), \
     COALESCE(total_worked_minutes, 0), close_reason";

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
        user_id: row.get(11)?,
        status: row.get(12)?,
        paused_at: row.get(13)?,
        pause_reason: row.get(14)?,
        paused_by: row.get(15)?,
        scheduled_start_time: row.get(16)?,
        late_minutes: row.get(17)?,
        total_worked_minutes: row.get(18)?,
        close_reason: row.get(19)?,
    })
}

fn query(connection: &Connection, filter: &str, args: impl rusqlite::Params) -> Result<Vec<Shift>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM shifts {filter}");
    let mut statement = connection.prepare(&sql)?;
    let shifts = statement.query_map(args, map_row)?;
    Ok(shifts.collect::<Result<Vec<_>, _>>()?)
}

/// The newest open (or paused) shift of anyone. Only for hospital-wide context
/// such as a lab intake's visit or a clinical role's shell; money and stock
/// paths use the actor's own shift (`open_for_user`).
pub fn any_open(connection: &Connection) -> Result<Option<Shift>, AppError> {
    Ok(query(connection, "WHERE closed_at IS NULL ORDER BY id DESC LIMIT 1", [])?.pop())
}

/// The user's open or paused shift; at most one (idx_one_open_shift_per_user).
pub fn open_for_user(connection: &Connection, user_id: i64) -> Result<Option<Shift>, AppError> {
    Ok(query(connection, "WHERE closed_at IS NULL AND user_id = ?1", params![user_id])?.pop())
}

pub fn open_of_type_exists(connection: &Connection, shift_type: &str) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM shifts WHERE closed_at IS NULL AND shift_type = ?1)",
        params![shift_type],
        |row| row.get(0),
    )?)
}

pub fn find_by_id(connection: &Connection, id: i64) -> Result<Option<Shift>, AppError> {
    Ok(query(connection, "WHERE id = ?1", params![id])?.pop())
}

pub fn list(connection: &Connection) -> Result<Vec<Shift>, AppError> {
    query(connection, "ORDER BY business_date DESC, opened_at DESC", [])
}

/// Who opened it and how late, worked out by the service at open.
#[derive(Debug, Clone, Default)]
pub struct OpenStamp {
    pub user_id: Option<i64>,
    pub scheduled_start_time: Option<String>,
    pub late_minutes: i64,
}

/// Test fixture: a shift row without an owner or session.
#[cfg(test)]
pub fn open(connection: &Connection, input: &OpenShift) -> Result<Shift, AppError> {
    open_stamped(connection, input, &OpenStamp::default())
}

pub fn open_stamped(
    connection: &Connection,
    input: &OpenShift,
    stamp: &OpenStamp,
) -> Result<Shift, AppError> {
    connection.execute(
        "INSERT INTO shifts (shift_type, business_date, opened_by, opening_cash_paise, \
         user_id, scheduled_start_time, late_minutes) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            input.shift_type,
            input.business_date,
            input.opened_by,
            input.opening_cash_paise,
            stamp.user_id,
            stamp.scheduled_start_time,
            stamp.late_minutes
        ],
    )?;
    find_by_id(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("created shift".into()))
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

/// Business date of the newest open shift, for side effects that post to the
/// daily books without an actor shift. Returns `None` when none is open.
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

