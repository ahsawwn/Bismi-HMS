//! OT rooms, consumables, post-op rounds, blood-request links, consent scans
//! and the small lookups `ot_service` validates against.

use rusqlite::{params, Connection, OptionalExtension};

use crate::errors::AppError;
use crate::models::ot::{Consumable, ConsumableInput, OtNurse, OtRoom, OtRoomInput, PostOpRound, PostOpRoundInput};

// ===== Rooms =====

fn map_room(row: &rusqlite::Row<'_>) -> rusqlite::Result<OtRoom> {
    Ok(OtRoom {
        id: row.get(0)?,
        name: row.get(1)?,
        room_type: row.get(2)?,
        active: row.get::<_, i64>(3)? != 0,
        notes: row.get(4)?,
    })
}

pub fn list_rooms(connection: &Connection, include_inactive: bool) -> Result<Vec<OtRoom>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, name, room_type, active, notes FROM ot_rooms WHERE ?1 OR active = 1 ORDER BY name",
    )?;
    let rows = statement.query_map(params![include_inactive], map_room)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn find_room(connection: &Connection, id: i64) -> Result<Option<OtRoom>, AppError> {
    Ok(connection
        .query_row("SELECT id, name, room_type, active, notes FROM ot_rooms WHERE id = ?1", params![id], map_room)
        .optional()?)
}

pub fn insert_room(connection: &Connection, input: &OtRoomInput) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO ot_rooms (name, room_type, notes) VALUES (?1, ?2, ?3)",
        params![input.name.trim(), input.room_type, input.notes],
    )?;
    Ok(connection.last_insert_rowid())
}

pub fn update_room(connection: &Connection, id: i64, input: &OtRoomInput, active: bool) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE ot_rooms SET name = ?2, room_type = ?3, notes = ?4, active = ?5 WHERE id = ?1",
        params![id, input.name.trim(), input.room_type, input.notes, active],
    )? == 1)
}

pub fn room_name_taken(connection: &Connection, name: &str, except: Option<i64>) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS (SELECT 1 FROM ot_rooms WHERE lower(name) = lower(?1) AND id IS NOT ?2)",
        params![name.trim(), except],
        |row| row.get(0),
    )?)
}

// ===== Consumables =====

const CONSUMABLE_SELECT: &str = "SELECT c.id, c.surgery_id, c.name, c.quantity, c.unit_price_paise, \
    c.total_paise, c.is_implant, c.lot_number, c.notes, c.charge_id IS NOT NULL, \
    COALESCE(u.display_name, u.username), c.added_at \
    FROM surgery_consumables c LEFT JOIN users u ON u.id = c.added_by";

fn map_consumable(row: &rusqlite::Row<'_>) -> rusqlite::Result<Consumable> {
    Ok(Consumable {
        id: row.get(0)?,
        surgery_id: row.get(1)?,
        name: row.get(2)?,
        quantity: row.get(3)?,
        unit_price_paise: Some(row.get(4)?),
        total_paise: Some(row.get(5)?),
        is_implant: row.get::<_, Option<i64>>(6)?.unwrap_or(0) != 0,
        lot_number: row.get(7)?,
        notes: row.get(8)?,
        charged: row.get(9)?,
        added_by_name: row.get(10)?,
        added_at: row.get(11)?,
    })
}

