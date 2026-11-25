use rusqlite::Connection;

use crate::errors::AppError;

const INIT_SQL: &str = include_str!("migrations/001_init.sql");
const CURRENT_VERSION: u32 = 1;

pub fn run(connection: &mut Connection) -> Result<(), AppError> {
    let version: u32 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;

    if version >= CURRENT_VERSION {
        return Ok(());
    }

    let transaction = connection.transaction()?;
    transaction.execute_batch(INIT_SQL)?;
    transaction.pragma_update(None, "user_version", CURRENT_VERSION)?;
    transaction.commit()?;

    Ok(())
}
