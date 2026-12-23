//! Donor screening (bench entry) and the manual patient-HB fallback used by
//! the Cross-Match Report when no recent lab result exists.

use std::path::Path;

use super::{domain, ensure_enabled};
use crate::db::{
    self,
    repositories::{blood_unit_repo, cross_match_repo, donor_screening_repo},
};
use crate::errors::AppError;
use crate::models::bloodbank::{DonorScreening, SaveDonorScreeningInput};
use crate::models::user::SessionUser;
use crate::services::audit_service;

const STATUSES: [&str; 3] = ["reactive", "non_reactive", "pending"];
const MP_STATUSES: [&str; 3] = ["positive", "negative", "pending"];

fn check_status(value: Option<&str>, field: &str) -> Result<(), AppError> {
    match value {
        Some(value) if !STATUSES.contains(&value) => {
            Err(AppError::Validation(format!("{field} must be reactive, non_reactive or pending")))
        }
        _ => Ok(()),
    }
}

pub fn save_donor_screening(
    db_path: &Path,
    actor: &SessionUser,
    input: SaveDonorScreeningInput,
) -> Result<DonorScreening, AppError> {
    let connection = db::open(db_path)?;
    ensure_enabled(&connection)?;
    blood_unit_repo::find(&connection, input.blood_unit_id)?
        .ok_or_else(|| AppError::NotFound(format!("blood unit {}", input.blood_unit_id)))?;
    check_status(input.hbsag.as_deref(), "hbsag")?;
    check_status(input.anti_hcv.as_deref(), "antiHcv")?;
    check_status(input.hiv.as_deref(), "hiv")?;
    check_status(input.typhidot.as_deref(), "typhidot")?;
    check_status(input.vdrl.as_deref(), "vdrl")?;
    if let Some(mp) = input.mp.as_deref() {
        if !MP_STATUSES.contains(&mp) {
            return Err(AppError::Validation("mp must be positive, negative or pending".into()));
        }
    }
    if input.hb.is_some_and(|hb| !(0.0..=25.0).contains(&hb)) {
        return Err(AppError::Validation("Donor HB must be between 0 and 25 g/dL".into()));
    }
    donor_screening_repo::upsert(&connection, &input, actor.id)?;
    audit_service::record(db_path, "bloodbank.donor_screening", "blood_unit", Some(&input.blood_unit_id.to_string()),
        &format!("Donor screening recorded for unit {}", input.blood_unit_id), Some(&actor.username))?;
    donor_screening_repo::find_by_unit(&connection, input.blood_unit_id)?
        .ok_or_else(|| AppError::InvariantViolated("donor screening disappeared".into()))
}

pub fn get_donor_screening(db_path: &Path, unit_id: i64) -> Result<Option<DonorScreening>, AppError> {
    donor_screening_repo::find_by_unit(&db::open(db_path)?, unit_id)
}

/// Manual fallback when the patient has no HB result within 7 days
/// (DO-NOT list: never skip this; the report needs a value or a clear gap).
pub fn set_patient_hb(db_path: &Path, actor: &SessionUser, request_id: i64, hb: f64) -> Result<(), AppError> {
    if !(0.0..=25.0).contains(&hb) {
        return Err(AppError::Validation("Patient HB must be between 0 and 25 g/dL".into()));
    }
    let connection = db::open(db_path)?;
    let by_ref = format!("Manual entry by {} on {}", actor.username, chrono::Utc::now().format("%Y-%m-%d"));
    let updated = cross_match_repo::set_patient_hb_manual(&connection, request_id, hb, &by_ref)?;
    if updated == 0 {
        return Err(domain("NOTHING_TO_UPDATE", "No standing cross-match on this request"));
    }
    audit_service::record(db_path, "bloodbank.patient_hb_manual", "blood_request", Some(&request_id.to_string()),
        &format!("Patient HB entered manually ({hb} g/dL)"), Some(&actor.username))?;
    Ok(())
}
