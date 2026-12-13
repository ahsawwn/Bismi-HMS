//! Patient name autocomplete (`pakistani_names`, migration 057; FTS5 index +
//! per-user recents from migration 061): common first names by prefix, so
//! reception spells them the same way every time.

use std::collections::HashSet;
use std::path::Path;

use rusqlite::{params, OptionalExtension, Row};
use serde::Serialize;

use super::{clamp_limit, fts_prefix, history, like_escape, search_text};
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
    /// `recent` (this user picked it before) | `match` (prefix/substring hit).
    pub reason: String,
}

fn map_row(reason: &'static str) -> impl Fn(&Row<'_>) -> rusqlite::Result<NameSuggestion> {
    move |row| {
        Ok(NameSuggestion {
            id: row.get(0)?,
            name: row.get(1)?,
            gender: row.get(2)?,
            name_type: row.get(3)?,
            frequency: row.get(4)?,
            reason: reason.to_string(),
        })
    }
}

const COLUMNS: &str = "id, name, gender, name_type, frequency";

/// Names starting with the last word typed (so "Muhammad Al" suggests "Ali").
/// `gender` is `male`/`female`; anything else matches both. A blank query
/// (the empty-state before typing) returns the most-used names, so the
/// dropdown has something to show before the first keystroke.
pub fn search(
    db_path: &Path,
    query: Option<String>,
    gender: Option<String>,
    user_id: Option<i64>,
    limit: Option<i64>,
) -> Result<Vec<NameSuggestion>, AppError> {
    let gender = gender.filter(|value| value == "male" || value == "female");
    let limit = clamp_limit(limit, 8);
    let connection = db::open(db_path)?;

    let last_word = search_text(query)
        .map(|text| text.split_whitespace().last().unwrap_or_default().to_string())
        .filter(|word| !word.is_empty());

    let Some(word) = last_word else {
        let mut statement = connection.prepare(
            "SELECT id, name, gender, name_type, frequency FROM pakistani_names
             WHERE COALESCE(active, 1) = 1 AND (?1 IS NULL OR gender IS NULL OR gender = ?1)
             ORDER BY frequency DESC, name LIMIT ?2",
        )?;
        let rows = statement.query_map(params![gender, limit], map_row("match"))?;
        return Ok(rows.collect::<Result<Vec<_>, _>>()?);
    };

    let mut seen = HashSet::new();
    let mut results = Vec::new();

    // 1. This user's own recent picks matching the prefix (top 3).
    if let Some(user_id) = user_id {
        let recent_ids = history::recent_ids(db_path, user_id, "name", 50)?;
        for id in recent_ids {
            if results.len() >= 3 {
                break;
            }
            let row = connection
                .query_row(
                    &format!(
                        "SELECT {COLUMNS} FROM pakistani_names
                         WHERE id = ?1 AND COALESCE(active, 1) = 1
                           AND LOWER(name) LIKE LOWER(?2) || '%' ESCAPE '\\'
                           AND (?3 IS NULL OR gender IS NULL OR gender = ?3)"
                    ),
                    params![id, like_escape(&word), gender],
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

    // 2. FTS5 prefix match, most-used first.
    let mut statement = connection.prepare(
        "SELECT n.id, n.name, n.gender, n.name_type, n.frequency FROM pakistani_names_fts f
         JOIN pakistani_names n ON n.id = f.rowid
         WHERE f.name MATCH ?1 AND COALESCE(n.active, 1) = 1
           AND (?2 IS NULL OR n.gender IS NULL OR n.gender = ?2)
         ORDER BY n.frequency DESC, n.name LIMIT ?3",
    )?;
    let rows = statement.query_map(params![fts_prefix(&word), gender, limit * 2], map_row("match"))?;
    for row in rows {
        let row = row?;
        if results.len() as i64 >= limit {
            break;
        }
        if seen.insert(row.id) {
            results.push(row);
        }
    }

    // 3. Still short: fall back to a plain substring LIKE (handles a typo or
    // a middle word FTS5's prefix match on the first token would miss).
    if (results.len() as i64) < limit.min(10) {
        let mut statement = connection.prepare(&format!(
            "SELECT {COLUMNS} FROM pakistani_names
             WHERE COALESCE(active, 1) = 1 AND LOWER(name) LIKE '%' || LOWER(?1) || '%' ESCAPE '\\'
               AND (?2 IS NULL OR gender IS NULL OR gender = ?2)
             ORDER BY frequency DESC, name LIMIT ?3"
        ))?;
        let rows = statement.query_map(params![like_escape(&word), gender, limit * 2], map_row("match"))?;
        for row in rows {
            let row = row?;
            if results.len() as i64 >= limit {
                break;
            }
            if seen.insert(row.id) {
                results.push(row);
            }
        }
    }

    Ok(results)
}
