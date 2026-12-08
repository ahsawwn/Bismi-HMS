//! SQL for admin override requests (a staff member with no usable QR asks an
//! admin to record the attendance action). One pending request per user.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::qr_attendance::OverrideRequest;

const SELECT: &str = "SELECT r.id, r.user_id, u.display_name, u.username, r.action, r.reason, \
    r.shift_id, r.closing_cash_paise, r.status, r.requested_at, r.decided_at, \
    d.display_name, r.decision_note \
    FROM attendance_override_requests r JOIN users u ON u.id = r.user_id \
    LEFT JOIN users d ON d.id = r.decided_by";

fn map(row: &Row<'_>) -> rusqlite::Result<OverrideRequest> {
    Ok(OverrideRequest {
        id: row.get(0)?,
        user_id: row.get(1)?,
        full_name: row.get(2)?,
        username: row.get(3)?,
        action: row.get(4)?,
        reason: row.get(5)?,
        shift_id: row.get(6)?,
        closing_cash_paise: row.get(7)?,
        status: row.get(8)?,
        requested_at: row.get(9)?,
        decided_at: row.get(10)?,
        decided_by_name: row.get(11)?,
        decision_note: row.get(12)?,
    })
}

pub fn insert(
    connection: &Connection,
    user_id: i64,
    action: &str,
    reason: Option<&str>,
    shift_id: Option<i64>,
    closing_cash_paise: Option<i64>,
) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "INSERT INTO attendance_override_requests \
           (user_id, action, reason, shift_id, closing_cash_paise) \
         VALUES (?1, ?2, ?3, ?4, ?5) RETURNING id",
        params![user_id, action, reason, shift_id, closing_cash_paise],
        |row| row.get(0),
    )?)
}

pub fn find(connection: &Connection, id: i64) -> Result<Option<OverrideRequest>, AppError> {
    Ok(connection
        .query_row(&format!("{SELECT} WHERE r.id = ?1"), params![id], map)
        .optional()?)
}

pub fn pending_for_user(connection: &Connection, user_id: i64) -> Result<Option<OverrideRequest>, AppError> {
    Ok(connection
        .query_row(
            &format!("{SELECT} WHERE r.user_id = ?1 AND r.status = 'pending'"),
            params![user_id],
            map,
        )
        .optional()?)
}

/// Pending first, then the last 50 decided ones.
pub fn list(connection: &Connection, pending_only: bool) -> Result<Vec<OverrideRequest>, AppError> {
    let sql = if pending_only {
        format!("{SELECT} WHERE r.status = 'pending' ORDER BY r.requested_at")
    } else {
        format!(
            "{SELECT} ORDER BY (r.status = 'pending') DESC, r.requested_at DESC LIMIT 50"
        )
    };
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], map)?.collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// Compare-and-set from `pending`; false when someone already decided it.
pub fn decide(
    connection: &Connection,
    id: i64,
    status: &str,
    decided_by: i64,
    note: Option<&str>,
) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE attendance_override_requests \
         SET status = ?2, decided_by = ?3, decided_at = datetime('now'), decision_note = ?4 \
         WHERE id = ?1 AND status = 'pending'",
        params![id, status, decided_by, note],
    )? == 1)
}
