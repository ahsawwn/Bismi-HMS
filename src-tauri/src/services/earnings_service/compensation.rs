//! Saving share config (admin). Each save writes today's rate row, so the new
//! percentages apply from today on and earlier days keep the rate they had.

use std::path::Path;

use rusqlite::TransactionBehavior;

use super::today;
use crate::db::{self, repositories::earnings_repo::config::{self, Rate}};
use crate::errors::AppError;
use crate::models::earnings::{Compensation, SaveDoctorCompensation, SaveStaffCompensation};
use crate::services::audit_service;

/// Only lab techs and nurses take a share; accountants and other staff are salaried.
pub const SHARE_STAFF_ROLES: [&str; 2] = ["technician", "nurse"];

fn percent(value: f64, label: &str) -> Result<f64, AppError> {
    if !value.is_finite() || !(0.0..=100.0).contains(&value) {
        return Err(AppError::Validation(format!("{label} share must be between 0 and 100%")));
    }
    Ok((value * 100.0).round() / 100.0)
}

pub fn doctor_compensation(db_path: &Path, id: i64) -> Result<Compensation, AppError> {
    config::doctor(&db::open(db_path)?, id)?.ok_or_else(|| AppError::NotFound(format!("doctor {id}")))
}

pub fn staff_compensation(db_path: &Path, id: i64) -> Result<Compensation, AppError> {
    config::staff(&db::open(db_path)?, id)?.ok_or_else(|| AppError::NotFound(format!("staff {id}")))
}

pub fn save_doctor_compensation(
    db_path: &Path,
    id: i64,
    input: SaveDoctorCompensation,
    actor: &str,
) -> Result<Compensation, AppError> {
    if input.base_salary_paise < 0 {
        return Err(AppError::Validation("base salary cannot be negative".into()));
    }
    let consultation = percent(input.consultation_share_percent, "Consultation")?;
    let lab = percent(input.lab_share_percent, "Lab")?;
    let home = percent(input.home_visit_share_percent, "Home visit")?;
    if input.share_enabled && consultation + lab + home <= 0.0 {
        return Err(AppError::Domain {
            code: "SHARE_REQUIRED",
            message: "Set at least one share above 0%, or turn shares off".into(),
        });
    }
    let mut conn = db::open(db_path)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let mut current = config::doctor(&tx, id)?.ok_or_else(|| AppError::NotFound(format!("doctor {id}")))?;
    current.base_salary_paise = input.base_salary_paise;
    current.share_enabled = input.share_enabled;
    current.consultation_share_percent = consultation;
    current.lab_share_percent = lab;
    current.home_visit_share_percent = home;
    current.home_visit_enabled = input.home_visit_enabled;
    config::save_doctor(&tx, id, &current)?;
    let rate = Rate {
        effective_from: today(),
        enabled: input.share_enabled,
        consultation,
        lab,
        home_visit: home,
    };
    config::upsert_rate(&tx, "doctor", id, &rate, actor)?;
    audit_service::record_in(
        &tx,
        "earnings.config",
        "doctor",
        Some(&id.to_string()),
        &format!(
            "{}: shares {} (consult {consultation}%, lab {lab}%, home visit {home}%), base {} paisa/month",
            current.name,
            if input.share_enabled { "on" } else { "off" },
            input.base_salary_paise
        ),
        Some(actor),
    )?;
    let saved = config::doctor(&tx, id)?.ok_or_else(|| AppError::NotFound(format!("doctor {id}")))?;
    tx.commit()?;
    Ok(saved)
}

pub fn save_staff_compensation(
    db_path: &Path,
    id: i64,
    input: SaveStaffCompensation,
    actor: &str,
) -> Result<Compensation, AppError> {
    let lab = percent(input.lab_share_percent, "Lab")?;
    if input.share_enabled && lab <= 0.0 {
        return Err(AppError::Domain {
            code: "SHARE_REQUIRED",
            message: "Set a lab share above 0%, or turn shares off".into(),
        });
    }
    let mut conn = db::open(db_path)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let staff = config::staff(&tx, id)?.ok_or_else(|| AppError::NotFound(format!("staff {id}")))?;
    if input.share_enabled && !SHARE_STAFF_ROLES.contains(&staff.role.as_str()) {
        return Err(AppError::Domain {
            code: "SHARE_NOT_ALLOWED",
            message: "Only lab technicians and nurses take a share; this role is salaried".into(),
        });
    }
    config::save_staff(&tx, id, input.share_enabled, lab)?;
    let rate = Rate { effective_from: today(), enabled: input.share_enabled, lab, ..Default::default() };
    config::upsert_rate(&tx, "staff", id, &rate, actor)?;
    audit_service::record_in(
        &tx,
        "earnings.config",
        "staff",
        Some(&id.to_string()),
        &format!("{}: lab share {} at {lab}%", staff.name, if input.share_enabled { "on" } else { "off" }),
        Some(actor),
    )?;
    let saved = config::staff(&tx, id)?.ok_or_else(|| AppError::NotFound(format!("staff {id}")))?;
    tx.commit()?;
    Ok(saved)
}
