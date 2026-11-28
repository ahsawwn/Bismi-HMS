use rusqlite::{params, Connection};

use crate::errors::AppError;

/// Atomically consumes the next invoice suffix for a business date. The row is
/// created on first issue and never decreases, so deleting a visit cannot free
/// a number for reuse. The caller must already be inside a transaction.
pub fn next_number(connection: &Connection, business_date: &str) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO invoice_sequences (business_date, last_seq) VALUES (?1, 1) \
         ON CONFLICT (business_date) DO UPDATE SET last_seq = last_seq + 1",
        params![business_date],
    )?;
    Ok(connection.query_row(
        "SELECT last_seq FROM invoice_sequences WHERE business_date = ?1",
        params![business_date],
        |row| row.get(0),
    )?)
}
