use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::consultation::{Consultation, SaveConsultation};

const SELECT: &str = "SELECT c.id, c.visit_id, c.doctor_id, d.name, \
    c.chief_complaints, c.examination_notes, c.diagnosis, c.advice, \
    c.follow_up_on, c.red_flags, c.completed_at, c.created_at \
    FROM consultations c JOIN doctors d ON d.id = c.doctor_id";

fn normalized(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

fn map_row(row: &Row<'_>) -> rusqlite::Result<Consultation> {
    Ok(Consultation {
        id: row.get(0)?,
        visit_id: row.get(1)?,
        doctor_id: row.get(2)?,
        doctor_name: row.get(3)?,
        chief_complaints: row.get(4)?,
        examination_notes: row.get(5)?,
        diagnosis: row.get(6)?,
        advice: row.get(7)?,
        follow_up_on: row.get(8)?,
        red_flags: row.get(9)?,
        completed_at: row.get(10)?,
        created_at: row.get(11)?,
    })
}

pub fn find_by_visit(
    connection: &Connection,
    visit_id: i64,
) -> Result<Option<Consultation>, AppError> {
    let sql = format!("{SELECT} WHERE c.visit_id = ?1");
    Ok(connection
        .query_row(&sql, params![visit_id], map_row)
        .optional()?)
}

/// Returns `None` when a concurrent writer completed the consultation first:
/// the conditional `DO UPDATE` is the final guard, not a pre-transaction check.
///
/// `red_flags` alone is `COALESCE`d against its own stored value on update: no desktop or
/// Flutter UI sends it yet (`SaveConsultation.red_flags` is `#[serde(default)]` precisely so a
/// caller may omit it), so a future partial save that leaves it out must not silently null out
/// a value a caller previously did set. Every other field here is a real, exercised input today
/// and keeps the plain overwrite-on-save behaviour.
pub fn save(
    connection: &Connection,
    input: &SaveConsultation,
    completed_at: Option<&str>,
) -> Result<Option<Consultation>, AppError> {
    let changed = connection.execute(
        "INSERT INTO consultations (visit_id, doctor_id, chief_complaints, \
         examination_notes, diagnosis, advice, follow_up_on, red_flags, completed_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9) \
         ON CONFLICT(visit_id) DO UPDATE SET \
         doctor_id = excluded.doctor_id, \
         chief_complaints = excluded.chief_complaints, \
         examination_notes = excluded.examination_notes, \
         diagnosis = excluded.diagnosis, \
         advice = excluded.advice, \
         follow_up_on = excluded.follow_up_on, \
         red_flags = COALESCE(excluded.red_flags, consultations.red_flags), \
         completed_at = excluded.completed_at \
         WHERE consultations.completed_at IS NULL",
        params![
            input.visit_id,
            input.doctor_id,
            normalized(input.chief_complaints.as_deref()),
            normalized(input.examination_notes.as_deref()),
            normalized(input.diagnosis.as_deref()),
            normalized(input.advice.as_deref()),
            normalized(input.follow_up_on.as_deref()),
            normalized(input.red_flags.as_deref()),
            completed_at,
        ],
    )?;
    if changed == 0 {
        return Ok(None);
    }
    find_by_visit(connection, input.visit_id)
}
