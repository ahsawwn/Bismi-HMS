//! OPD vitals SQL (`patient_vitals.visit_id`) and the prescription's advised
//! tests. Admission vitals stay in `nursing_repo`. No billing column is read.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::db::repositories::token_repo::{self, VISIT_TOKEN_NUMBER};
use crate::errors::AppError;
use crate::models::nursing::VitalsInput;
use crate::models::opd_vitals::{OpdVitalsQueueRow, VisitVitals};

/// What `record` checks before writing: status, type, business date and
/// (home visits only) the scheduled date, since a home visit's own business
/// date is the day it was booked, not the day the nurse actually visits.
pub struct VisitGate {
    pub status: String,
    pub visit_type: String,
    pub business_date: Option<String>,
    pub home_visit_scheduled_at: Option<String>,
}

pub fn visit_gate(connection: &Connection, visit_id: i64) -> Result<Option<VisitGate>, AppError> {
    Ok(connection
        .query_row(
            "SELECT v.status, COALESCE(v.visit_type, 'opd'), s.business_date, v.home_visit_scheduled_at \
             FROM visits v LEFT JOIN shifts s ON s.id = v.shift_id WHERE v.id = ?1",
            params![visit_id],
            |row| {
                Ok(VisitGate {
                    status: row.get(0)?,
                    visit_type: row.get(1)?,
                    business_date: row.get(2)?,
                    home_visit_scheduled_at: row.get(3)?,
                })
            },
        )
        .optional()?)
}

pub fn insert(connection: &Connection, visit_id: i64, user_id: i64, input: &VitalsInput) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO patient_vitals (visit_id, recorded_by, temperature_c, pulse_bpm,
            bp_systolic, bp_diastolic, spo2, respiratory_rate, blood_sugar_mgdl, weight_kg,
            height_cm, pain_score, notes)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            visit_id,
            user_id,
            input.temperature_c,
            input.pulse_bpm,
            input.bp_systolic,
            input.bp_diastolic,
            input.spo2,
            input.respiratory_rate,
            input.blood_sugar_mgdl,
            input.weight_kg,
            input.height_cm,
            input.pain_score,
            input.notes,
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

const SELECT: &str = "SELECT v.id, v.visit_id, v.recorded_at, v.recorded_by,
        COALESCE(u.display_name, 'Unknown'), v.temperature_c, v.pulse_bpm, v.bp_systolic,
        v.bp_diastolic, v.spo2, v.respiratory_rate, v.blood_sugar_mgdl, v.weight_kg,
        v.height_cm, v.pain_score, v.notes
   FROM patient_vitals v LEFT JOIN users u ON u.id = v.recorded_by";

fn map(row: &Row<'_>) -> rusqlite::Result<VisitVitals> {
    Ok(VisitVitals {
        id: row.get(0)?,
        visit_id: row.get(1)?,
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
        height_cm: row.get(13)?,
        pain_score: row.get(14)?,
        notes: row.get(15)?,
    })
}

/// Newest first; only this visit's readings.
pub fn list_for_visit(connection: &Connection, visit_id: i64) -> Result<Vec<VisitVitals>, AppError> {
    let mut statement = connection
        .prepare(&format!("{SELECT} WHERE v.visit_id = ?1 ORDER BY v.recorded_at DESC, v.id DESC"))?;
    let rows = statement.query_map(params![visit_id], map)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Newest first, across every visit of this patient.
pub fn list_for_patient(connection: &Connection, patient_id: i64) -> Result<Vec<VisitVitals>, AppError> {
    let mut statement = connection.prepare(&format!(
        "{SELECT} JOIN visits vis ON vis.id = v.visit_id \
         WHERE vis.patient_id = ?1 ORDER BY v.recorded_at DESC, v.id DESC"
    ))?;
    let rows = statement.query_map(params![patient_id], map)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn find(connection: &Connection, id: i64) -> Result<Option<VisitVitals>, AppError> {
    Ok(connection.query_row(&format!("{SELECT} WHERE v.id = ?1"), params![id], map).optional()?)
}

/// Out-patient and walk-in lab visits on the business date, oldest first.
pub fn queue(connection: &Connection, date: &str) -> Result<Vec<OpdVitalsQueueRow>, AppError> {
    let sql = format!(
        "SELECT v.id, v.patient_id, v.patient_name, v.patient_age, v.patient_gender,
                COALESCE(v.visit_type, 'opd'), {VISIT_TOKEN_NUMBER}, d.name, v.created_at,
                (SELECT MAX(pv.recorded_at) FROM patient_vitals pv WHERE pv.visit_id = v.id),
                (SELECT COUNT(*) FROM patient_vitals pv WHERE pv.visit_id = v.id)
           FROM visits v
           JOIN shifts s ON s.id = v.shift_id
           LEFT JOIN doctors d ON d.id = v.doctor_id
          WHERE s.business_date = ?1 AND v.status <> 'cancelled'
            AND COALESCE(v.visit_type, 'opd') IN ('opd', 'walkin_lab')
          ORDER BY v.created_at, v.id"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![date], |row| {
        Ok(OpdVitalsQueueRow {
            visit_id: row.get(0)?,
            patient_id: row.get(1)?,
            patient_name: row.get(2)?,
            patient_age: row.get(3)?,
            patient_gender: row.get(4)?,
            visit_type: row.get(5)?,
            token_label: row.get::<_, Option<i64>>(6)?.map(token_repo::label),
            doctor_name: row.get(7)?,
            created_at: row.get(8)?,
            last_vitals_at: row.get(9)?,
            vitals_count: row.get(10)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Names ordered on the visit for the prescription: single tests by name, a
/// profile once as "{name} (Profile)". Cancelled orders are left out.
pub fn advised_tests(connection: &Connection, visit_id: i64) -> Result<Vec<String>, AppError> {
    let mut statement = connection.prepare(
        "SELECT CASE WHEN p.id IS NOT NULL THEN p.name || ' (Profile)' ELSE t.name END
           FROM lab_order_items i
           JOIN lab_orders o ON o.id = i.lab_order_id
           JOIN lab_tests t ON t.id = i.lab_test_id
           LEFT JOIN lab_profiles p ON p.id = i.ordered_via_profile_id
          WHERE o.visit_id = ?1 AND o.status <> 'cancelled'
          ORDER BY o.id, i.id",
    )?;
    let rows = statement.query_map(params![visit_id], |row| row.get::<_, String>(0))?;
    let mut names: Vec<String> = Vec::new();
    for name in rows {
        let name = name?;
        if !names.contains(&name) {
            names.push(name);
        }
    }
    Ok(names)
}
