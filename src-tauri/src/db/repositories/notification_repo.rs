use rusqlite::{params, Connection, Row};

use crate::errors::AppError;
use crate::models::notification::{CreateDoctorNotification, DoctorNotification};

const COLUMNS: &str = "id, doctor_id, token_id, kind, title, body, read_at, created_at";

fn map_row(row: &Row<'_>) -> rusqlite::Result<DoctorNotification> {
    Ok(DoctorNotification {
        id: row.get(0)?,
        doctor_id: row.get(1)?,
        token_id: row.get(2)?,
        kind: row.get(3)?,
        title: row.get(4)?,
        body: row.get(5)?,
        read_at: row.get(6)?,
        created_at: row.get(7)?,
    })
}

pub fn create(
    connection: &Connection,
    input: &CreateDoctorNotification,
) -> Result<DoctorNotification, AppError> {
    connection.execute(
        "INSERT INTO doctor_notifications (doctor_id, token_id, kind, title, body) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            input.doctor_id,
            input.token_id,
            input.kind,
            input.title,
            input.body
        ],
    )?;
    let id = connection.last_insert_rowid();
    Ok(connection.query_row(
        &format!("SELECT {COLUMNS} FROM doctor_notifications WHERE id = ?1"),
        params![id],
        map_row,
    )?)
}

pub fn list_for_doctor(
    connection: &Connection,
    doctor_id: i64,
) -> Result<Vec<DoctorNotification>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM doctor_notifications WHERE doctor_id = ?1 \
         ORDER BY created_at DESC, id DESC LIMIT 50"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![doctor_id], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn mark_read(connection: &Connection, id: i64, doctor_id: i64) -> Result<bool, AppError> {
    let changed = connection.execute(
        "UPDATE doctor_notifications SET read_at = datetime('now') \
         WHERE id = ?1 AND doctor_id = ?2 AND read_at IS NULL",
        params![id, doctor_id],
    )?;
    Ok(changed > 0)
}
