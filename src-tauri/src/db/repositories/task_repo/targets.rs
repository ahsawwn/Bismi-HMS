//! Who a task goes to: recipients, group members, target existence.

use rusqlite::{params, Connection, OptionalExtension};

use crate::errors::AppError;

pub fn add_recipients(connection: &Connection, task_id: i64, users: &[i64]) -> Result<(), AppError> {
    let mut statement = connection
        .prepare("INSERT OR IGNORE INTO staff_task_recipients (task_id, user_id) VALUES (?1, ?2)")?;
    for user in users {
        statement.execute(params![task_id, user])?;
    }
    Ok(())
}

pub fn recipients(connection: &Connection, task_id: i64) -> Result<Vec<i64>, AppError> {
    let mut statement =
        connection.prepare("SELECT user_id FROM staff_task_recipients WHERE task_id = ?1")?;
    let rows = statement.query_map(params![task_id], |row| row.get(0))?;
    Ok(rows.collect::<Result<Vec<i64>, _>>()?)
}

pub fn group_members(connection: &Connection, group_id: i64) -> Result<Vec<i64>, AppError> {
    let mut statement =
        connection.prepare("SELECT user_id FROM staff_group_members WHERE group_id = ?1")?;
    let rows = statement.query_map(params![group_id], |row| row.get(0))?;
    Ok(rows.collect::<Result<Vec<i64>, _>>()?)
}

/// `(group_type, role)` of a group, if it exists.
pub fn group_kind(
    connection: &Connection,
    group_id: i64,
) -> Result<Option<(String, Option<String>)>, AppError> {
    Ok(connection
        .query_row(
            "SELECT group_type, role FROM staff_groups WHERE id = ?1",
            params![group_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?)
}

pub fn exists(connection: &Connection, table: &'static str, id: i64) -> Result<bool, AppError> {
    let sql = format!("SELECT EXISTS(SELECT 1 FROM {table} WHERE id = ?1)");
    Ok(connection.query_row(&sql, params![id], |row| row.get(0))?)
}

