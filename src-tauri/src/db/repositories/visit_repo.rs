use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::patient::Patient;
use crate::models::visit::{
    CreateVisit, CreateVisitCharge, Visit, VisitCharge, VisitDetail,
};

const SUMMARY_SELECT: &str =
    "SELECT v.id, v.shift_id, v.patient_id, v.patient_name, v.patient_phone, \
     v.patient_age, v.patient_gender, v.doctor_id, d.name, v.status, \
     v.invoice_number, v.invoice_generated_at, v.notes, v.created_at, \
     COALESCE(SUM(c.amount_paise), 0) \
     FROM visits v \
     LEFT JOIN doctors d ON d.id = v.doctor_id \
     LEFT JOIN visit_charges c ON c.visit_id = v.id";

fn map_summary(row: &Row<'_>) -> rusqlite::Result<Visit> {
    Ok(Visit {
        id: row.get(0)?,
        shift_id: row.get(1)?,
        patient_id: row.get(2)?,
        patient_name: row.get(3)?,
        patient_phone: row.get(4)?,
        patient_age: row.get(5)?,
        patient_gender: row.get(6)?,
        doctor_id: row.get(7)?,
        doctor_name: row.get(8)?,
        status: row.get(9)?,
        invoice_number: row.get(10)?,
        invoice_generated_at: row.get(11)?,
        notes: row.get(12)?,
        created_at: row.get(13)?,
        total_paise: row.get(14)?,
    })
}

fn map_charge(row: &Row<'_>) -> rusqlite::Result<VisitCharge> {
    Ok(VisitCharge {
        id: row.get(0)?,
        visit_id: row.get(1)?,
        category: row.get(2)?,
        description: row.get(3)?,
        amount_paise: row.get(4)?,
        paid_method: row.get(5)?,
        created_at: row.get(6)?,
    })
}

pub fn list(connection: &Connection) -> Result<Vec<Visit>, AppError> {
    let sql = format!("{SUMMARY_SELECT} GROUP BY v.id ORDER BY v.id DESC LIMIT 500");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], map_summary)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn list_invoices(connection: &Connection) -> Result<Vec<Visit>, AppError> {
    let sql = format!(
        "{SUMMARY_SELECT} WHERE v.invoice_number IS NOT NULL \
         GROUP BY v.id ORDER BY v.invoice_generated_at DESC, v.id DESC LIMIT 500"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], map_summary)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn list_for_shift(connection: &Connection, shift_id: i64) -> Result<Vec<Visit>, AppError> {
    let sql = format!("{SUMMARY_SELECT} WHERE v.shift_id = ?1 GROUP BY v.id ORDER BY v.id DESC");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![shift_id], map_summary)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn find_summary(connection: &Connection, id: i64) -> Result<Option<Visit>, AppError> {
    let sql = format!("{SUMMARY_SELECT} WHERE v.id = ?1 GROUP BY v.id");
    Ok(connection.query_row(&sql, params![id], map_summary).optional()?)
}

pub fn find_detail(connection: &Connection, id: i64) -> Result<Option<VisitDetail>, AppError> {
    let Some(visit) = find_summary(connection, id)? else {
        return Ok(None);
    };
    let mut statement = connection.prepare(
        "SELECT id, visit_id, category, description, amount_paise, paid_method, created_at \
         FROM visit_charges WHERE visit_id = ?1 ORDER BY id",
    )?;
    let charges = statement
        .query_map(params![id], map_charge)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Some(VisitDetail { visit, charges }))
}

pub fn create(
    connection: &Connection,
    input: &CreateVisit,
    patient: &Patient,
) -> Result<Visit, AppError> {
    connection.execute(
        "INSERT INTO visits (shift_id, patient_id, patient_name, patient_phone, patient_age, \
         patient_gender, doctor_id, notes) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            input.shift_id,
            patient.id,
            patient.name.trim(),
            patient.phone,
            patient.age_years,
            patient.gender,
            input.doctor_id,
            input.notes
        ],
    )?;
    find_summary(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("created visit".into()))
}

