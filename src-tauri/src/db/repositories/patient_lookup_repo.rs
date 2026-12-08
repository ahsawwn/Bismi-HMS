//! SQL behind the phone patient lookup.

use rusqlite::{params, Connection, OptionalExtension};

use crate::errors::AppError;

use super::token_repo;

/// The newest visit of a patient, for a lookup card.
pub struct LastVisit {
    pub created_at: String,
    pub diagnosis: Option<String>,
    pub doctor_id: Option<i64>,
    pub doctor_name: Option<String>,
}

/// Today's open visit and the account of the doctor it is with.
pub struct OpenVisitDoctor {
    pub visit_id: i64,
    pub token_label: Option<String>,
    pub doctor_id: Option<i64>,
    pub doctor_name: Option<String>,
    pub doctor_user_id: Option<i64>,
}

/// Patients this doctor saw, most recent visit first.
pub fn consulted_patient_ids(
    connection: &Connection,
    doctor_id: i64,
    limit: i64,
) -> Result<Vec<i64>, AppError> {
    let mut statement = connection.prepare(
        "SELECT patient_id FROM visits WHERE doctor_id = ?1 AND patient_id IS NOT NULL \
         GROUP BY patient_id ORDER BY MAX(id) DESC LIMIT ?2",
    )?;
    let rows = statement.query_map(params![doctor_id, limit], |row| row.get::<_, i64>(0))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Patients of the newest visits, any doctor (desk roles' recent list).
pub fn recent_patient_ids(connection: &Connection, limit: i64) -> Result<Vec<i64>, AppError> {
    let mut statement = connection.prepare(
        "SELECT patient_id FROM visits WHERE patient_id IS NOT NULL          GROUP BY patient_id ORDER BY MAX(id) DESC LIMIT ?1",
    )?;
    let rows = statement.query_map(params![limit], |row| row.get::<_, i64>(0))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// `only_doctor` keeps the search to one doctor's visits.
pub fn last_visit(
    connection: &Connection,
    patient_id: i64,
    only_doctor: Option<i64>,
) -> Result<Option<LastVisit>, AppError> {
    Ok(connection
        .query_row(
            "SELECT v.created_at, \
               (SELECT c.diagnosis FROM consultations c WHERE c.visit_id = v.id \
                ORDER BY c.id DESC LIMIT 1), \
               v.doctor_id, d.name \
             FROM visits v LEFT JOIN doctors d ON d.id = v.doctor_id \
             WHERE v.patient_id = ?1 AND (?2 IS NULL OR v.doctor_id = ?2) \
             ORDER BY v.id DESC LIMIT 1",
            params![patient_id, only_doctor],
            |row| {
                Ok(LastVisit {
                    created_at: row.get(0)?,
                    diagnosis: row.get(1)?,
                    doctor_id: row.get(2)?,
                    doctor_name: row.get(3)?,
                })
            },
        )
        .optional()?)
}

/// The patient's open visit on `business_date`, with the lowest active user
/// linked to its doctor (the one a call goes to).
pub fn open_visit_doctor(
    connection: &Connection,
    patient_id: i64,
    business_date: &str,
) -> Result<Option<OpenVisitDoctor>, AppError> {
    let sql = format!(
        "SELECT v.id, {}, v.doctor_id, d.name, \
           (SELECT MIN(u.id) FROM users u WHERE u.doctor_id = v.doctor_id AND u.active = 1) \
         FROM visits v JOIN shifts s ON s.id = v.shift_id \
         LEFT JOIN doctors d ON d.id = v.doctor_id \
         WHERE v.patient_id = ?1 AND v.status = 'open' AND s.business_date = ?2 \
         ORDER BY v.id DESC LIMIT 1",
        token_repo::VISIT_TOKEN_NUMBER
    );
    Ok(connection
        .query_row(&sql, params![patient_id, business_date], |row| {
            Ok(OpenVisitDoctor {
                visit_id: row.get(0)?,
                token_label: row.get::<_, Option<i64>>(1)?.map(token_repo::label),
                doctor_id: row.get(2)?,
                doctor_name: row.get(3)?,
                doctor_user_id: row.get(4)?,
            })
        })
        .optional()?)
}
