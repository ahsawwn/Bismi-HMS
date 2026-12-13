//! Drug catalogue picker (`common_drugs`, migrations 037/056/058, plus the
//! FTS5 index and per-user recents from migration 061): brand or generic
//! search with the dose a doctor usually writes, and other brands of the
//! same generic. Generic-only rows (`is_generic_entry = 1`, migration 060)
//! are never returned here — they are not a prescribable brand. Prices
//! never come from here.

use std::collections::HashSet;
use std::path::Path;

use rusqlite::{params, OptionalExtension, Row};
use serde::Serialize;

use super::{clamp_limit, fts_prefix, history, like_escape, search_text};
use crate::db;
use crate::errors::AppError;

const COLUMNS: &str = "id, name, generic_name, form, strength, default_dosage, default_frequency, \
     default_duration_days, default_instructions, COALESCE(pregnancy_safe, 'unknown'), \
     COALESCE(is_preferred, 0), use_count";
const ORDER: &str = "COALESCE(is_preferred, 0) DESC, use_count DESC, name COLLATE NOCASE";
const NOT_GENERIC_ONLY: &str = "active = 1 AND COALESCE(is_generic_entry, 0) = 0";

// Same three, prefixed for the `common_drugs_fts f JOIN common_drugs d` queries below.
const COLUMNS_D: &str = "d.id, d.name, d.generic_name, d.form, d.strength, d.default_dosage, d.default_frequency, \
     d.default_duration_days, d.default_instructions, COALESCE(d.pregnancy_safe, 'unknown'), \
     COALESCE(d.is_preferred, 0), d.use_count";
const ORDER_D: &str = "COALESCE(d.is_preferred, 0) DESC, d.use_count DESC, d.name COLLATE NOCASE";
const NOT_GENERIC_ONLY_D: &str = "d.active = 1 AND COALESCE(d.is_generic_entry, 0) = 0";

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
    /// `recent` (this user picked it before) | `brand` | `generic` | `match`.
    pub reason: String,
}

fn map_row(reason: &'static str) -> impl Fn(&Row<'_>) -> rusqlite::Result<DrugOption> {
    move |row| {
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
            reason: reason.to_string(),
        })
    }
}

/// Brand prefix, generic prefix, or generic-contains. A blank query lists
/// the most used drugs. Order of preference: this user's own recent picks,
/// then brand-name prefix matches, then generic-name prefix matches (every
/// brand of that generic), then a generic-contains fallback.
pub fn search(db_path: &Path, query: Option<String>, user_id: Option<i64>, limit: Option<i64>) -> Result<Vec<DrugOption>, AppError> {
    let limit = clamp_limit(limit, 10);
    let connection = db::open(db_path)?;

    let Some(word) = search_text(query) else {
        let mut statement = connection.prepare(&format!(
            "SELECT {COLUMNS} FROM common_drugs WHERE {NOT_GENERIC_ONLY} ORDER BY {ORDER} LIMIT ?1"
        ))?;
        let rows = statement.query_map(params![limit], map_row("match"))?;
        return Ok(rows.collect::<Result<Vec<_>, _>>()?);
    };

    let mut seen = HashSet::new();
    let mut results = Vec::new();

    // 1. This user's own recent picks matching the query (top 3).
    if let Some(user_id) = user_id {
        for id in history::recent_ids(db_path, user_id, "drug", 50)? {
            if results.len() >= 3 {
                break;
            }
            let row = connection
                .query_row(
                    &format!(
                        "SELECT {COLUMNS} FROM common_drugs
                         WHERE id = ?1 AND {NOT_GENERIC_ONLY}
                           AND (name LIKE ?2 || '%' ESCAPE '\\' OR generic_name LIKE '%' || ?2 || '%' ESCAPE '\\')"
                    ),
                    params![id, like_escape(&word)],
                    map_row("recent"),
                )
                .optional()?;
            if let Some(row) = row {
                if seen.insert(row.id) {
                    results.push(row);
                }
            }
        }
    }

    // 2. Brand-name prefix match via FTS5.
    let mut statement = connection.prepare(&format!(
        "SELECT {COLUMNS_D} FROM common_drugs_fts f JOIN common_drugs d ON d.id = f.rowid
         WHERE f.name MATCH ?1 AND {NOT_GENERIC_ONLY_D} ORDER BY {ORDER_D} LIMIT ?2"
    ))?;
    let rows = statement.query_map(params![fts_prefix(&word), limit * 2], map_row("brand"))?;
    collect_into(&mut results, &mut seen, rows, limit)?;

    // 3. Generic-name prefix match via FTS5 (groups every brand of that generic).
    if (results.len() as i64) < limit {
        let mut statement = connection.prepare(&format!(
            "SELECT {COLUMNS_D} FROM common_drugs_fts f JOIN common_drugs d ON d.id = f.rowid
             WHERE f.generic_name MATCH ?1 AND {NOT_GENERIC_ONLY_D} ORDER BY {ORDER_D} LIMIT ?2"
        ))?;
        let rows = statement.query_map(params![fts_prefix(&word), limit * 2], map_row("generic"))?;
        collect_into(&mut results, &mut seen, rows, limit)?;
    }

    // 4. Fallback: generic name just contains the word anywhere (not only a
    // leading token), for a short query missed by the two prefix passes.
    if (results.len() as i64) < limit.min(10) {
        let mut statement = connection.prepare(&format!(
            "SELECT {COLUMNS} FROM common_drugs
             WHERE {NOT_GENERIC_ONLY} AND generic_name LIKE '%' || ?1 || '%' ESCAPE '\\'
             ORDER BY {ORDER} LIMIT ?2"
        ))?;
        let rows = statement.query_map(params![like_escape(&word), limit * 2], map_row("match"))?;
        collect_into(&mut results, &mut seen, rows, limit)?;
    }

    Ok(results)
}

fn collect_into(
    results: &mut Vec<DrugOption>,
    seen: &mut HashSet<i64>,
    rows: impl Iterator<Item = rusqlite::Result<DrugOption>>,
    limit: i64,
) -> Result<(), AppError> {
    for row in rows {
        let row = row?;
        if results.len() as i64 >= limit {
            break;
        }
        if seen.insert(row.id) {
            results.push(row);
        }
    }
    Ok(())
}

/// Other active brands with the same generic name (case ignored).
pub fn alternatives(db_path: &Path, generic_name: &str) -> Result<Vec<DrugOption>, AppError> {
    let generic = generic_name.trim();
    if generic.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        "SELECT {COLUMNS} FROM common_drugs
         WHERE {NOT_GENERIC_ONLY} AND generic_name = ?1 COLLATE NOCASE ORDER BY {ORDER} LIMIT 20"
    );
    let connection = db::open(db_path)?;
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![generic], map_row("generic"))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// The doctor picked this drug: it rises in later searches, and (with a
/// signed-in user) the pick is remembered in their own search history.
pub fn record_pick(db_path: &Path, id: i64, user_id: Option<i64>, query_text: Option<String>) -> Result<i64, AppError> {
    let connection = db::open(db_path)?;
    let use_count = connection
        .query_row(
            "UPDATE common_drugs SET use_count = use_count + 1 WHERE id = ?1 RETURNING use_count",
            [id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("drug {id}")))?;
    if let Some(user_id) = user_id {
        history::record(db_path, user_id, "drug", id, &query_text.unwrap_or_default())?;
    }
    Ok(use_count)
}
