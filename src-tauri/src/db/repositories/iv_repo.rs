use rusqlite::{params, Connection};

use crate::errors::AppError;
use crate::models::iv::{CreateIvRecording, IvRecording};

const SELECT: &str = "SELECT i.id, i.visit_id, v.patient_id, v.patient_name,
        i.doctor_id, d.name, i.medicine_name, i.dosage, i.frequency, i.reason,
        (SELECT a.id FROM admissions a
          WHERE a.visit_id = i.visit_id AND a.discharged_on IS NULL
          ORDER BY a.id DESC LIMIT 1),
        i.created_by, i.created_at, i.status, i.status_updated_at, i.status_updated_by
     FROM iv_recordings i
     JOIN visits v ON v.id = i.visit_id
     JOIN doctors d ON d.id = i.doctor_id";

fn map(row: &rusqlite::Row<'_>) -> rusqlite::Result<IvRecording> {
    Ok(IvRecording {
        id: row.get(0)?,
        visit_id: row.get(1)?,
        patient_id: row.get(2)?,
        patient_name: row.get(3)?,
        doctor_id: row.get(4)?,
        doctor_name: row.get(5)?,
        medicine_name: row.get(6)?,
        dosage: row.get(7)?,
        frequency: row.get(8)?,
        reason: row.get(9)?,
        admission_id: row.get(10)?,
        created_by: row.get(11)?,
        created_at: row.get(12)?,
        status: row.get(13)?,
        status_updated_at: row.get(14)?,
        status_updated_by: row.get(15)?,
    })
}

pub fn create(
    connection: &Connection,
    input: &CreateIvRecording,
    doctor_id: i64,
    actor: &str,
) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO iv_recordings
           (visit_id, doctor_id, medicine_name, dosage, frequency, reason, created_by)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            input.visit_id,
            doctor_id,
            input.medicine_name.trim(),
            input.dosage.as_deref(),
            input.frequency.as_deref(),
            input.reason.as_deref(),
            actor
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

pub fn find_by_visit(connection: &Connection, visit_id: i64) -> Result<Vec<IvRecording>, AppError> {
    let mut statement =
        connection.prepare(&format!("{SELECT} WHERE i.visit_id = ?1 ORDER BY i.id"))?;
    let rows = statement.query_map(params![visit_id], map)?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn find_by_id(connection: &Connection, id: i64) -> Result<Option<IvRecording>, AppError> {
    use rusqlite::OptionalExtension;
    Ok(connection
        .query_row(&format!("{SELECT} WHERE i.id = ?1"), params![id], map)
        .optional()?)
}

/// Compare-and-set so two phones cannot both move the same order.
pub fn set_status(
    connection: &Connection,
    id: i64,
    from: &str,
    to: &str,
    actor: &str,
) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE iv_recordings
            SET status = ?3, status_updated_at = datetime('now'), status_updated_by = ?4
          WHERE id = ?1 AND status = ?2",
        params![id, from, to, actor],
    )? == 1)
}

pub fn find_by_patient(
    connection: &Connection,
    patient_id: i64,
) -> Result<Vec<IvRecording>, AppError> {
    let mut statement =
        connection.prepare(&format!("{SELECT} WHERE v.patient_id = ?1 ORDER BY i.id DESC"))?;
    let rows = statement.query_map(params![patient_id], map)?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

pub fn list_pending(connection: &Connection) -> Result<Vec<IvRecording>, AppError> {
    let mut statement = connection.prepare(&format!(
        "{SELECT} WHERE i.requires_ipd = 1 AND v.status != 'cancelled'
          AND (SELECT a.id FROM admissions a
                WHERE a.visit_id = i.visit_id AND a.discharged_on IS NULL
                LIMIT 1) IS NULL
         ORDER BY i.created_at, i.id"
    ))?;
    let rows = statement.query_map([], map)?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// The visit's IV slip code, if a slip was ever printed.
pub fn slip_code(connection: &Connection, visit_id: i64) -> Result<Option<String>, AppError> {
    Ok(connection.query_row(
        "SELECT slip_code FROM visits WHERE id = ?1",
        params![visit_id],
        |row| row.get(0),
    )?)
}

/// Sets the code only while none exists. Returns false when another code won
/// the race or the value is already taken by another visit.
pub fn claim_slip_code(
    connection: &Connection,
    visit_id: i64,
    code: &str,
) -> Result<bool, AppError> {
    match connection.execute(
        "UPDATE visits SET slip_code = ?2 WHERE id = ?1 AND slip_code IS NULL",
        params![visit_id, code],
    ) {
        Ok(changed) => Ok(changed == 1),
        Err(rusqlite::Error::SqliteFailure(error, _))
            if error.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            Ok(false)
        }
        Err(error) => Err(error.into()),
    }
}
