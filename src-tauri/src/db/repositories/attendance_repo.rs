use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::attendance::{Attendance, AttendanceRecord};

const COLUMNS: &str = "a.id, a.user_id, a.business_date, a.check_in_at, a.check_out_at, \
                       a.check_in_ip, a.check_out_ip, a.worked_minutes";

fn map_row(row: &Row<'_>) -> rusqlite::Result<Attendance> {
    Ok(Attendance {
        id: row.get(0)?,
        user_id: row.get(1)?,
        business_date: row.get(2)?,
        check_in_at: row.get(3)?,
        check_out_at: row.get(4)?,
        check_in_ip: row.get(5)?,
        check_out_ip: row.get(6)?,
        worked_minutes: row.get(7)?,
    })
}

/// The user's open attendance, whatever its date (night shifts cross midnight).
pub fn find_open(connection: &Connection, user_id: i64) -> Result<Option<Attendance>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM attendance a WHERE a.user_id = ?1 AND a.check_out_at IS NULL \
         ORDER BY a.id DESC LIMIT 1"
    );
    Ok(connection
        .query_row(&sql, params![user_id], map_row)
        .optional()?)
}

pub fn find_latest_on(
    connection: &Connection,
    user_id: i64,
    business_date: &str,
) -> Result<Option<Attendance>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM attendance a WHERE a.user_id = ?1 AND a.business_date = ?2 \
         ORDER BY a.id DESC LIMIT 1"
    );
    Ok(connection
        .query_row(&sql, params![user_id, business_date], map_row)
        .optional()?)
}

pub fn check_in(
    connection: &Connection,
    user_id: i64,
    business_date: &str,
    ip: &str,
) -> Result<Attendance, AppError> {
    let id: i64 = connection.query_row(
        "INSERT INTO attendance (user_id, business_date, check_in_ip) VALUES (?1, ?2, ?3) \
         RETURNING id",
        params![user_id, business_date, ip],
        |row| row.get(0),
    )?;
    find_by_id(connection, id)
}

/// Closes an open record; worked minutes come from SQLite's own clock so the
/// check-in and check-out stamps share one time base.
pub fn check_out(
    connection: &Connection,
    id: i64,
    ip: &str,
    otp_id: Option<i64>,
) -> Result<Attendance, AppError> {
    connection.execute(
        "UPDATE attendance SET check_out_at = datetime('now'), check_out_ip = ?2, \
           shift_close_otp_id = ?3, \
           worked_minutes = CAST((julianday('now') - julianday(check_in_at)) * 1440 AS INTEGER) \
         WHERE id = ?1 AND check_out_at IS NULL",
        params![id, ip, otp_id],
    )?;
    find_by_id(connection, id)
}

pub fn find_by_id(connection: &Connection, id: i64) -> Result<Attendance, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM attendance a WHERE a.id = ?1");
    connection
        .query_row(&sql, params![id], map_row)
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("attendance {id}")))
}

pub fn list_range(
    connection: &Connection,
    from: &str,
    to: &str,
) -> Result<Vec<AttendanceRecord>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS}, u.display_name, COALESCE(r.label, u.role), \
                a.shift_close_otp_id IS NOT NULL \
         FROM attendance a JOIN users u ON u.id = a.user_id \
         LEFT JOIN roles r ON r.code = u.role \
         WHERE a.business_date BETWEEN ?1 AND ?2 \
         ORDER BY a.business_date DESC, a.check_in_at ASC"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![from, to], |row| {
        Ok(AttendanceRecord {
            attendance: map_row(row)?,
            full_name: row.get(8)?,
            role_label: row.get(9)?,
            shift_close_otp_used: row.get(10)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
