use std::path::Path;

use crate::db::{self, repositories::visit_repo};
use crate::errors::AppError;
use crate::models::visit::{
    CreateVisit, CreateVisitCharge, SetVisitStatus, Visit, VisitCharge, VisitDetail,
};

pub fn list(db_path: &Path, shift_id: Option<i64>) -> Result<Vec<Visit>, AppError> {
    let connection = db::open(db_path)?;
    match shift_id {
        Some(id) => visit_repo::list_for_shift(&connection, id),
        None => visit_repo::list(&connection),
    }
}

pub fn get(db_path: &Path, id: i64) -> Result<VisitDetail, AppError> {
    require_id(id)?;
    visit_repo::find_detail(&db::open(db_path)?, id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {id}")))
}

pub fn create(db_path: &Path, input: CreateVisit) -> Result<Visit, AppError> {
    require_id(input.shift_id)?;
    validate_patient_name(&input.patient_name)?;
    validate_optional(&input.patient_phone, 20, "phone")?;
    validate_optional(&input.notes, 500, "notes")?;
    if let Some(age) = input.patient_age {
        if !(0..=120).contains(&age) {
            return Err(AppError::Validation("age must be between 0 and 120".into()));
        }
    }
    if let Some(gender) = input.patient_gender.as_deref() {
        if !matches!(gender, "male" | "female" | "other") {
            return Err(AppError::Validation("invalid gender".into()));
        }
    }

    let connection = db::open(db_path)?;
    if !visit_repo::shift_is_open(&connection, input.shift_id)? {
        return Err(AppError::Domain {
            code: "SHIFT_CLOSED",
            message: "Visits can only be added to an open shift".into(),
        });
    }
    if let Some(doctor_id) = input.doctor_id {
        require_id(doctor_id)?;
        if !visit_repo::doctor_active(&connection, doctor_id)? {
            return Err(AppError::Validation("doctor is not active".into()));
        }
    }
    visit_repo::create(&connection, &input)
}

pub fn set_status(db_path: &Path, id: i64, input: SetVisitStatus) -> Result<Visit, AppError> {
    require_id(id)?;
    if !matches!(input.status.as_str(), "open" | "completed" | "cancelled") {
        return Err(AppError::Validation("invalid visit status".into()));
    }
    let connection = db::open(db_path)?;
    require_mutable(&connection, id)?;
    visit_repo::set_status(&connection, id, &input.status)
}

pub fn add_charge(db_path: &Path, input: CreateVisitCharge) -> Result<VisitCharge, AppError> {
    require_id(input.visit_id)?;
    if !matches!(
        input.category.as_str(),
        "doctor_fee" | "lab" | "pharmacy" | "other"
    ) {
        return Err(AppError::Validation("invalid charge category".into()));
    }
    if input.description.trim().is_empty() || input.description.len() > 200 {
        return Err(AppError::Validation(
            "description must be 1-200 characters".into(),
        ));
    }
    if input.amount_paise < 0 {
        return Err(AppError::Validation("amount cannot be negative".into()));
    }
    if let Some(method) = input.paid_method.as_deref() {
        if !matches!(method, "cash" | "card" | "online" | "unpaid") {
            return Err(AppError::Validation("invalid payment method".into()));
        }
    }

    let connection = db::open(db_path)?;
    require_mutable(&connection, input.visit_id)?;
    visit_repo::add_charge(&connection, &input)
}

pub fn delete_charge(db_path: &Path, id: i64) -> Result<bool, AppError> {
    require_id(id)?;
    let connection = db::open(db_path)?;
    let charge = visit_repo::find_charge(&connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("charge {id}")))?;
    require_mutable(&connection, charge.visit_id)?;
    visit_repo::delete_charge(&connection, id)
}

pub fn delete_visit(db_path: &Path, id: i64) -> Result<bool, AppError> {
    require_id(id)?;
    let connection = db::open(db_path)?;
    require_mutable(&connection, id)?;
    visit_repo::delete_visit(&connection, id)
}

fn require_mutable(connection: &rusqlite::Connection, visit_id: i64) -> Result<(), AppError> {
    if visit_repo::shift_closed(connection, visit_id)?.unwrap_or(false) {
        return Err(AppError::Domain {
            code: "SHIFT_CLOSED",
            message: "This visit belongs to a closed shift and is read-only".into(),
        });
    }
    if visit_repo::status(connection, visit_id)?.as_deref() == Some("cancelled") {
        return Err(AppError::Domain {
            code: "VISIT_CANCELLED",
            message: "Charges on a cancelled visit cannot be changed".into(),
        });
    }
    Ok(())
}

fn require_id(id: i64) -> Result<(), AppError> {
    if id <= 0 {
        Err(AppError::Validation("id must be positive".into()))
    } else {
        Ok(())
    }
}

fn validate_patient_name(value: &str) -> Result<(), AppError> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.len() > 100 {
        Err(AppError::Validation(
            "patient name must be 1-100 characters".into(),
        ))
    } else {
        Ok(())
    }
}

fn validate_optional(value: &Option<String>, max: usize, label: &str) -> Result<(), AppError> {
    match value {
        Some(text) if text.len() > max => Err(AppError::Validation(format!(
            "{label} must be at most {max} characters"
        ))),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::db::repositories::doctor_repo;
    use crate::db;
    use crate::models::doctor::CreateDoctor;

    fn test_db_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-visit-test-{nanos}.db"))
    }

    #[test]
    fn deleting_visit_cascades_charges() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let connection = db::open(&path).expect("open");
        let doctor = doctor_repo::create(
            &connection,
            &CreateDoctor {
                name: "Dr. Rao".into(),
                specialty: None,
                default_fee_paise: 30_000,
            },
        )
        .expect("doctor");
        let shift = crate::services::shift_service::open(
            &path,
            crate::models::shift::OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: None,
                opening_cash_paise: 100_000,
            },
        )
        .expect("shift");
        let visit = create(
            &path,
            CreateVisit {
                shift_id: shift.id,
                patient_name: "Patient".into(),
                patient_phone: None,
                patient_age: None,
                patient_gender: None,
                doctor_id: Some(doctor.id),
                notes: None,
            },
        )
        .expect("visit");
        add_charge(
            &path,
            CreateVisitCharge {
                visit_id: visit.id,
                category: "doctor_fee".into(),
                description: "Consultation".into(),
                amount_paise: 30_000,
                paid_method: Some("cash".into()),
            },
        )
        .expect("charge");
        assert!(delete_visit(&path, visit.id).expect("delete"));
        let remaining: i64 = connection
            .query_row("SELECT COUNT(*) FROM visit_charges", [], |row| row.get(0))
            .expect("count");
        assert_eq!(remaining, 0);
        drop(connection);
        std::fs::remove_file(path).ok();
    }
}
