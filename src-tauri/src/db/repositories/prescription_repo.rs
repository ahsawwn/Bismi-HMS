use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::prescription::{
    CreatePrescription, Prescription, PrescriptionDetail, PrescriptionItem, PrescriptionItemInput,
    UpdatePrescription,
};

const PRESCRIPTION_SELECT: &str =
    "SELECT p.id, p.visit_id, p.doctor_id, d.name, p.complaints, p.diagnosis, \
     p.advice, p.follow_up_on, p.created_at \
     FROM prescriptions p LEFT JOIN doctors d ON d.id = p.doctor_id";

fn map_prescription(row: &Row<'_>) -> rusqlite::Result<Prescription> {
    Ok(Prescription {
        id: row.get(0)?,
        visit_id: row.get(1)?,
        doctor_id: row.get(2)?,
        doctor_name: row.get(3)?,
        complaints: row.get(4)?,
        diagnosis: row.get(5)?,
        advice: row.get(6)?,
        follow_up_on: row.get(7)?,
        created_at: row.get(8)?,
    })
}

fn map_item(row: &Row<'_>) -> rusqlite::Result<PrescriptionItem> {
    Ok(PrescriptionItem {
        id: row.get(0)?,
        prescription_id: row.get(1)?,
        medicine_name: row.get(2)?,
        dosage: row.get(3)?,
        frequency: row.get(4)?,
        duration_days: row.get(5)?,
        instructions: row.get(6)?,
        sort_order: row.get(7)?,
        drug_id: row.get(8)?,
        brand_name: row.get(9)?,
        generic_name: row.get(10)?,
        form: row.get(11)?,
        strength: row.get(12)?,
        pregnancy_safe: row.get(13)?,
        is_preferred: row.get::<_, i64>(14)? != 0,
    })
}

fn items_for(
    connection: &Connection,
    prescription_id: i64,
) -> Result<Vec<PrescriptionItem>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, prescription_id, medicine_name, dosage, frequency, \
         duration_days, instructions, sort_order, drug_id, brand_name, generic_name, \
         form, strength, pregnancy_safe, is_preferred FROM prescription_items \
         WHERE prescription_id = ?1 ORDER BY sort_order, id",
    )?;
    let rows = statement.query_map(params![prescription_id], map_item)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn detail_for(connection: &Connection, id: i64) -> Result<Option<PrescriptionDetail>, AppError> {
    let sql = format!("{PRESCRIPTION_SELECT} WHERE p.id = ?1");
    let Some(prescription) = connection
        .query_row(&sql, params![id], map_prescription)
        .optional()?
    else {
        return Ok(None);
    };
    Ok(Some(PrescriptionDetail {
        prescription,
        items: items_for(connection, id)?,
    }))
}

pub fn list_for_visit(
    connection: &Connection,
    visit_id: i64,
) -> Result<Vec<PrescriptionDetail>, AppError> {
    let sql = format!("{PRESCRIPTION_SELECT} WHERE p.visit_id = ?1 ORDER BY p.id DESC");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![visit_id], map_prescription)?;
    let mut details = Vec::new();
    for prescription in rows {
        let prescription = prescription?;
        details.push(PrescriptionDetail {
            items: items_for(connection, prescription.id)?,
            prescription,
        });
    }
    Ok(details)
}

pub fn list_for_patient(
    connection: &Connection,
    patient_id: i64,
) -> Result<Vec<PrescriptionDetail>, AppError> {
    let sql = format!(
        "{PRESCRIPTION_SELECT} JOIN visits v ON v.id = p.visit_id \
         WHERE v.patient_id = ?1 ORDER BY p.id DESC"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![patient_id], map_prescription)?;
    let mut details = Vec::new();
    for prescription in rows {
        let prescription = prescription?;
        details.push(PrescriptionDetail {
            items: items_for(connection, prescription.id)?,
            prescription,
        });
    }
    Ok(details)
}

pub fn find_by_id(
    connection: &Connection,
    id: i64,
) -> Result<Option<PrescriptionDetail>, AppError> {
    detail_for(connection, id)
}

