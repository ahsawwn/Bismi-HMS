//! Ward nursing SQL: ward board, admission detail, vitals and append-only notes.
//! No query here selects a rate or any other billing column.

use rusqlite::{params, params_from_iter, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::nursing::{
    AdmissionDetail, AdmissionNote, NurseWard, Vitals, VitalsInput, WardAdmission, WardBed,
};

/// One admission row reduced to what scoping and stay-chaining need.
#[derive(Debug, Clone)]
pub struct StayRow {
    pub id: i64,
    pub status: String,
    pub ward_id: i64,
}

/// The nurse's ward: users.staff_id → active staff → assigned_ward_id.
pub fn assigned_ward(connection: &Connection, staff_id: i64) -> Result<Option<i64>, AppError> {
    Ok(connection
        .query_row(
            "SELECT assigned_ward_id FROM staff WHERE id = ?1 AND active = 1",
            params![staff_id],
            |row| row.get::<_, Option<i64>>(0),
        )
        .optional()?
        .flatten())
}

pub fn wards(connection: &Connection, only: Option<i64>) -> Result<Vec<NurseWard>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, name, ward_type, floor FROM wards
          WHERE active = 1 AND (?1 IS NULL OR id = ?1) ORDER BY name COLLATE NOCASE",
    )?;
    let rows = statement.query_map(params![only], |row| {
        Ok(NurseWard { id: row.get(0)?, name: row.get(1)?, ward_type: row.get(2)?, floor: row.get(3)? })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn ward_beds(connection: &Connection, ward_id: i64) -> Result<Vec<WardBed>, AppError> {
    let mut statement = connection.prepare(
        "SELECT b.id, b.bed_number, b.status, a.id, p.name
           FROM beds b
           LEFT JOIN admissions a ON a.bed_id = b.id AND a.status = 'admitted'
           LEFT JOIN patients p ON p.id = a.patient_id
          WHERE b.ward_id = ?1
          ORDER BY length(b.bed_number), b.bed_number",
    )?;
    let rows = statement.query_map(params![ward_id], |row| {
        Ok(WardBed {
            bed_id: row.get(0)?,
            bed_number: row.get(1)?,
            status: row.get(2)?,
            admission_id: row.get(3)?,
            patient_name: row.get(4)?,
            last_vitals_at: None,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn ward_admissions(connection: &Connection, ward_id: i64) -> Result<Vec<WardAdmission>, AppError> {
    let mut statement = connection.prepare(
        "SELECT a.id, a.patient_id, p.name, p.gender, p.age_years, w.id, w.name, b.id,
                b.bed_number, d.name, a.admitted_on
           FROM admissions a
           JOIN beds b ON b.id = a.bed_id
           JOIN wards w ON w.id = b.ward_id
           JOIN patients p ON p.id = a.patient_id
           LEFT JOIN doctors d ON d.id = a.doctor_id
          WHERE a.status = 'admitted' AND b.ward_id = ?1
          ORDER BY length(b.bed_number), b.bed_number",
    )?;
    let rows = statement.query_map(params![ward_id], |row| {
        Ok(WardAdmission {
            admission_id: row.get(0)?,
            patient_id: row.get(1)?,
            patient_name: row.get(2)?,
            gender: row.get(3)?,
            age_years: row.get(4)?,
            ward_id: row.get(5)?,
            ward_name: row.get(6)?,
            bed_id: row.get(7)?,
            bed_number: row.get(8)?,
            doctor_name: row.get(9)?,
            admitted_on: row.get(10)?,
            last_vitals_at: None,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn stay_row(connection: &Connection, admission_id: i64) -> Result<Option<StayRow>, AppError> {
    Ok(connection
        .query_row(
            "SELECT a.id, a.status, b.ward_id FROM admissions a JOIN beds b ON b.id = a.bed_id
              WHERE a.id = ?1",
            params![admission_id],
            |row| Ok(StayRow { id: row.get(0)?, status: row.get(1)?, ward_id: row.get(2)? }),
        )
        .optional()?)
}

/// Every admission of the admission's patient, oldest first, for stay chaining.
pub fn patient_stays(connection: &Connection, admission_id: i64) -> Result<Vec<StayRow>, AppError> {
    let mut statement = connection.prepare(
        "SELECT a.id, a.status, b.ward_id FROM admissions a JOIN beds b ON b.id = a.bed_id
          WHERE a.patient_id = (SELECT patient_id FROM admissions WHERE id = ?1)
          ORDER BY a.id",
    )?;
    let rows = statement.query_map(params![admission_id], |row| {
        Ok(StayRow { id: row.get(0)?, status: row.get(1)?, ward_id: row.get(2)? })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn detail(connection: &Connection, admission_id: i64) -> Result<Option<AdmissionDetail>, AppError> {
    Ok(connection
        .query_row(
            "SELECT a.id, a.status, a.admitted_on, a.discharged_on, w.id, w.name, b.id,
                    b.bed_number, p.id, p.name, p.gender, p.date_of_birth, p.age_years,
                    p.blood_group, p.allergies, p.chronic_conditions, a.doctor_id, d.name,
                    (SELECT u.id FROM users u WHERE u.doctor_id = a.doctor_id AND u.active = 1
                      ORDER BY u.id LIMIT 1),
                    a.visit_id
               FROM admissions a
               JOIN beds b ON b.id = a.bed_id
               JOIN wards w ON w.id = b.ward_id
               JOIN patients p ON p.id = a.patient_id
               LEFT JOIN doctors d ON d.id = a.doctor_id
              WHERE a.id = ?1",
            params![admission_id],
            |row| {
                Ok(AdmissionDetail {
                    admission_id: row.get(0)?,
                    status: row.get(1)?,
                    admitted_on: row.get(2)?,
                    discharged_on: row.get(3)?,
                    ward_id: row.get(4)?,
                    ward_name: row.get(5)?,
                    bed_id: row.get(6)?,
                    bed_number: row.get(7)?,
                    patient_id: row.get(8)?,
                    patient_name: row.get(9)?,
                    gender: row.get(10)?,
                    date_of_birth: row.get(11)?,
                    age_years: row.get(12)?,
                    blood_group: row.get(13)?,
                    allergies: row.get(14)?,
                    chronic_conditions: row.get(15)?,
                    doctor_id: row.get(16)?,
                    doctor_name: row.get(17)?,
                    doctor_user_id: row.get(18)?,
                    visit_id: row.get(19)?,
                    last_vitals_at: None,
                })
            },
        )
        .optional()?)
}

fn placeholders(count: usize) -> String {
    vec!["?"; count].join(", ")
}

pub fn last_vitals_at(connection: &Connection, stay: &[i64]) -> Result<Option<String>, AppError> {
    if stay.is_empty() {
        return Ok(None);
    }
    let sql = format!(
        "SELECT MAX(recorded_at) FROM patient_vitals WHERE admission_id IN ({})",
        placeholders(stay.len())
    );
    Ok(connection.query_row(&sql, params_from_iter(stay), |row| row.get(0))?)
}

pub fn insert_vitals(
    connection: &Connection,
    admission_id: i64,
    user_id: i64,
    input: &VitalsInput,
) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO patient_vitals (admission_id, recorded_by, temperature_c, pulse_bpm,
            bp_systolic, bp_diastolic, spo2, respiratory_rate, blood_sugar_mgdl, weight_kg,
            pain_score, notes)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            admission_id,
            user_id,
            input.temperature_c,
            input.pulse_bpm,
            input.bp_systolic,
            input.bp_diastolic,
            input.spo2,
            input.respiratory_rate,
            input.blood_sugar_mgdl,
            input.weight_kg,
            input.pain_score,
            input.notes,
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

const VITALS_SELECT: &str = "SELECT v.id, v.admission_id, v.recorded_at, v.recorded_by,
        COALESCE(u.display_name, 'Unknown'), v.temperature_c, v.pulse_bpm, v.bp_systolic,
        v.bp_diastolic, v.spo2, v.respiratory_rate, v.blood_sugar_mgdl, v.weight_kg,
        v.pain_score, v.notes
   FROM patient_vitals v LEFT JOIN users u ON u.id = v.recorded_by";

fn map_vitals(row: &Row<'_>) -> rusqlite::Result<Vitals> {
    Ok(Vitals {
        id: row.get(0)?,
        admission_id: row.get(1)?,
        recorded_at: row.get(2)?,
        recorded_by: row.get(3)?,
        recorded_by_name: row.get(4)?,
        temperature_c: row.get(5)?,
        pulse_bpm: row.get(6)?,
        bp_systolic: row.get(7)?,
        bp_diastolic: row.get(8)?,
        spo2: row.get(9)?,
        respiratory_rate: row.get(10)?,
        blood_sugar_mgdl: row.get(11)?,
        weight_kg: row.get(12)?,
        pain_score: row.get(13)?,
        notes: row.get(14)?,
    })
}

/// Newest first.
pub fn list_vitals(connection: &Connection, stay: &[i64], limit: i64) -> Result<Vec<Vitals>, AppError> {
    if stay.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        "{VITALS_SELECT} WHERE v.admission_id IN ({}) ORDER BY v.recorded_at DESC, v.id DESC LIMIT {limit}",
        placeholders(stay.len())
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params_from_iter(stay), map_vitals)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn find_vitals(connection: &Connection, id: i64) -> Result<Option<Vitals>, AppError> {
    Ok(connection
        .query_row(&format!("{VITALS_SELECT} WHERE v.id = ?1"), params![id], map_vitals)
        .optional()?)
}

pub fn insert_note(connection: &Connection, admission_id: i64, user_id: i64, note: &str) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO admission_notes (admission_id, note, created_by) VALUES (?1, ?2, ?3)",
        params![admission_id, note, user_id],
    )?;
    Ok(connection.last_insert_rowid())
}

/// Oldest first, the way a nursing chart reads.
pub fn list_notes(connection: &Connection, stay: &[i64]) -> Result<Vec<AdmissionNote>, AppError> {
    if stay.is_empty() {
        return Ok(Vec::new());
    }
    let sql = format!(
        "SELECT n.id, n.admission_id, n.note, n.created_at, n.created_by,
                COALESCE(u.display_name, 'Unknown'), COALESCE(r.label, u.role, '')
           FROM admission_notes n
           LEFT JOIN users u ON u.id = n.created_by
           LEFT JOIN roles r ON r.code = u.role
          WHERE n.admission_id IN ({}) ORDER BY n.id",
        placeholders(stay.len())
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params_from_iter(stay), |row| {
        Ok(AdmissionNote {
            id: row.get(0)?,
            admission_id: row.get(1)?,
            note: row.get(2)?,
            created_at: row.get(3)?,
            created_by: row.get(4)?,
            created_by_name: row.get(5)?,
            created_by_role: row.get(6)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
