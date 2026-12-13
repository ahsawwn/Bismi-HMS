//! Consult text library: short phrases doctors pick for complaints, examination,
//! diagnosis, advice and follow-up notes. Ordered by how often they are used;
//! a completed consult counts every line that matches a library phrase exactly.

use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::Serialize;

use super::{clamp_limit, like_escape, search_text};
use crate::db;
use crate::errors::AppError;
use crate::models::consultation::SaveConsultation;

pub const CATEGORIES: [&str; 5] = ["complaint", "examination", "diagnosis", "advice", "followup_note"];
const COLUMNS: &str = "id, category, text, specialty, frequency, created_at, active";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    pub id: i64,
    pub category: String,
    pub text: String,
    pub specialty: Option<String>,
    pub frequency: i64,
    pub created_at: String,
    pub active: bool,
}

fn map_row(row: &Row<'_>) -> rusqlite::Result<Suggestion> {
    Ok(Suggestion {
        id: row.get(0)?,
        category: row.get(1)?,
        text: row.get(2)?,
        specialty: row.get(3)?,
        frequency: row.get(4)?,
        created_at: row.get(5)?,
        active: row.get::<_, i64>(6)? != 0,
    })
}

fn check_category(category: &str) -> Result<(), AppError> {
    if CATEGORIES.contains(&category) {
        return Ok(());
    }
    Err(AppError::Validation(format!("category must be one of {}", CATEGORIES.join(", "))))
}

/// Active phrases of one category, best first. A specialty also returns the
/// phrases meant for everyone (NULL specialty); a query matches anywhere.
pub fn list(
    db_path: &Path,
    category: &str,
    specialty: Option<String>,
    query: Option<String>,
    limit: Option<i64>,
) -> Result<Vec<Suggestion>, AppError> {
    check_category(category)?;
    let pattern = format!("%{}%", like_escape(&search_text(query).unwrap_or_default()));
    let sql = format!(
        "SELECT {COLUMNS} FROM consult_suggestions
         WHERE active = 1 AND category = ?1
           AND (?2 IS NULL OR specialty IS NULL OR specialty = ?2)
           AND text LIKE ?3 ESCAPE '\\'
         ORDER BY frequency DESC, text COLLATE NOCASE LIMIT ?4"
    );
    let connection = db::open(db_path)?;
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(
        params![category, search_text(specialty), pattern, clamp_limit(limit, 20)],
        map_row,
    )?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Adds a phrase (or revives the same text, case ignored) and returns it.
pub fn create(
    db_path: &Path,
    category: &str,
    text: &str,
    specialty: Option<String>,
    user_id: i64,
) -> Result<Suggestion, AppError> {
    check_category(category)?;
    let text = text.trim();
    if text.chars().count() < 2 || text.chars().count() > 200 {
        return Err(AppError::Validation("a suggestion must be 2-200 characters".into()));
    }
    let connection = db::open(db_path)?;
    let existing: Option<i64> = connection
        .query_row(
            "SELECT id FROM consult_suggestions WHERE category = ?1 AND text = ?2 COLLATE NOCASE",
            params![category, text],
            |row| row.get(0),
        )
        .optional()?;
    let id = match existing {
        Some(id) => {
            connection.execute("UPDATE consult_suggestions SET active = 1 WHERE id = ?1", [id])?;
            id
        }
        None => {
            connection.execute(
                "INSERT INTO consult_suggestions (category, text, specialty, frequency, created_by)
                 VALUES (?1, ?2, ?3, 0, ?4)",
                params![category, text, search_text(specialty), user_id],
            )?;
            connection.last_insert_rowid()
        }
    };
    let sql = format!("SELECT {COLUMNS} FROM consult_suggestions WHERE id = ?1");
    Ok(connection.query_row(&sql, [id], map_row)?)
}

/// A phrase was picked: count it. Returns the new count.
pub fn record_pick(db_path: &Path, id: i64) -> Result<i64, AppError> {
    db::open(db_path)?
        .query_row(
            "UPDATE consult_suggestions SET frequency = frequency + 1 WHERE id = ?1 RETURNING frequency",
            [id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("suggestion {id}")))
}

/// On a completed consult, count each line or comma part that is already a
/// library phrase. New text is never added here: free text may name the patient.
pub fn learn_in(connection: &Connection, input: &SaveConsultation) -> Result<(), AppError> {
    let fields = [
        ("complaint", &input.chief_complaints),
        ("examination", &input.examination_notes),
        ("diagnosis", &input.diagnosis),
        ("advice", &input.advice),
    ];
    for (category, value) in fields {
        let Some(value) = value else { continue };
        for part in value.split(['\n', ',', ';']).map(str::trim).filter(|part| part.len() >= 2) {
            connection.execute(
                "UPDATE consult_suggestions SET frequency = frequency + 1
                 WHERE active = 1 AND category = ?1 AND text = ?2 COLLATE NOCASE",
                params![category, part],
            )?;
        }
    }
    Ok(())
}