pub fn visit_id_for(connection: &Connection, id: i64) -> Result<Option<i64>, AppError> {
    Ok(connection
        .query_row(
            "SELECT visit_id FROM prescriptions WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()?)
}

pub fn create(
    connection: &Connection,
    input: &CreatePrescription,
) -> Result<PrescriptionDetail, AppError> {
    connection.execute(
        "INSERT INTO prescriptions (visit_id, doctor_id, complaints, diagnosis, advice, follow_up_on) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            input.visit_id,
            input.doctor_id,
            normalized(input.complaints.as_deref()),
            normalized(input.diagnosis.as_deref()),
            normalized(input.advice.as_deref()),
            normalized(input.follow_up_on.as_deref()),
        ],
    )?;
    let id = connection.last_insert_rowid();
    insert_items(connection, id, &input.items)?;
    detail_for(connection, id)?.ok_or_else(|| AppError::NotFound("created prescription".into()))
}

pub fn update(
    connection: &Connection,
    id: i64,
    input: &UpdatePrescription,
) -> Result<PrescriptionDetail, AppError> {
    connection.execute(
        "UPDATE prescriptions SET doctor_id = ?2, complaints = ?3, diagnosis = ?4, \
         advice = ?5, follow_up_on = ?6 WHERE id = ?1",
        params![
            id,
            input.doctor_id,
            normalized(input.complaints.as_deref()),
            normalized(input.diagnosis.as_deref()),
            normalized(input.advice.as_deref()),
            normalized(input.follow_up_on.as_deref()),
        ],
    )?;
    connection.execute(
        "DELETE FROM prescription_items WHERE prescription_id = ?1",
        params![id],
    )?;
    insert_items(connection, id, &input.items)?;
    detail_for(connection, id)?.ok_or_else(|| AppError::NotFound(format!("prescription {id}")))
}

pub fn delete(connection: &Connection, id: i64) -> Result<bool, AppError> {
    Ok(connection.execute("DELETE FROM prescriptions WHERE id = ?1", params![id])? > 0)
}

fn insert_items(
    connection: &Connection,
    prescription_id: i64,
    items: &[PrescriptionItemInput],
) -> Result<(), AppError> {
    for (index, item) in items.iter().enumerate() {
        connection.execute(
            "INSERT INTO prescription_items \
             (prescription_id, medicine_name, dosage, frequency, duration_days, instructions, sort_order) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                prescription_id,
                item.medicine_name.trim(),
                normalized(item.dosage.as_deref()),
                normalized(item.frequency.as_deref()),
                item.duration_days,
                normalized(item.instructions.as_deref()),
                index as i64,
            ],
        )?;
        if let Some(drug_id) = item.drug_id {
            // Copy the catalogue's details onto the line. Picks are counted when the
            // doctor picks (`record_drug_pick`): an edit re-inserts every line.
            let line_id = connection.last_insert_rowid();
            let copied = connection.execute(
                "UPDATE prescription_items SET (drug_id, brand_name, generic_name, form, strength, \
                 pregnancy_safe, is_preferred) = (SELECT d.id, d.name, d.generic_name, d.form, d.strength, \
                 d.pregnancy_safe, COALESCE(d.is_preferred, 0) FROM common_drugs d WHERE d.id = ?2) \
                 WHERE id = ?1 AND EXISTS (SELECT 1 FROM common_drugs WHERE id = ?2)",
                params![line_id, drug_id],
            )?;
            if copied == 0 {
                return Err(AppError::NotFound(format!("drug {drug_id}")));
            }
        }
    }
    Ok(())
}

fn normalized(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

/// Generic name for a medicine name, from the drug lists that record one
/// (emergency trolley and night pharmacy). Matched by name, ignoring case.
pub fn generic_name(connection: &Connection, medicine: &str) -> Result<Option<String>, AppError> {
    Ok(connection
        .query_row(
            "SELECT generic_name FROM (
               SELECT name, generic_name FROM trolley_items
               UNION ALL SELECT name, generic_name FROM night_pharmacy_items
             ) WHERE lower(trim(name)) = lower(trim(?1))
               AND generic_name IS NOT NULL AND trim(generic_name) <> ''
             LIMIT 1",
            params![medicine],
            |row| row.get(0),
        )
        .optional()?)
}

/// `(indication, default_instructions)` for the catalogue drug this item was
/// picked from (migration 066 adds `indication`; `default_instructions` is
/// from 056). `None` for a free-typed item (no `drug_id`).
pub fn catalog_notes(connection: &Connection, drug_id: i64) -> Result<(Option<String>, Option<String>), AppError> {
    Ok(connection
        .query_row(
            "SELECT indication, default_instructions FROM common_drugs WHERE id = ?1",
            params![drug_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?
        .unwrap_or((None, None)))
}
