//! Ultrasound reports: draft → signed (locked) → reopened with a reason → signed again.

use std::path::Path;

use rusqlite::Connection;

use super::{access, dates, find_row, not_active, validate};
use crate::db::{self, repositories::{gynec_repo, ultrasound_repo, visit_repo}};
use crate::errors::AppError;
use crate::models::gynec::{UltrasoundInput, UltrasoundReport};
use crate::models::user::{Role, SessionUser};
use crate::services::{audit_service, doctor_scope};

pub(super) fn find(conn: &Connection, id: i64) -> Result<UltrasoundReport, AppError> {
    ultrasound_repo::find(conn, id)?.ok_or_else(|| AppError::NotFound(format!("ultrasound report {id}")))
}

pub(super) fn ensure_unsigned(report: &UltrasoundReport) -> Result<(), AppError> {
    if report.signed_at.is_some() {
        return Err(AppError::Domain {
            code: "ULTRASOUND_SIGNED",
            message: "This report is signed. Reopen it with a reason to change it".into(),
        });
    }
    Ok(())
}

/// The pregnancy and visit must belong to the report's patient; obstetric
/// gestation defaults to the pregnancy's dates on the scan day.
fn checked(conn: &Connection, actor: &SessionUser, input: UltrasoundInput) -> Result<UltrasoundInput, AppError> {
    let mut v = validate::ultrasound(input)?;
    if let Some(visit_id) = v.visit_id {
        doctor_scope::ensure_visit_access(conn, actor, visit_id)?;
        let visit = visit_repo::find_summary(conn, visit_id)?.ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
        if visit.patient_id != Some(v.patient_id) {
            return Err(AppError::Validation("This visit belongs to another patient".into()));
        }
    }
    if !validate::is_obstetric(&v.scan_type) {
        v.pregnancy_id = None;
        return Ok(v);
    }
    let Some(pregnancy_id) = v.pregnancy_id else { return Ok(v) };
    let row = find_row(conn, pregnancy_id)?;
    if row.patient_id != v.patient_id {
        return Err(AppError::Validation("This pregnancy belongs to another patient".into()));
    }
    if v.gestational_age_weeks.is_none() {
        let scan_day = match v.scan_date.as_deref() {
            Some(text) => dates::parse_day(text, "Scan date")?,
            None => super::today(),
        };
        let g = dates::gestation_on(dates::effective_edd(&row.edd_date, row.edd_by_scan.as_deref())?, scan_day);
        v.gestational_age_weeks = Some(g.weeks);
        v.gestational_age_days = Some(g.days);
    }
    Ok(v)
}

pub fn create_ultrasound_report(db_path: &Path, actor: &SessionUser, input: UltrasoundInput) -> Result<UltrasoundReport, AppError> {
    let conn = db::open(db_path)?;
    access::ensure_patient_write(&conn, actor, input.patient_id)?;
    let values = checked(&conn, actor, input)?;
    if let Some(pregnancy_id) = values.pregnancy_id {
        if find_row(&conn, pregnancy_id)?.status != "active" {
            return Err(not_active());
        }
    }
    let id = ultrasound_repo::insert(&conn, &values, actor.id)?;
    find(&conn, id)
}

pub fn update_ultrasound_report(db_path: &Path, actor: &SessionUser, id: i64, input: UltrasoundInput) -> Result<UltrasoundReport, AppError> {
    let conn = db::open(db_path)?;
    let report = find(&conn, id)?;
    access::ensure_patient_write(&conn, actor, report.values.patient_id)?;
    ensure_unsigned(&report)?;
    // Patient and visit never move.
    let input = UltrasoundInput { patient_id: report.values.patient_id, visit_id: report.values.visit_id, ..input };
    let values = checked(&conn, actor, input)?;
    ultrasound_repo::update(&conn, id, &values)?;
    find(&conn, id)
}

/// Signing locks the report. A dating scan's EDD becomes the pregnancy's scan EDD
/// when the pregnancy has none yet.
pub fn sign_ultrasound_report(db_path: &Path, actor: &SessionUser, id: i64) -> Result<UltrasoundReport, AppError> {
    let mut conn = db::open(db_path)?;
    let report = find(&conn, id)?;
    access::ensure_patient_write(&conn, actor, report.values.patient_id)?;
    ensure_unsigned(&report)?;
    validate::ready_to_sign(&report.values)?;
    let tx = conn.transaction()?;
    ultrasound_repo::sign(&tx, id, actor.id)?;
    if let (Some(pregnancy_id), "obstetric_dating", Some(weeks)) =
        (report.values.pregnancy_id, report.values.scan_type.as_str(), report.values.gestational_age_weeks)
    {
        let row = find_row(&tx, pregnancy_id)?;
        if row.edd_by_scan.is_none() && row.status == "active" {
            // An unset scan date is SQLite's UTC `datetime('now')`; a picked one is a bare date.
            let stamp = report.values.scan_date.as_deref().unwrap_or(&report.created_at);
            let day = dates::local_day_of_utc(stamp)?;
            let edd = dates::edd_from_scan(day, weeks, report.values.gestational_age_days.unwrap_or(0));
            gynec_repo::set_scan_edd(&tx, pregnancy_id, &edd.format("%Y-%m-%d").to_string())?;
        }
    }
    audit_service::record_in(&tx, "gynec.ultrasound.sign", "ultrasound_report", Some(&id.to_string()),
        &format!("Ultrasound report #{id} signed"), Some(&actor.username))?;
    tx.commit()?;
    find(&conn, id)
}

/// Only the signer or an admin reopens, with a reason (audited).
pub fn reopen_ultrasound_report(db_path: &Path, actor: &SessionUser, id: i64, reason: &str) -> Result<UltrasoundReport, AppError> {
    let conn = db::open(db_path)?;
    let report = find(&conn, id)?;
    access::ensure_writer(&conn, actor)?;
    if report.signed_at.is_none() {
        return Err(AppError::Domain { code: "ULTRASOUND_NOT_SIGNED", message: "This report is not signed".into() });
    }
    let reason = reason.trim();
    if reason.is_empty() {
        return Err(AppError::Validation("A reason is required to reopen a signed report".into()));
    }
    let signer: Option<i64> = conn.query_row("SELECT signed_by FROM ultrasound_reports WHERE id = ?1", [id], |r| r.get(0))?;
    if actor.role != Role::Admin && signer != Some(actor.id) {
        return Err(AppError::Domain { code: "FORBIDDEN", message: "Only the signing doctor or an admin can reopen this report".into() });
    }
    ultrasound_repo::reopen(&conn, id, actor.id, reason)?;
    audit_service::record_in(&conn, "gynec.ultrasound.reopen", "ultrasound_report", Some(&id.to_string()),
        &format!("Ultrasound report #{id} reopened: {reason}"), Some(&actor.username))?;
    find(&conn, id)
}

pub fn get_ultrasound_report(db_path: &Path, actor: &SessionUser, id: i64) -> Result<UltrasoundReport, AppError> {
    let conn = db::open(db_path)?;
    let report = find(&conn, id)?;
    access::ensure_patient_read(&conn, actor, report.values.patient_id)?;
    Ok(report)
}

pub fn list_ultrasounds(db_path: &Path, actor: &SessionUser, patient_id: i64) -> Result<Vec<UltrasoundReport>, AppError> {
    let conn = db::open(db_path)?;
    access::ensure_patient_read(&conn, actor, patient_id)?;
    ultrasound_repo::for_patient(&conn, patient_id)
}
