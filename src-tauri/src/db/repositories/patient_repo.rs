use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::patient::{CreatePatient, Patient, PatientSummary, UpdatePatient};

const COLUMNS: &str =
    "id, name, phone, alt_phone, cnic, cnic_reason, gender, date_of_birth, age_years, \
                      address, blood_group, allergies, chronic_conditions, notes, \
                      created_at, updated_at";

fn normalize(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn map_row(row: &Row<'_>) -> rusqlite::Result<Patient> {
    Ok(Patient {
        id: row.get(0)?,
        name: row.get(1)?,
        phone: row.get(2)?,
        alt_phone: row.get(3)?,
        cnic: row.get(4)?,
        cnic_reason: row.get(5)?,
        gender: row.get(6)?,
        date_of_birth: row.get(7)?,
        age_years: row.get(8)?,
        address: row.get(9)?,
        blood_group: row.get(10)?,
        allergies: row.get(11)?,
        chronic_conditions: row.get(12)?,
        notes: row.get(13)?,
        created_at: row.get(14)?,
        updated_at: row.get(15)?,
    })
}

fn map_summary_row(row: &Row<'_>) -> rusqlite::Result<PatientSummary> {
    Ok(PatientSummary {
        patient: Patient {
            id: row.get(0)?,
            name: row.get(1)?,
            phone: row.get(2)?,
            alt_phone: row.get(3)?,
            cnic: row.get(4)?,
            cnic_reason: row.get(5)?,
            gender: row.get(6)?,
            date_of_birth: row.get(7)?,
            age_years: row.get(8)?,
            address: row.get(9)?,
            blood_group: row.get(10)?,
            allergies: row.get(11)?,
            chronic_conditions: row.get(12)?,
            notes: row.get(13)?,
            created_at: row.get(14)?,
            updated_at: row.get(15)?,
        },
        last_visit_at: row.get(16)?,
        visit_count: row.get(17)?,
        total_billed_paise: row.get(18)?,
    })
}

const SUMMARY_COLUMNS: &str = "p.id, p.name, p.phone, p.alt_phone, p.cnic, p.cnic_reason, \
    p.gender, p.date_of_birth, p.age_years, p.address, p.blood_group, p.allergies, \
    p.chronic_conditions, p.notes, p.created_at, p.updated_at, \
    (SELECT MAX(v.created_at) FROM visits v WHERE v.patient_id = p.id) AS last_visit_at, \
    (SELECT COUNT(*) FROM visits v WHERE v.patient_id = p.id) AS visit_count, \
    (SELECT COALESCE(SUM(c.amount_paise), 0) FROM visits v \
     JOIN visit_charges c ON c.visit_id = v.id \
     WHERE v.patient_id = p.id AND c.voided_at IS NULL) AS total_billed_paise";

pub fn list(connection: &Connection) -> Result<Vec<PatientSummary>, AppError> {
    let sql = format!("SELECT {SUMMARY_COLUMNS} FROM patients p ORDER BY p.name COLLATE NOCASE");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], map_summary_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

const PHONE_KEY: &str = "REPLACE(REPLACE(REPLACE(COALESCE(phone, ''), '-', ''), ' ', ''), '+', '')";
const CNIC_KEY: &str = "REPLACE(COALESCE(cnic, ''), '-', '')";

pub fn search(connection: &Connection, query: &str, limit: i64) -> Result<Vec<Patient>, AppError> {
    let pattern = format!("%{query}%");
    let digits: String = query
        .chars()
        .filter(|character| character.is_ascii_digit())
        .collect();
    let mut statement = if digits.is_empty() {
        connection.prepare(&format!(
            "SELECT {COLUMNS} FROM patients WHERE name LIKE ?1 COLLATE NOCASE \
             OR cnic LIKE ?1 ORDER BY name COLLATE NOCASE LIMIT ?2"
        ))?
    } else {
        connection.prepare(&format!(
            "SELECT {COLUMNS} FROM patients WHERE name LIKE ?1 COLLATE NOCASE \
             OR cnic LIKE ?1 OR {PHONE_KEY} LIKE ?2 OR {CNIC_KEY} LIKE ?2 \
             ORDER BY name COLLATE NOCASE LIMIT ?3"
        ))?
    };
    let rows = if digits.is_empty() {
        statement.query_map(params![pattern, limit], map_row)?
    } else {
        statement.query_map(params![pattern, format!("%{digits}%"), limit], map_row)?
    };
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn find_by_id(connection: &Connection, id: i64) -> Result<Option<Patient>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM patients WHERE id = ?1");
    Ok(connection
        .query_row(&sql, params![id], map_row)
        .optional()?)
}

pub fn find_by_phone(
    connection: &Connection,
    phone_key: &str,
) -> Result<Option<Patient>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM patients WHERE {PHONE_KEY} = ?1 ORDER BY id LIMIT 1");
    Ok(connection
        .query_row(&sql, params![phone_key], map_row)
        .optional()?)
}

pub fn find_by_cnic(connection: &Connection, cnic_key: &str) -> Result<Option<Patient>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM patients WHERE {CNIC_KEY} = ?1 ORDER BY id LIMIT 1");
    Ok(connection
        .query_row(&sql, params![cnic_key], map_row)
        .optional()?)
}

pub fn create(connection: &Connection, input: &CreatePatient) -> Result<Patient, AppError> {
    connection.execute(
        "INSERT INTO patients (name, phone, alt_phone, cnic, cnic_reason, gender, \
         date_of_birth, age_years, address, blood_group, allergies, chronic_conditions, notes) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            input.name.trim(),
            normalize(input.phone.clone()),
            normalize(input.alt_phone.clone()),
            normalize(input.cnic.clone()),
            normalize(input.cnic_reason.clone()),
            normalize(input.gender.clone()),
            normalize(input.date_of_birth.clone()),
            input.age_years,
            normalize(input.address.clone()),
            normalize(input.blood_group.clone()),
            normalize(input.allergies.clone()),
            normalize(input.chronic_conditions.clone()),
            normalize(input.notes.clone()),
        ],
    )?;
    find_by_id(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("created patient".into()))
}

pub fn update(
    connection: &Connection,
    id: i64,
    input: &UpdatePatient,
) -> Result<Patient, AppError> {
    connection.execute(
        "UPDATE patients SET name = ?2, phone = ?3, alt_phone = ?4, cnic = ?5, \
         cnic_reason = ?6, gender = ?7, date_of_birth = ?8, age_years = ?9, \
         address = ?10, blood_group = ?11, allergies = ?12, chronic_conditions = ?13, \
         notes = ?14, updated_at = datetime('now') WHERE id = ?1",
        params![
            id,
            input.name.trim(),
            normalize(input.phone.clone()),
            normalize(input.alt_phone.clone()),
            normalize(input.cnic.clone()),
            normalize(input.cnic_reason.clone()),
            normalize(input.gender.clone()),
            normalize(input.date_of_birth.clone()),
            input.age_years,
            normalize(input.address.clone()),
            normalize(input.blood_group.clone()),
            normalize(input.allergies.clone()),
            normalize(input.chronic_conditions.clone()),
            normalize(input.notes.clone()),
        ],
    )?;
    find_by_id(connection, id)?.ok_or_else(|| AppError::NotFound(format!("patient {id}")))
}