pub fn set_status(connection: &Connection, id: i64, status: &str) -> Result<Visit, AppError> {
    connection.execute(
        "UPDATE visits SET status = ?2 WHERE id = ?1",
        params![id, status],
    )?;
    find_summary(connection, id)?.ok_or_else(|| AppError::NotFound(format!("visit {id}")))
}

pub fn add_charge(
    connection: &Connection,
    input: &CreateVisitCharge,
) -> Result<VisitCharge, AppError> {
    connection.execute(
        "INSERT INTO visit_charges (visit_id, category, description, amount_paise, paid_method) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            input.visit_id,
            input.category,
            input.description.trim(),
            input.amount_paise,
            input.paid_method
        ],
    )?;
    find_charge(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("created charge".into()))
}

pub fn find_charge(connection: &Connection, id: i64) -> Result<Option<VisitCharge>, AppError> {
    Ok(connection
        .query_row(
            "SELECT id, visit_id, category, description, amount_paise, paid_method, created_at \
             FROM visit_charges WHERE id = ?1",
            params![id],
            map_charge,
        )
        .optional()?)
}

pub fn delete_charge(connection: &Connection, id: i64) -> Result<bool, AppError> {
    Ok(connection.execute("DELETE FROM visit_charges WHERE id = ?1", params![id])? > 0)
}

pub fn delete_visit(connection: &Connection, id: i64) -> Result<bool, AppError> {
    Ok(connection.execute("DELETE FROM visits WHERE id = ?1", params![id])? > 0)
}

pub fn status(connection: &Connection, id: i64) -> Result<Option<String>, AppError> {
    Ok(connection
        .query_row("SELECT status FROM visits WHERE id = ?1", params![id], |row| row.get(0))
        .optional()?)
}

pub fn shift_closed(connection: &Connection, visit_id: i64) -> Result<Option<bool>, AppError> {
    Ok(connection
        .query_row(
            "SELECT s.closed_at IS NOT NULL FROM visits v \
             JOIN shifts s ON s.id = v.shift_id WHERE v.id = ?1",
            params![visit_id],
            |row| row.get(0),
        )
        .optional()?)
}

pub fn shift_is_open(connection: &Connection, shift_id: i64) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT closed_at IS NULL FROM shifts WHERE id = ?1",
        params![shift_id],
        |row| row.get(0),
    )?)
}

pub fn doctor_active(connection: &Connection, doctor_id: i64) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT active != 0 FROM doctors WHERE id = ?1",
        params![doctor_id],
        |row| row.get(0),
    )?)
}

pub fn business_date(connection: &Connection, visit_id: i64) -> Result<Option<String>, AppError> {
    Ok(connection
        .query_row(
            "SELECT s.business_date FROM visits v \
             JOIN shifts s ON s.id = v.shift_id WHERE v.id = ?1",
            params![visit_id],
            |row| row.get(0),
        )
        .optional()?)
}

pub fn invoice_count_for_day(connection: &Connection, day: &str) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(*) FROM visits v \
         JOIN shifts s ON s.id = v.shift_id \
         WHERE s.business_date = ?1 AND v.invoice_number IS NOT NULL",
        params![day],
        |row| row.get(0),
    )?)
}

pub fn set_completed_with_invoice(
    connection: &Connection,
    id: i64,
    invoice_number: &str,
    generated_at: &str,
) -> Result<Visit, AppError> {
    connection.execute(
        "UPDATE visits SET status = 'completed', invoice_number = ?2, \
         invoice_generated_at = ?3 WHERE id = ?1",
        params![id, invoice_number, generated_at],
    )?;
    find_summary(connection, id)?.ok_or_else(|| AppError::NotFound(format!("visit {id}")))
}
