//! Gynecology / obstetrics workflow, gated by the doctor's specialty
//! (`access::ensure_writer`). Pregnancies link to consults through ANC rows,
//! ultrasound reports are signed and then locked, and pregnancy drug warnings
//! are advisory only. Never deletes: pregnancies close with a status.

use std::path::Path;

use chrono::Local;
use rusqlite::Connection;

use crate::db::{self, repositories::{gynec_repo, patient_repo, ultrasound_repo, visit_repo}};
use crate::errors::AppError;
use crate::models::gynec::{
    AncInput, AncVisit, DrugSafety, GynecContext, ObstetricRecord, Pregnancy, PregnancyDetail,
    PregnancyInput, UpdatePregnancyInput,
};
use crate::models::user::SessionUser;
use crate::services::{audit_service, nursing_service};

pub mod access;
mod biometry;
pub mod dates;
mod delivery;
pub mod drugs;
mod images;
mod print;
pub mod prescription;
mod ultrasound;
pub mod validate;

#[cfg(test)]
mod tests;

pub use delivery::{close_pregnancy, record_delivery};
pub use images::{add_ultrasound_images, remove_ultrasound_image, ultrasound_image};
pub use print::{ultrasound_report_bytes, ultrasound_report_pdf};
pub use ultrasound::{
    create_ultrasound_report, get_ultrasound_report, list_ultrasounds, reopen_ultrasound_report,
    sign_ultrasound_report, update_ultrasound_report,
};

pub fn today() -> chrono::NaiveDate {
    Local::now().date_naive()
}

pub(crate) fn to_pregnancy(row: gynec_repo::PregnancyRow) -> Result<Pregnancy, AppError> {
    let gestation = if row.status == "active" {
        let edd = dates::effective_edd(&row.edd_date, row.edd_by_scan.as_deref())?;
        Some(dates::gestation_on(edd, today()))
    } else {
        None
    };
    Ok(Pregnancy {
        obstetric_code: format!("G{} P{} A{} L{}", row.gravida, row.para, row.abortions, row.living),
        high_risk_reasons: row
            .high_risk_reasons
            .as_deref()
            .and_then(|json| serde_json::from_str(json).ok())
            .unwrap_or_default(),
        id: row.id,
        patient_id: row.patient_id,
        lmp_date: row.lmp_date,
        edd_date: row.edd_date,
        edd_by_scan: row.edd_by_scan,
        gravida: row.gravida,
        para: row.para,
        abortions: row.abortions,
        living: row.living,
        blood_group: row.blood_group,
        high_risk: row.high_risk,
        status: row.status,
        status_note: row.status_note,
        closed_at: row.closed_at,
        created_at: row.created_at,
        gestation,
    })
}

pub(crate) fn find_row(conn: &Connection, id: i64) -> Result<gynec_repo::PregnancyRow, AppError> {
    gynec_repo::find_pregnancy(conn, id)?.ok_or_else(|| AppError::NotFound(format!("pregnancy {id}")))
}

pub(crate) fn not_active() -> AppError {
    AppError::Domain { code: "PREGNANCY_NOT_ACTIVE", message: "This pregnancy record is closed".into() }
}

fn reasons_json(reasons: &[String]) -> String {
    let cleaned: Vec<&str> = reasons.iter().map(|r| r.trim()).filter(|r| !r.is_empty()).collect();
    serde_json::to_string(&cleaned).unwrap_or_else(|_| "[]".into())
}

