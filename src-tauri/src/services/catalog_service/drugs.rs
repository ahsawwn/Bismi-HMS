//! Drug catalogue picker (`common_drugs`, migrations 037/056/058): brand or
//! generic search with the dose a doctor usually writes, and other brands of
//! the same generic. Prices never come from here.

use std::path::Path;

use rusqlite::{params, OptionalExtension, Row};
use serde::Serialize;

use super::{clamp_limit, like_escape, search_text};
use crate::db;
use crate::errors::AppError;

const COLUMNS: &str = "id, name, generic_name, form, strength, default_dosage, default_frequency, \
     default_duration_days, default_instructions, COALESCE(pregnancy_safe, 'unknown'), \
     COALESCE(is_preferred, 0), use_count";
const ORDER: &str = "COALESCE(is_preferred, 0) DESC, use_count DESC, name COLLATE NOCASE";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DrugOption {
    pub id: i64,
    pub name: String,
    pub generic_name: Option<String>,
    pub form: Option<String>,
    pub strength: Option<String>,
    pub default_dosage: Option<String>,
    pub default_frequency: Option<String>,
    pub default_duration_days: Option<i64>,
    pub default_instructions: Option<String>,
    /// `safe` | `caution` | `avoid` | `unknown` (catalogue label, advisory only).
    pub pregnancy_safe: String,
    pub is_preferred: bool,
    pub use_count: i64,
}

fn map_row(row: &Row<'_>) -> rusqlite::Result<DrugOption> {
    Ok(DrugOption {
        id: row.get(0)?,
        name: row.get(1)?,
        generic_name: row.get(2)?,
        form: row.get(3)?,
        strength: row.get(4)?,
        default_dosage: row.get(5)?,
        default_frequency: row.get(6)?,
        default_duration_days: row.get(7)?,
        default_instructions: row.get(8)?,
        pregnancy_safe: row.get(9)?,
        is_preferred: row.get::<_, i64>(10)? != 0,
        use_count: row.get(11)?,
    })
}

/// Brand prefix or generic word. A blank query lists the most used drugs.
pub fn search(db_path: &Path, query: Option<String>, limit: Option<i64>) -> Result<Vec<DrugOption>, AppError> {
    let query = search_text(query).map(|text| like_escape(&text)).unwrap_or_default();
    let sql = format!(
        "SELECT {COLUMNS} FROM common_drugs
         WHERE active = 1 AND (?1 = '' OR name LIKE ?1 || '%' ESCAPE '\\'
                OR generic_name LIKE '%' || ?1 || '%' ESCAPE '\\')
         ORDER BY CASE WHEN name LIKE ?1 || '%' ESCAPE '\\' THEN 0 ELSE 1 END, {ORDER}
         LIMIT ?2"
    );
    let connection = db::open(db_path)?;
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![query, clamp_limit(limit, 10)], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Other active brands with the same generic name (case ignored).
pub fn alternatives(db_path: &Path, generic_name: &str) -> Result<Vec<DrugOption>, AppError> {
    let generic = generic_name.trim();
    if generic.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        "SELECT {COLUMNS} FROM common_drugs
         WHERE active = 1 AND generic_name = ?1 COLLATE NOCASE ORDER BY {ORDER} LIMIT 20"
    );
    let connection = db::open(db_path)?;
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![generic], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// The doctor picked this drug: it rises in later searches.
pub fn record_pick(db_path: &Path, id: i64) -> Result<i64, AppError> {
    db::open(db_path)?
        .query_row(
            "UPDATE common_drugs SET use_count = use_count + 1 WHERE id = ?1 RETURNING use_count",
            [id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("drug {id}")))
}
