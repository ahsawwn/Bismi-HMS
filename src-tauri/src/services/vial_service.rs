//! Sample tubes (migrations 050/051). The tube catalogue and each test's tubes
//! are kept by the lab; tubes are drawn at reception or the lab bench and get a
//! barcode; referral tubes travel to the external lab in a dispatch, whose cost
//! the desk later books as an expense (`dispatch.rs`). The lab never sees money.

use std::path::Path;

use rusqlite::TransactionBehavior;

use crate::db::{self, repositories::{lab_repo, vial_repo}};
use crate::errors::AppError;
use crate::models::user::SessionUser;
use crate::models::vial::{SaveVialType, TestVial, VialType};
use crate::services::audit_service;

pub mod collection;
pub mod costs;
pub mod dispatch;

pub fn list_types(db_path: &Path, include_inactive: bool) -> Result<Vec<VialType>, AppError> {
    vial_repo::list(&db::open(db_path)?, include_inactive)
}

fn clean_type(mut input: SaveVialType) -> Result<SaveVialType, AppError> {
    input.code = input.code.trim().to_uppercase();
    input.name = input.name.trim().to_owned();
    if input.code.is_empty() || input.code.len() > 20 || input.name.is_empty() || input.name.len() > 80 {
        return Err(AppError::Validation("code (1-20) and name (1-80) are required".into()));
    }
    if let Some(color) = input.cap_color.as_deref().map(str::trim).filter(|color| !color.is_empty()) {
        let hex = color.strip_prefix('#').unwrap_or("");
        if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(AppError::Validation("cap colour must look like #9B59B6".into()));
        }
    }
    if input.default_volume_ml.is_some_and(|ml| !(0.0..=5000.0).contains(&ml)) {
        return Err(AppError::Validation("volume must be 0-5000 mL".into()));
    }
    Ok(input)
}

/// Creates (`id` None) or updates a tube type; codes are unique, case ignored.
pub fn save_type(db_path: &Path, actor: &SessionUser, id: Option<i64>, input: SaveVialType) -> Result<VialType, AppError> {
    let input = clean_type(input)?;
    let mut connection = db::open(db_path)?;
    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    if vial_repo::code_taken(&tx, &input.code, id)? {
        return Err(AppError::Domain { code: "VIAL_CODE_TAKEN", message: format!("{} is already a tube code", input.code) });
    }
    let id = match id {
        Some(id) if vial_repo::update(&tx, id, &input)? => id,
        Some(id) => return Err(AppError::NotFound(format!("vial type {id}"))),
        None => vial_repo::insert(&tx, &input)?,
    };
    audit_service::record_in(&tx, "lab.vial_type.save", "vial_type", Some(&id.to_string()), &input.name, Some(&actor.username))?;
    let saved = vial_repo::find(&tx, id)?.ok_or_else(|| AppError::NotFound(format!("vial type {id}")))?;
    tx.commit()?;
    Ok(saved)
}

pub fn test_vials(db_path: &Path, lab_test_id: i64) -> Result<Vec<TestVial>, AppError> {
    vial_repo::test_vials(&db::open(db_path)?, lab_test_id)
}

/// Replaces the tubes a test needs. Referral (lab-only) tests may have tubes too:
/// the external lab still needs a sample drawn here.
pub fn set_test_vials(
    db_path: &Path,
    actor: &SessionUser,
    lab_test_id: i64,
    vials: Vec<TestVial>,
) -> Result<Vec<TestVial>, AppError> {
    let mut connection = db::open(db_path)?;
    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let test = lab_repo::find_test(&tx, lab_test_id)?.ok_or_else(|| AppError::NotFound(format!("lab test {lab_test_id}")))?;
    let mut seen = std::collections::HashSet::new();
    for vial in &vials {
        if !(0.1..=5000.0).contains(&vial.volume_ml) || !(1..=5).contains(&vial.quantity) {
            return Err(AppError::Validation("each tube needs 0.1-5000 mL and a quantity of 1-5".into()));
        }
        if !seen.insert(vial.vial_type_id) {
            return Err(AppError::Validation("list each tube type once".into()));
        }
        if !vial_repo::find(&tx, vial.vial_type_id)?.is_some_and(|kind| kind.active) {
            return Err(AppError::NotFound(format!("active vial type {}", vial.vial_type_id)));
        }
    }
    vial_repo::replace_test_vials(&tx, lab_test_id, &vials)?;
    let summary = format!("{}: {} tube type(s)", test.name, vials.len());
    audit_service::record_in(&tx, "lab.test.vials", "lab_test", Some(&lab_test_id.to_string()), &summary, Some(&actor.username))?;
    let saved = vial_repo::test_vials(&tx, lab_test_id)?;
    tx.commit()?;
    Ok(saved)
}

#[cfg(test)]
mod tests;