pub fn create_pregnancy(db_path: &Path, actor: &SessionUser, input: PregnancyInput) -> Result<Pregnancy, AppError> {
    let mut conn = db::open(db_path)?;
    access::ensure_patient_write(&conn, actor, input.patient_id)?;
    let patient = patient_repo::find_by_id(&conn, input.patient_id)?
        .ok_or_else(|| AppError::NotFound(format!("patient {}", input.patient_id)))?;
    if patient.gender.as_deref() == Some("male") {
        return Err(AppError::Domain { code: "PATIENT_NOT_FEMALE", message: "This patient is recorded as male".into() });
    }
    let lmp = dates::parse_day(&input.lmp_date, "LMP")?;
    dates::validate_lmp(lmp, today())?;
    validate::obstetric_counts(input.gravida, input.para, input.abortions, input.living)?;
    if gynec_repo::active_pregnancy(&conn, input.patient_id)?.is_some() {
        return Err(AppError::Domain {
            code: "PREGNANCY_ALREADY_ACTIVE",
            message: "This patient already has an active pregnancy record".into(),
        });
    }
    let lmp_text = lmp.format("%Y-%m-%d").to_string();
    let edd = dates::edd_from_lmp(lmp).format("%Y-%m-%d").to_string();
    let blood = validate::clean(input.blood_group.clone()).or(patient.blood_group.clone());
    let reasons = reasons_json(&input.high_risk_reasons);
    let tx = conn.transaction()?;
    let id = gynec_repo::insert_pregnancy(&tx, &gynec_repo::NewPregnancy {
        patient_id: input.patient_id,
        lmp_date: &lmp_text,
        edd_date: &edd,
        edd_by_scan: None,
        gravida: input.gravida,
        para: input.para,
        abortions: input.abortions,
        living: input.living,
        blood_group: blood.as_deref(),
        high_risk: input.high_risk,
        high_risk_reasons: &reasons,
    }, actor.id)?;
    audit_service::record_in(&tx, "gynec.pregnancy.create", "pregnancy", Some(&id.to_string()),
        &format!("Pregnancy record for patient #{} (LMP {lmp_text}, EDD {edd})", input.patient_id), Some(&actor.username))?;
    tx.commit()?;
    to_pregnancy(find_row(&conn, id)?)
}

pub fn update_pregnancy(db_path: &Path, actor: &SessionUser, id: i64, input: UpdatePregnancyInput) -> Result<Pregnancy, AppError> {
    let conn = db::open(db_path)?;
    let row = find_row(&conn, id)?;
    access::ensure_patient_write(&conn, actor, row.patient_id)?;
    if row.status != "active" {
        return Err(not_active());
    }
    let lmp = dates::parse_day(&input.lmp_date, "LMP")?;
    dates::validate_lmp(lmp, today())?;
    validate::obstetric_counts(input.gravida, input.para, input.abortions, input.living)?;
    let scan = match validate::clean(input.edd_by_scan.clone()) {
        Some(text) => Some(dates::parse_day(&text, "EDD by scan")?.format("%Y-%m-%d").to_string()),
        None => None,
    };
    let lmp_text = lmp.format("%Y-%m-%d").to_string();
    let edd = dates::edd_from_lmp(lmp).format("%Y-%m-%d").to_string();
    let blood = validate::clean(input.blood_group.clone());
    let reasons = reasons_json(&input.high_risk_reasons);
    gynec_repo::update_pregnancy(&conn, id, &gynec_repo::NewPregnancy {
        patient_id: row.patient_id,
        lmp_date: &lmp_text,
        edd_date: &edd,
        edd_by_scan: scan.as_deref(),
        gravida: input.gravida,
        para: input.para,
        abortions: input.abortions,
        living: input.living,
        blood_group: blood.as_deref(),
        high_risk: input.high_risk,
        high_risk_reasons: &reasons,
    })?;
    audit_service::record_in(&conn, "gynec.pregnancy.update", "pregnancy", Some(&id.to_string()),
        &format!("Pregnancy #{id} updated (EDD {})", scan.as_deref().unwrap_or(&edd)), Some(&actor.username))?;
    to_pregnancy(find_row(&conn, id)?)
}

pub fn get_active_pregnancy(db_path: &Path, actor: &SessionUser, patient_id: i64) -> Result<Option<Pregnancy>, AppError> {
    let conn = db::open(db_path)?;
    access::ensure_patient_read(&conn, actor, patient_id)?;
    gynec_repo::active_pregnancy(&conn, patient_id)?.map(to_pregnancy).transpose()
}

pub fn list_pregnancies(db_path: &Path, actor: &SessionUser, patient_id: i64) -> Result<Vec<Pregnancy>, AppError> {
    let conn = db::open(db_path)?;
    access::ensure_patient_read(&conn, actor, patient_id)?;
    gynec_repo::list_pregnancies(&conn, patient_id)?.into_iter().map(to_pregnancy).collect()
}

/// The nurse's view from an admission (ward-scoped).
pub fn admission_pregnancy(db_path: &Path, actor: &SessionUser, admission_id: i64) -> Result<Option<Pregnancy>, AppError> {
    let conn = db::open(db_path)?;
    nursing_service::ensure_admission(&conn, actor, admission_id)?;
    let patient_id: i64 = conn.query_row("SELECT patient_id FROM admissions WHERE id = ?1", [admission_id], |r| r.get(0))?;
    gynec_repo::active_pregnancy(&conn, patient_id)?.map(to_pregnancy).transpose()
}

