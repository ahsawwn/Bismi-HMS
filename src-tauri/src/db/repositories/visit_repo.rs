use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::patient::Patient;
use crate::models::payment::charge_status;
use crate::models::visit::{CreateVisit, CreateVisitCharge, Visit, VisitCharge, VisitDetail};

const SUMMARY_SELECT: &str =
    "SELECT v.id, v.shift_id, v.patient_id, v.patient_name, v.patient_phone, \
     v.patient_age, v.patient_gender, v.doctor_id, d.name, v.status, \
     v.invoice_number, v.invoice_generated_at, v.notes, v.created_at, \
     COALESCE(SUM(CASE WHEN c.voided_at IS NULL THEN c.amount_paise ELSE 0 END), 0), \
     (SELECT p.cnic FROM patients p WHERE p.id = v.patient_id), v.visit_type \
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
        patient_cnic: row.get(15)?,
        visit_type: row.get(16)?,
    })
}

/// The two ledger columns read every payment row: a reversal is a negative row,
/// so the plain sum is the money still held for the charge.
pub(crate) const CHARGE_COLUMNS: &str =
    "c.id, c.visit_id, c.category, c.description, c.amount_paise, c.created_at, \
     c.voided_at, c.voided_reason, \
     (SELECT COALESCE(SUM(p.amount_paise), 0) FROM payments p WHERE p.charge_id = c.id), \
     (SELECT group_concat(method) FROM (SELECT p.method AS method FROM payments p \
        WHERE p.charge_id = c.id GROUP BY p.method \
        HAVING SUM(p.amount_paise) > 0 ORDER BY MIN(p.id)))";

pub(crate) fn map_charge(row: &Row<'_>) -> rusqlite::Result<VisitCharge> {
    let amount_paise: i64 = row.get(4)?;
    let voided_at: Option<String> = row.get(6)?;
    let paid_paise: i64 = row.get(8)?;
    let methods: Option<String> = row.get(9)?;
    Ok(VisitCharge {
        id: row.get(0)?,
        visit_id: row.get(1)?,
        category: row.get(2)?,
        description: row.get(3)?,
        amount_paise,
        created_at: row.get(5)?,
        status: charge_status(amount_paise, paid_paise, voided_at.is_some()),
        voided_at,
        voided_reason: row.get(7)?,
        paid_paise,
        balance_paise: amount_paise - paid_paise,
        methods: methods
            .map(|list| list.split(',').map(str::to_owned).collect())
            .unwrap_or_default(),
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
    Ok(connection
        .query_row(&sql, params![id], map_summary)
        .optional()?)
}

pub fn find_detail(connection: &Connection, id: i64) -> Result<Option<VisitDetail>, AppError> {
    let Some(visit) = find_summary(connection, id)? else {
        return Ok(None);
    };
    let sql = format!(
        "SELECT {CHARGE_COLUMNS} FROM visit_charges c \
         WHERE c.visit_id = ?1 AND c.voided_at IS NULL ORDER BY c.id"
    );
    let mut statement = connection.prepare(&sql)?;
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

/// Who the visit is for, relative to its patient record (migration 045).
pub fn set_patient_relation(
    connection: &Connection,
    id: i64,
    relation: &str,
) -> Result<(), AppError> {
    connection.execute(
        "UPDATE visits SET patient_relation = ?2 WHERE id = ?1",
        params![id, relation],
    )?;
    Ok(())
}

pub fn add_charge(
    connection: &Connection,
    input: &CreateVisitCharge,
) -> Result<VisitCharge, AppError> {
    connection.execute(
        "INSERT INTO visit_charges (visit_id, category, description, amount_paise) \
         VALUES (?1, ?2, ?3, ?4)",
        params![
            input.visit_id,
            input.category,
            input.description.trim(),
            input.amount_paise
        ],
    )?;
    find_charge(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("created charge".into()))
}

/// Soft-voids a charge. Callers settle any money on it first (see
/// `payment_service::void_charge`); false when it was already voided.
pub fn void_charge(connection: &Connection, id: i64, reason: &str) -> Result<bool, AppError> {
    let voided_at = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    Ok(connection.execute(
        "UPDATE visit_charges SET voided_at = ?2, voided_reason = ?3 \
         WHERE id = ?1 AND voided_at IS NULL",
        params![id, voided_at, reason],
    )? == 1)
}

pub fn find_charge(connection: &Connection, id: i64) -> Result<Option<VisitCharge>, AppError> {
    let sql = format!("SELECT {CHARGE_COLUMNS} FROM visit_charges c WHERE c.id = ?1");
    Ok(connection
        .query_row(&sql, params![id], map_charge)
        .optional()?)
}

pub fn delete_charge(connection: &Connection, id: i64) -> Result<bool, AppError> {
    Ok(connection.execute("DELETE FROM visit_charges WHERE id = ?1", params![id])? > 0)
}

pub fn delete_visit(connection: &Connection, id: i64) -> Result<bool, AppError> {
    Ok(connection.execute("DELETE FROM visits WHERE id = ?1", params![id])? > 0)
}

/// Keep admissions and stock movements as history, but drop their visit link so
/// an admin can delete a bad visit without breaking foreign keys.
pub fn unlink_external_references(connection: &Connection, id: i64) -> Result<(), AppError> {
    connection.execute(
        "UPDATE admissions SET visit_id = NULL WHERE visit_id = ?1",
        params![id],
    )?;
    connection.execute(
        "UPDATE pharmacy_movements SET visit_id = NULL WHERE visit_id = ?1",
        params![id],
    )?;
    Ok(())
}

pub fn status(connection: &Connection, id: i64) -> Result<Option<String>, AppError> {
    Ok(connection
        .query_row(
            "SELECT status FROM visits WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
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

pub fn assign_doctor(connection: &Connection, id: i64, doctor_id: i64) -> Result<Visit, AppError> {
    connection.execute(
        "UPDATE visits SET doctor_id = ?2 WHERE id = ?1",
        params![id, doctor_id],
    )?;
    find_summary(connection, id)?.ok_or_else(|| AppError::NotFound(format!("visit {id}")))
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
