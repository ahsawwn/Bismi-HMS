use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::roster::{RosterEntry, SaveRosterEntry};

const SELECT: &str = "SELECT r.id, r.staff_id, s.name, r.roster_date, r.shift_type, \
     r.start_time, r.end_time, r.notes, r.created_by, r.created_at, r.reminder_sent_at \
     FROM duty_rosters r JOIN staff s ON s.id = r.staff_id";

fn map_row(row: &Row<'_>) -> rusqlite::Result<RosterEntry> {
    Ok(RosterEntry {
        id: row.get(0)?,
        staff_id: row.get(1)?,
        staff_name: row.get(2)?,
        roster_date: row.get(3)?,
        shift_type: row.get(4)?,
        start_time: row.get(5)?,
        end_time: row.get(6)?,
        notes: row.get(7)?,
        created_by: row.get(8)?,
        created_at: row.get(9)?,
        reminder_sent_at: row.get(10)?,
    })
}

fn query(
    connection: &Connection,
    sql: &str,
    args: impl rusqlite::Params,
) -> Result<Vec<RosterEntry>, AppError> {
    let mut statement = connection.prepare(sql)?;
    let rows = statement.query_map(args, map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn find(connection: &Connection, id: i64) -> Result<Option<RosterEntry>, AppError> {
    Ok(connection
        .query_row(&format!("{SELECT} WHERE r.id = ?1"), params![id], map_row)
        .optional()?)
}

pub fn find_for(
    connection: &Connection,
    staff_id: i64,
    date: &str,
) -> Result<Option<RosterEntry>, AppError> {
    Ok(connection
        .query_row(
            &format!("{SELECT} WHERE r.staff_id = ?1 AND r.roster_date = ?2"),
            params![staff_id, date],
            map_row,
        )
        .optional()?)
}

pub fn list_range(
    connection: &Connection,
    from: &str,
    to: &str,
) -> Result<Vec<RosterEntry>, AppError> {
    query(
        connection,
        &format!("{SELECT} WHERE r.roster_date BETWEEN ?1 AND ?2 ORDER BY s.name, r.roster_date"),
        params![from, to],
    )
}

pub fn list_for_staff(
    connection: &Connection,
    staff_id: i64,
    from: &str,
    to: &str,
) -> Result<Vec<RosterEntry>, AppError> {
    query(
        connection,
        &format!("{SELECT} WHERE r.staff_id = ?1 AND r.roster_date BETWEEN ?2 AND ?3 ORDER BY r.roster_date"),
        params![staff_id, from, to],
    )
}

/// Working shifts on the given dates still waiting for their reminder.
pub fn reminder_candidates(
    connection: &Connection,
    dates: &[&str; 2],
) -> Result<Vec<RosterEntry>, AppError> {
    query(
        connection,
        &format!(
            "{SELECT} WHERE r.roster_date IN (?1, ?2) AND r.shift_type != 'off' \
             AND r.start_time IS NOT NULL AND r.reminder_sent_at IS NULL AND s.active = 1"
        ),
        params![dates[0], dates[1]],
    )
}

/// Insert or replace the (staff, date) row. A changed shift type or start
/// time clears `reminder_sent_at` so the moved shift is reminded again.
pub fn upsert(
    connection: &Connection,
    input: &SaveRosterEntry,
    actor_id: i64,
) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO duty_rosters (staff_id, roster_date, shift_type, start_time, end_time, notes, created_by) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) \
         ON CONFLICT (staff_id, roster_date) DO UPDATE SET \
           reminder_sent_at = CASE WHEN duty_rosters.shift_type = excluded.shift_type \
             AND duty_rosters.start_time IS excluded.start_time \
             THEN duty_rosters.reminder_sent_at ELSE NULL END, \
           shift_type = excluded.shift_type, start_time = excluded.start_time, \
           end_time = excluded.end_time, notes = excluded.notes",
        params![
            input.staff_id,
            input.roster_date,
            input.shift_type,
            input.start_time,
            input.end_time,
            input.notes,
            actor_id,
        ],
    )?;
    let id = connection.query_row(
        "SELECT id FROM duty_rosters WHERE staff_id = ?1 AND roster_date = ?2",
        params![input.staff_id, input.roster_date],
        |row| row.get(0),
    )?;
    Ok(id)
}

pub fn delete(connection: &Connection, id: i64) -> Result<bool, AppError> {
    Ok(connection.execute("DELETE FROM duty_rosters WHERE id = ?1", params![id])? > 0)
}

pub fn mark_reminded(connection: &Connection, id: i64) -> Result<(), AppError> {
    connection.execute(
        "UPDATE duty_rosters SET reminder_sent_at = datetime('now') WHERE id = ?1",
        params![id],
    )?;
    Ok(())
}

/// Active staff for the grid: (id, name, role, has a linked account).
pub fn active_staff(connection: &Connection) -> Result<Vec<(i64, String, String, bool)>, AppError> {
    let mut statement = connection.prepare(
        "SELECT s.id, s.name, s.role, EXISTS (SELECT 1 FROM users u WHERE u.staff_id = s.id AND u.active = 1) \
         FROM staff s WHERE s.active = 1 ORDER BY s.name",
    )?;
    let rows = statement.query_map([], |row| {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn staff_is_active(connection: &Connection, staff_id: i64) -> Result<bool, AppError> {
    Ok(connection
        .query_row(
            "SELECT active FROM staff WHERE id = ?1",
            params![staff_id],
            |row| row.get(0),
        )
        .optional()?
        .unwrap_or(false))
}

/// The active user account linked to a staff row through `users.staff_id`.
pub fn user_for_staff(connection: &Connection, staff_id: i64) -> Result<Option<i64>, AppError> {
    Ok(connection
        .query_row(
            "SELECT id FROM users WHERE staff_id = ?1 AND active = 1 ORDER BY id LIMIT 1",
            params![staff_id],
            |row| row.get(0),
        )
        .optional()?)
}
