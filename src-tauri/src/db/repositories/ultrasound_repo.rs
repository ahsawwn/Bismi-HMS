//! SQL for ultrasound reports. Signed rows are locked by a trigger
//! (`ULTRASOUND_SIGNED`) until reopened; rows are never deleted.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::gynec::{UltrasoundInput, UltrasoundReport};

const COLUMNS: &str = "r.id, r.patient_id, r.pregnancy_id, r.visit_id, r.scan_date, r.scan_type, r.referral_reason,
     r.gestational_age_weeks, r.gestational_age_days, r.bpd_mm, r.hc_mm, r.ac_mm, r.fl_mm, r.efw_grams,
     r.afi_cm, r.fetal_heart_rate, r.placenta_position, r.placenta_grade, r.fetal_presentation,
     r.number_of_fetuses, r.uterus_size, r.ovaries_findings, r.free_fluid, r.findings, r.impression,
     r.image_paths, r.signed_at, r.reopened_at, r.reopen_reason, r.created_at,
     p.name, pu.display_name, su.display_name";

const FROM: &str = "FROM ultrasound_reports r
     JOIN patients p ON p.id = r.patient_id
     LEFT JOIN users pu ON pu.id = r.performed_by
     LEFT JOIN users su ON su.id = r.signed_by";

fn map(row: &Row<'_>) -> rusqlite::Result<UltrasoundReport> {
    let paths: String = row.get(25)?;
    let image_paths: Vec<String> = serde_json::from_str(&paths).unwrap_or_default();
    Ok(UltrasoundReport {
        id: row.get(0)?,
        values: UltrasoundInput {
            patient_id: row.get(1)?,
            pregnancy_id: row.get(2)?,
            visit_id: row.get(3)?,
            scan_date: row.get(4)?,
            scan_type: row.get(5)?,
            referral_reason: row.get(6)?,
            gestational_age_weeks: row.get(7)?,
            gestational_age_days: row.get(8)?,
            bpd_mm: row.get(9)?,
            hc_mm: row.get(10)?,
            ac_mm: row.get(11)?,
            fl_mm: row.get(12)?,
            efw_grams: row.get(13)?,
            afi_cm: row.get(14)?,
            fetal_heart_rate: row.get(15)?,
            placenta_position: row.get(16)?,
            placenta_grade: row.get(17)?,
            fetal_presentation: row.get(18)?,
            number_of_fetuses: row.get(19)?,
            uterus_size: row.get(20)?,
            ovaries_findings: row.get(21)?,
            free_fluid: row.get::<_, i64>(22)? != 0,
            findings: row.get(23)?,
            impression: row.get(24)?,
        },
        image_count: image_paths.len(),
        image_paths,
        signed_at: row.get(26)?,
        reopened_at: row.get(27)?,
        reopen_reason: row.get(28)?,
        created_at: row.get(29)?,
        patient_name: row.get(30)?,
        performed_by_name: row.get(31)?,
        signed_by_name: row.get(32)?,
    })
}

pub fn insert(conn: &Connection, v: &UltrasoundInput, user_id: i64) -> Result<i64, AppError> {
    conn.execute(
        "INSERT INTO ultrasound_reports (patient_id, pregnancy_id, visit_id, scan_date, scan_type, performed_by)
         VALUES (?1, ?2, ?3, COALESCE(?4, datetime('now')), ?5, ?6)",
        params![v.patient_id, v.pregnancy_id, v.visit_id, v.scan_date, v.scan_type, user_id],
    )?;
    let id = conn.last_insert_rowid();
    update(conn, id, v)?;
    Ok(id)
}

/// Every editable field. The trigger refuses this on a signed report.
pub fn update(conn: &Connection, id: i64, v: &UltrasoundInput) -> Result<(), AppError> {
    conn.execute(
        "UPDATE ultrasound_reports SET pregnancy_id = ?2, scan_date = COALESCE(?3, scan_date), scan_type = ?4,
           referral_reason = ?5, gestational_age_weeks = ?6, gestational_age_days = ?7, bpd_mm = ?8,
           hc_mm = ?9, ac_mm = ?10, fl_mm = ?11, efw_grams = ?12, afi_cm = ?13, fetal_heart_rate = ?14,
           placenta_position = ?15, placenta_grade = ?16, fetal_presentation = ?17, number_of_fetuses = ?18,
           uterus_size = ?19, ovaries_findings = ?20, free_fluid = ?21, findings = ?22, impression = ?23
         WHERE id = ?1",
        params![id, v.pregnancy_id, v.scan_date, v.scan_type, v.referral_reason, v.gestational_age_weeks,
            v.gestational_age_days, v.bpd_mm, v.hc_mm, v.ac_mm, v.fl_mm, v.efw_grams, v.afi_cm,
            v.fetal_heart_rate, v.placenta_position, v.placenta_grade, v.fetal_presentation,
            v.number_of_fetuses, v.uterus_size, v.ovaries_findings, i64::from(v.free_fluid),
            v.findings, v.impression],
    )?;
    Ok(())
}

pub fn set_images(conn: &Connection, id: i64, paths: &[String]) -> Result<(), AppError> {
    let json = serde_json::to_string(paths).map_err(|error| AppError::Validation(error.to_string()))?;
    conn.execute("UPDATE ultrasound_reports SET image_paths = ?2 WHERE id = ?1", params![id, json])?;
    Ok(())
}

pub fn sign(conn: &Connection, id: i64, user_id: i64) -> Result<(), AppError> {
    conn.execute(
        "UPDATE ultrasound_reports SET signed_at = datetime('now'), signed_by = ?2 WHERE id = ?1 AND signed_at IS NULL",
        params![id, user_id],
    )?;
    Ok(())
}

pub fn reopen(conn: &Connection, id: i64, user_id: i64, reason: &str) -> Result<(), AppError> {
    conn.execute(
        "UPDATE ultrasound_reports SET signed_at = NULL, signed_by = NULL, reopened_at = datetime('now'),
           reopened_by = ?2, reopen_reason = ?3 WHERE id = ?1",
        params![id, user_id, reason],
    )?;
    Ok(())
}

pub fn find(conn: &Connection, id: i64) -> Result<Option<UltrasoundReport>, AppError> {
    let sql = format!("SELECT {COLUMNS} {FROM} WHERE r.id = ?1");
    Ok(conn.query_row(&sql, params![id], map).optional()?)
}

fn list(conn: &Connection, filter: &str, value: i64) -> Result<Vec<UltrasoundReport>, AppError> {
    let sql = format!("SELECT {COLUMNS} {FROM} WHERE {filter} = ?1 ORDER BY r.scan_date DESC, r.id DESC");
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(params![value], map)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn for_patient(conn: &Connection, patient_id: i64) -> Result<Vec<UltrasoundReport>, AppError> {
    list(conn, "r.patient_id", patient_id)
}

pub fn for_pregnancy(conn: &Connection, pregnancy_id: i64) -> Result<Vec<UltrasoundReport>, AppError> {
    list(conn, "r.pregnancy_id", pregnancy_id)
}

pub fn for_visit(conn: &Connection, visit_id: i64) -> Result<Vec<UltrasoundReport>, AppError> {
    list(conn, "r.visit_id", visit_id)
}
