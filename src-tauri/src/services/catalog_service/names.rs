//! Patient name autocomplete (`pakistani_names`, migration 057): common first
//! names by prefix, so reception spells them the same way every time.

use std::path::Path;

use rusqlite::{params, Row};
use serde::Serialize;

use super::{clamp_limit, like_escape, search_text};
use crate::db;
use crate::errors::AppError;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NameSuggestion {
    pub id: i64,
    pub name: String,
    pub gender: Option<String>,
    pub name_type: Option<String>,
    pub frequency: i64,
}

fn map_row(row: &Row<'_>) -> rusqlite::Result<NameSuggestion> {
    Ok(NameSuggestion {
        id: row.get(0)?,
        name: row.get(1)?,
        gender: row.get(2)?,
        name_type: row.get(3)?,
        frequency: row.get(4)?,
    })
}

/// Names starting with the last word typed (so "Muhammad Al" suggests "Ali").
/// `gender` is `male`/`female`; anything else matches both.
pub fn search(
    db_path: &Path,
    query: Option<String>,
    gender: Option<String>,
    limit: Option<i64>,
) -> Result<Vec<NameSuggestion>, AppError> {
    let Some(query) = search_text(query) else { return Ok(Vec::new()) };
    let last_word = query.split_whitespace().last().unwrap_or_default();
    if last_word.chars().count() < 2 {
        return Ok(Vec::new());
    }
    let gender = gender.filter(|value| value == "male" || value == "female");
    let connection = db::open(db_path)?;
    let mut statement = connection.prepare(
        "SELECT id, name, gender, name_type, frequency FROM pakistani_names
         WHERE COALESCE(active, 1) = 1 AND LOWER(name) LIKE LOWER(?1) || '%' ESCAPE '\\'
           AND (?2 IS NULL OR gender IS NULL OR gender = ?2)
         ORDER BY frequency DESC, name LIMIT ?3",
    )?;
    let rows = statement.query_map(
        params![like_escape(last_word), gender, clamp_limit(limit, 8)],
        map_row,
    )?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
