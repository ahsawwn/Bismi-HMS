//! Review gate for lab-test interpretation text (migration 053,
//! `lab_test_interpretations`). The plan's intent: interpretation text must
//! never render in a report until a medical director has explicitly
//! reviewed it through `review`, which stamps `reviewed_at`/
//! `reviewed_by_doctor_id`. `reviewed_for` is the only reader a report may
//! use, and it excludes every row that has not been reviewed.
//!
//! This ships with zero reviewed rows: the 053 seed and migration 066's own
//! seed both leave `reviewed_at NULL` on purpose. There is deliberately no
//! bulk "mark all reviewed" shortcut here.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::lab::LabInterpretation;
use crate::services::audit_service;

// No production caller yet: Task 8 of the premium-documents plan wires
// `reviewed_for` into an existing report-data response. Not dead code —
// see the test module for both callers.
#[allow(dead_code)]
const COLUMNS: &str = "id, lab_test_id, flag, short_meaning, long_meaning, severity, \
     reviewed_by_doctor_id, reviewed_at";

/// Only rows a medical director has reviewed (`reviewed_at IS NOT NULL`).
/// Never add a path that reads interpretation text any other way.
#[allow(dead_code)]
pub fn reviewed_for(
    connection: &Connection,
    test_ids: &[i64],
) -> Result<Vec<LabInterpretation>, AppError> {
    if test_ids.is_empty() {
        return Ok(Vec::new());
    }

    let placeholders = test_ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let sql = format!(
        "SELECT {COLUMNS} FROM lab_test_interpretations \
         WHERE reviewed_at IS NOT NULL AND lab_test_id IN ({placeholders}) \
         ORDER BY lab_test_id, flag"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(rusqlite::params_from_iter(test_ids.iter()), map_row)?;

    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

#[allow(dead_code)]
fn map_row(row: &Row<'_>) -> rusqlite::Result<LabInterpretation> {
    Ok(LabInterpretation {
        id: row.get(0)?,
        lab_test_id: row.get(1)?,
        flag: row.get(2)?,
        short_meaning: row.get(3)?,
        long_meaning: row.get(4)?,
        severity: row.get(5)?,
        reviewed_by_doctor_id: row.get(6)?,
        reviewed_at: row.get(7)?,
    })
}

/// Stamps the review that unlocks this row for `reviewed_for`. Admin-only at
/// the command layer; `reviewer_doctor_id` names the medical director who
/// actually reviewed the wording (named in the audit summary text), while
/// `actor_username` — the real caller, same as every other
/// `audit_service::record_in` call site in this codebase — is the audit
/// row's `actor`.
pub fn review(
    connection: &Connection,
    id: i64,
    reviewer_doctor_id: i64,
    actor_username: &str,
) -> Result<(), AppError> {
    let doctor_name: Option<String> = connection
        .query_row(
            "SELECT name FROM doctors WHERE id = ?1",
            params![reviewer_doctor_id],
            |row| row.get(0),
        )
        .optional()?;
    let doctor_name =
        doctor_name.ok_or_else(|| AppError::Validation("reviewer doctor not found".into()))?;

    let short_meaning: Option<String> = connection
        .query_row(
            "SELECT short_meaning FROM lab_test_interpretations WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()?;
    let short_meaning = short_meaning
        .ok_or_else(|| AppError::NotFound(format!("lab test interpretation {id}")))?;

    let changed = connection.execute(
        "UPDATE lab_test_interpretations \
         SET reviewed_by_doctor_id = ?1, reviewed_at = datetime('now') \
         WHERE id = ?2",
        params![reviewer_doctor_id, id],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("lab test interpretation {id}")));
    }

    audit_service::record_in(
        connection,
        "lab.interpretation.review",
        "lab_test_interpretation",
        Some(&id.to_string()),
        &format!("\"{short_meaning}\" reviewed by Dr. {doctor_name}"),
        Some(actor_username),
    )
}

#[cfg(test)]
#[path = "interpretations_tests.rs"]
mod tests;
