use std::path::Path;

use rusqlite::Connection;

use crate::errors::AppError;

/// SQLite does not accept bound parameters for VACUUM INTO, so the path is
/// escaped by doubling single quotes before it is embedded in the statement.
pub fn vacuum_into(connection: &Connection, destination: &Path) -> Result<(), AppError> {
    let escaped = destination.to_string_lossy().replace('\'', "''");
    connection.execute_batch(&format!("VACUUM INTO '{escaped}'"))?;
    Ok(())
}

pub fn quick_check(connection: &Connection) -> Result<(), AppError> {
    let result: String = connection.query_row("PRAGMA quick_check", [], |row| row.get(0))?;
    if result != "ok" {
        return Err(AppError::InvariantViolated(format!(
            "database integrity check failed: {result}"
        )));
    }
    Ok(())
}