pub fn obstetric_record(db_path: &Path, actor: &SessionUser, patient_id: i64) -> Result<ObstetricRecord, AppError> {
    let conn = db::open(db_path)?;
    access::ensure_patient_read(&conn, actor, patient_id)?;
    let mut pregnancies = Vec::new();
    for row in gynec_repo::list_pregnancies(&conn, patient_id)? {
        let id = row.id;
        let lmp = row.lmp_date.clone();
        pregnancies.push(PregnancyDetail {
            pregnancy: to_pregnancy(row)?,
            anc_visits: gynec_repo::list_anc(&conn, id)?,
            ultrasounds: ultrasound_repo::for_pregnancy(&conn, id)?,
            deliveries: gynec_repo::list_deliveries(&conn, id)?,
            surgeries: gynec_repo::patient_surgeries(&conn, patient_id, &lmp)?,
        });
    }
    let other_ultrasounds = ultrasound_repo::for_patient(&conn, patient_id)?
        .into_iter()
        .filter(|report| report.values.pregnancy_id.is_none())
        .collect();
    Ok(ObstetricRecord { patient_id, pregnancies, other_ultrasounds })
}

/// Everything the consult screen needs; `enabled` is false for other specialties.
pub fn consult_context(db_path: &Path, actor: &SessionUser, visit_id: i64) -> Result<GynecContext, AppError> {
    let conn = db::open(db_path)?;
    crate::services::doctor_scope::ensure_visit_read(&conn, actor, visit_id)?;
    let visit = visit_repo::find_summary(&conn, visit_id)?.ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
    let enabled = access::workflow_enabled(&conn, actor, visit.doctor_id)?;
    let Some(patient_id) = visit.patient_id.filter(|_| enabled) else {
        return Ok(GynecContext {
            enabled, patient_id: visit.patient_id, patient_gender: visit.patient_gender,
            active_pregnancy: None, anc: None, ultrasounds: Vec::new(), suggested_complaint: None,
        });
    };
    let active = gynec_repo::active_pregnancy(&conn, patient_id)?.map(to_pregnancy).transpose()?;
    let anc = match &active {
        Some(p) => gynec_repo::anc_for_visit(&conn, p.id, visit_id)?,
        None => None,
    };
    let suggested_complaint = active.as_ref().and_then(|p| p.gestation.as_ref())
        .map(|g| format!("ANC visit at {} weeks", g.weeks));
    Ok(GynecContext {
        enabled,
        patient_id: Some(patient_id),
        patient_gender: visit.patient_gender,
        active_pregnancy: active,
        anc,
        ultrasounds: ultrasound_repo::for_visit(&conn, visit_id)?,
        suggested_complaint,
    })
}

pub fn record_anc_visit(db_path: &Path, actor: &SessionUser, pregnancy_id: i64, visit_id: i64, input: AncInput) -> Result<AncVisit, AppError> {
    let conn = db::open(db_path)?;
    access::ensure_writer(&conn, actor)?;
    crate::services::doctor_scope::ensure_visit_access(&conn, actor, visit_id)?;
    let row = find_row(&conn, pregnancy_id)?;
    if row.status != "active" {
        return Err(not_active());
    }
    let visit = visit_repo::find_summary(&conn, visit_id)?.ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
    if visit.patient_id != Some(row.patient_id) {
        return Err(AppError::Validation("This visit belongs to another patient".into()));
    }
    let values = validate::anc(input)?;
    let edd = dates::effective_edd(&row.edd_date, row.edd_by_scan.as_deref())?;
    let g = dates::gestation_on(edd, today());
    gynec_repo::upsert_anc(&conn, pregnancy_id, visit_id, Some((g.weeks, g.days)), &values, actor.id)
}

pub fn check_drug_pregnancy_safety(db_path: &Path, drug_name: &str, pregnancy_weeks: Option<i64>) -> Result<DrugSafety, AppError> {
    let conn = db::open(db_path)?;
    Ok(drugs::check(&gynec_repo::active_drugs(&conn)?, drug_name, pregnancy_weeks))
}

/// Batch form for the prescription screen: one call for every medicine row.
pub fn check_drugs_pregnancy_safety(db_path: &Path, drug_names: &[String], pregnancy_weeks: Option<i64>) -> Result<Vec<DrugSafety>, AppError> {
    if drug_names.len() > 100 {
        return Err(AppError::Validation("At most 100 medicines at a time".into()));
    }
    let conn = db::open(db_path)?;
    let list = gynec_repo::active_drugs(&conn)?;
    Ok(drug_names.iter().map(|name| drugs::check(&list, name, pregnancy_weeks)).collect())
}