pub fn consumables(connection: &Connection, surgery_id: i64) -> Result<Vec<Consumable>, AppError> {
    let mut statement = connection.prepare(&format!("{CONSUMABLE_SELECT} WHERE c.surgery_id = ?1 ORDER BY c.id"))?;
    let rows = statement.query_map(params![surgery_id], map_consumable)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn find_consumable(connection: &Connection, id: i64) -> Result<Option<Consumable>, AppError> {
    Ok(connection
        .query_row(&format!("{CONSUMABLE_SELECT} WHERE c.id = ?1"), params![id], map_consumable)
        .optional()?)
}

pub fn insert_consumable(
    connection: &Connection,
    surgery_id: i64,
    input: &ConsumableInput,
    unit_price: i64,
    user_id: i64,
) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO surgery_consumables (surgery_id, name, quantity, unit_price_paise, total_paise, \
         is_implant, lot_number, notes, added_by) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            surgery_id, input.name.trim(), input.quantity, unit_price, unit_price * input.quantity,
            input.is_implant, input.lot_number.as_deref().map(str::trim).filter(|v| !v.is_empty()),
            input.notes, user_id
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

pub fn price_consumable(connection: &Connection, id: i64, unit_price: i64, charge_id: Option<i64>) -> Result<(), AppError> {
    connection.execute(
        "UPDATE surgery_consumables SET unit_price_paise = ?2, total_paise = ?2 * quantity, charge_id = ?3 WHERE id = ?1",
        params![id, unit_price, charge_id],
    )?;
    Ok(())
}

pub fn consumable_charge(connection: &Connection, id: i64) -> Result<Option<i64>, AppError> {
    Ok(connection.query_row("SELECT charge_id FROM surgery_consumables WHERE id = ?1", params![id], |row| row.get(0))?)
}

pub fn delete_consumable(connection: &Connection, id: i64) -> Result<bool, AppError> {
    Ok(connection.execute("DELETE FROM surgery_consumables WHERE id = ?1", params![id])? == 1)
}

pub fn consumable_charge_ids(connection: &Connection, surgery_id: i64) -> Result<Vec<i64>, AppError> {
    let mut statement = connection
        .prepare("SELECT charge_id FROM surgery_consumables WHERE surgery_id = ?1 AND charge_id IS NOT NULL")?;
    let rows = statement.query_map(params![surgery_id], |row| row.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

// ===== Post-op rounds =====

pub fn rounds(connection: &Connection, surgery_id: i64) -> Result<Vec<PostOpRound>, AppError> {
    let mut statement = connection.prepare(
        "SELECT r.id, r.surgery_id, r.recorded_at, COALESCE(u.display_name, u.username), r.vitals, \
         r.wound_status, r.drain_output_ml, r.urine_output_ml, r.pain_management, r.notes \
         FROM post_op_rounds r LEFT JOIN users u ON u.id = r.recorded_by \
         WHERE r.surgery_id = ?1 ORDER BY r.recorded_at, r.id",
    )?;
    let rows = statement.query_map(params![surgery_id], |row| {
        let vitals: Option<String> = row.get(4)?;
        Ok(PostOpRound {
            id: row.get(0)?,
            surgery_id: row.get(1)?,
            recorded_at: row.get(2)?,
            recorded_by_name: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
            vitals: vitals.and_then(|json| serde_json::from_str(&json).ok()),
            wound_status: row.get(5)?,
            drain_output_ml: row.get(6)?,
            urine_output_ml: row.get(7)?,
            pain_management: row.get(8)?,
            notes: row.get(9)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn insert_round(connection: &Connection, surgery_id: i64, input: &PostOpRoundInput, user_id: i64) -> Result<i64, AppError> {
    let vitals = input
        .vitals
        .as_ref()
        .map(serde_json::to_string)
        .transpose()
        .map_err(|error| AppError::Validation(format!("vitals: {error}")))?;
    connection.execute(
        "INSERT INTO post_op_rounds (surgery_id, recorded_by, vitals, wound_status, drain_output_ml, \
         urine_output_ml, pain_management, notes) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            surgery_id, user_id, vitals, input.wound_status, input.drain_output_ml, input.urine_output_ml,
            input.pain_management, input.notes
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

// ===== Blood links, consent =====

pub fn link_blood_request(connection: &Connection, surgery_id: i64, request_id: i64) -> Result<(), AppError> {
    connection.execute(
        "INSERT OR IGNORE INTO surgery_blood_requests (surgery_id, blood_request_id) VALUES (?1, ?2)",
        params![surgery_id, request_id],
    )?;
    Ok(())
}

pub fn blood_request_ids(connection: &Connection, surgery_id: i64) -> Result<Vec<i64>, AppError> {
    let mut statement = connection
        .prepare("SELECT blood_request_id FROM surgery_blood_requests WHERE surgery_id = ?1 ORDER BY blood_request_id")?;
    let rows = statement.query_map(params![surgery_id], |row| row.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn insert_consent(connection: &Connection, surgery_id: i64, mime: &str, data: &[u8], user_id: i64) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO surgery_consent_scans (surgery_id, mime, data, uploaded_by) VALUES (?1, ?2, ?3, ?4)",
        params![surgery_id, mime, data, user_id],
    )?;
    Ok(())
}

/// Newest scan: (mime, bytes, uploaded_at, uploaded_by_name).
/// (mime, bytes, uploaded_at, uploaded_by_name)
pub type ConsentRow = (String, Vec<u8>, String, String);

pub fn latest_consent(connection: &Connection, surgery_id: i64) -> Result<Option<ConsentRow>, AppError> {
    Ok(connection
        .query_row(
            "SELECT c.mime, c.data, c.uploaded_at, COALESCE(u.display_name, u.username, '') \
             FROM surgery_consent_scans c LEFT JOIN users u ON u.id = c.uploaded_by \
             WHERE c.surgery_id = ?1 ORDER BY c.id DESC LIMIT 1",
            params![surgery_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .optional()?)
}

// ===== Lookups =====

/// (patient_id, status) of a visit.
pub fn visit_state(connection: &Connection, visit_id: i64) -> Result<Option<(Option<i64>, String)>, AppError> {
    Ok(connection
        .query_row("SELECT patient_id, status FROM visits WHERE id = ?1", params![visit_id], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .optional()?)
}

/// (patient_id, status) of an admission.
pub fn admission_state(connection: &Connection, admission_id: i64) -> Result<Option<(i64, String)>, AppError> {
    Ok(connection
        .query_row("SELECT patient_id, status FROM admissions WHERE id = ?1", params![admission_id], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })
        .optional()?)
}

pub fn current_admission(connection: &Connection, patient_id: i64) -> Result<Option<i64>, AppError> {
    Ok(connection
        .query_row(
            "SELECT id FROM admissions WHERE patient_id = ?1 AND status = 'admitted' ORDER BY id DESC LIMIT 1",
            params![patient_id],
            |row| row.get(0),
        )
        .optional()?)
}

/// `Some(active)` for an existing doctor.
pub fn doctor_active(connection: &Connection, doctor_id: i64) -> Result<Option<bool>, AppError> {
    Ok(connection
        .query_row("SELECT active FROM doctors WHERE id = ?1", params![doctor_id], |row| row.get::<_, i64>(0))
        .optional()?
        .map(|active| active != 0))
}

/// `Some(active nurse)` for an existing staff row.
pub fn staff_is_active_nurse(connection: &Connection, staff_id: i64) -> Result<Option<bool>, AppError> {
    Ok(connection
        .query_row("SELECT active = 1 AND role = 'nurse' FROM staff WHERE id = ?1", params![staff_id], |row| row.get(0))
        .optional()?)
}

pub fn ot_nurses(connection: &Connection) -> Result<Vec<OtNurse>, AppError> {
    let mut statement = connection.prepare("SELECT id, name FROM staff WHERE active = 1 AND role = 'nurse' ORDER BY name")?;
    let rows = statement.query_map([], |row| Ok(OtNurse { id: row.get(0)?, name: row.get(1)? }))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Ward of the admission's bed.
pub fn admission_ward(connection: &Connection, admission_id: i64) -> Result<Option<i64>, AppError> {
    Ok(connection
        .query_row(
            "SELECT b.ward_id FROM admissions a JOIN beds b ON b.id = a.bed_id WHERE a.id = ?1",
            params![admission_id],
            |row| row.get(0),
        )
        .optional()?)
}

/// Active nurse logins of a ward, plus the logins of the given staff rows.
pub fn nurse_recipients(connection: &Connection, ward_id: Option<i64>, staff_ids: &[i64]) -> Result<Vec<i64>, AppError> {
    let staff = staff_ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
    let staff = if staff.is_empty() { "NULL".to_owned() } else { staff };
    let sql = format!(
        "SELECT DISTINCT u.id FROM users u JOIN roles ro ON ro.code = u.role \
         LEFT JOIN staff st ON st.id = u.staff_id \
         WHERE u.active = 1 AND ro.profile = 'nurse' \
         AND ((?1 IS NOT NULL AND st.assigned_ward_id = ?1) OR u.staff_id IN ({staff}))"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![ward_id], |row| row.get(0))?;
    Ok(rows.collect::<Result<_, _>>()?)
}
