//! Per-user search/pick history (migration 061): a doctor's own recent names
//! and drugs rise to the top of their own future suggestions. Never shared
//! across users, and best-effort — a failure here must never block a pick.

use std::path::Path;

use rusqlite::params;

use crate::db;
use crate::errors::AppError;

/// `entity_type` is `"name"` or `"drug"`; enforced again by the table's CHECK.
pub fn record(db_path: &Path, user_id: i64, entity_type: &str, entity_id: i64, query_text: &str) -> Result<(), AppError> {
    let query_text: String = query_text.trim().chars().take(80).collect();
    db::open(db_path)?.execute(
        "INSERT INTO search_history (user_id, entity_type, entity_id, query_text) VALUES (?1, ?2, ?3, ?4)",
        params![user_id, entity_type, entity_id, query_text],
    )?;
    Ok(())
}

/// This user's most recent distinct picks of a kind, newest first.
pub fn recent_ids(db_path: &Path, user_id: i64, entity_type: &str, limit: i64) -> Result<Vec<i64>, AppError> {
    let connection = db::open(db_path)?;
    let mut statement = connection.prepare(
        "SELECT entity_id FROM search_history
         WHERE user_id = ?1 AND entity_type = ?2
         GROUP BY entity_id ORDER BY MAX(selected_at) DESC LIMIT ?3",
    )?;
    let rows = statement.query_map(params![user_id, entity_type, limit], |row| row.get(0))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
