//! SQL for `saved_documents` (migration 040). Paths are relative to
//! `documents/patients/`; the bytes live on disk, never in the database.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::document::{RecentDocument, SavedDocument};

const SELECT: &str = "SELECT d.id, d.patient_id, d.visit_id, d.kind, d.ref_table, d.ref_id,
        d.file_path, d.size_bytes, d.created_at, u.display_name
   FROM saved_documents d
   LEFT JOIN users u ON u.id = d.created_by";

fn map(row: &Row<'_>) -> rusqlite::Result<SavedDocument> {
    let file_path: String = row.get(6)?;
    let file_name = file_path.rsplit('/').next().unwrap_or(&file_path).to_string();
    Ok(SavedDocument {
        id: row.get(0)?,
        patient_id: row.get(1)?,
        visit_id: row.get(2)?,
        kind: row.get(3)?,
        ref_table: row.get(4)?,
        ref_id: row.get(5)?,
        file_path,
        file_name,
        size_bytes: row.get(7)?,
        created_at: row.get(8)?,
        created_by_name: row.get(9)?,
    })
}

pub struct NewDocument<'a> {
    pub patient_id: i64,
    pub visit_id: Option<i64>,
    pub kind: &'a str,
    pub ref_table: &'a str,
    pub ref_id: i64,
    pub file_path: &'a str,
    pub size_bytes: i64,
    pub created_by: i64,
}

/// Same file path = the same kind + ref regenerated today: the row is
/// refreshed in place, so the library never lists a file twice.
pub fn upsert(conn: &Connection, doc: &NewDocument<'_>) -> Result<i64, AppError> {
    conn.execute(
        "INSERT INTO saved_documents
           (patient_id, visit_id, kind, ref_table, ref_id, file_path, size_bytes, created_by)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(file_path) DO UPDATE SET
           size_bytes = excluded.size_bytes, visit_id = excluded.visit_id,
           created_by = excluded.created_by, created_at = datetime('now')",
        params![
            doc.patient_id, doc.visit_id, doc.kind, doc.ref_table, doc.ref_id,
            doc.file_path, doc.size_bytes, doc.created_by
        ],
    )?;
    Ok(conn.query_row(
        "SELECT id FROM saved_documents WHERE file_path = ?1",
        params![doc.file_path],
        |row| row.get(0),
    )?)
}

pub fn find(conn: &Connection, id: i64) -> Result<Option<SavedDocument>, AppError> {
    Ok(conn
        .query_row(&format!("{SELECT} WHERE d.id = ?1"), params![id], map)
        .optional()?)
}

pub fn list_for_patient(conn: &Connection, patient_id: i64, kind: Option<&str>) -> Result<Vec<SavedDocument>, AppError> {
    let sql = format!(
        "{SELECT} WHERE d.patient_id = ?1 AND (?2 IS NULL OR d.kind = ?2)
          ORDER BY d.created_at DESC, d.id DESC"
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(params![patient_id, kind], map)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn list_for_visit(conn: &Connection, visit_id: i64) -> Result<Vec<SavedDocument>, AppError> {
    let sql = format!("{SELECT} WHERE d.visit_id = ?1 ORDER BY d.created_at DESC, d.id DESC");
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(params![visit_id], map)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn delete(conn: &Connection, id: i64) -> Result<(), AppError> {
    conn.execute("DELETE FROM saved_documents WHERE id = ?1", params![id])?;
    Ok(())
}

/// `(patient_id, visit_id)` behind a reference row (a walk-in visit has no patient).
pub type Owner = (Option<i64>, Option<i64>);

/// The owner of a reference row; `None` when the row is missing.
pub fn owner_of(conn: &Connection, table: &str, id: i64) -> Result<Option<Owner>, AppError> {
    let sql = match table {
        "visit" => "SELECT patient_id, id FROM visits WHERE id = ?1",
        "patient" => "SELECT id, NULL FROM patients WHERE id = ?1",
        "ultrasound_report" => "SELECT patient_id, visit_id FROM ultrasound_reports WHERE id = ?1",
        "lab_order" => "SELECT v.patient_id, v.id FROM lab_orders o JOIN visits v ON v.id = o.visit_id WHERE o.id = ?1",
        "surgery" => "SELECT v.patient_id, v.id FROM surgeries s JOIN visits v ON v.id = s.visit_id WHERE s.id = ?1",
        "blood_request" => "SELECT v.patient_id, v.id FROM blood_requests r JOIN visits v ON v.id = r.visit_id WHERE r.id = ?1",
        "transfusion" => "SELECT v.patient_id, v.id FROM transfusions t JOIN visits v ON v.id = t.visit_id WHERE t.id = ?1",
        _ => return Ok(None),
    };
    Ok(conn.query_row(sql, params![id], |row| Ok((row.get(0)?, row.get(1)?))).optional()?)
}

/// The newest [limit] rows across every patient, with the patient's name.
pub fn list_recent(conn: &Connection, limit: i64) -> Result<Vec<RecentDocument>, AppError> {
    let sql = "SELECT d.id, d.patient_id, d.visit_id, d.kind, d.ref_table, d.ref_id,
                      d.file_path, d.size_bytes, d.created_at, u.display_name, p.name
                 FROM saved_documents d
                 LEFT JOIN users u ON u.id = d.created_by
                 LEFT JOIN patients p ON p.id = d.patient_id
                ORDER BY d.created_at DESC, d.id DESC
                LIMIT ?1";
    let mut statement = conn.prepare(sql)?;
    let rows = statement.query_map(params![limit], |row| {
        Ok(RecentDocument { document: map(row)?, patient_name: row.get(10)? })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}
