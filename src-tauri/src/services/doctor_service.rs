use std::path::Path;

use crate::db::{self, repositories::doctor_repo};
use crate::errors::AppError;
use crate::models::doctor::{AvailableDoctor, CreateDoctor, Doctor, UpdateDoctor};
use crate::models::user::{Role, SessionUser};

pub fn list(db_path: &Path) -> Result<Vec<Doctor>, AppError> {
    doctor_repo::list(&db::open(db_path)?)
}

pub fn create(db_path: &Path, input: CreateDoctor) -> Result<Doctor, AppError> {
    validate_name(&input.name)?;
    validate_specialty(input.specialty.as_deref())?;
    validate_specialty(input.specialty_detail.as_deref())?;
    if input.default_fee_paise < 0 {
        return Err(AppError::Validation(
            "default fee cannot be negative".into(),
        ));
    }
    doctor_repo::create(&db::open(db_path)?, &input)
}

pub fn update(db_path: &Path, id: i64, input: UpdateDoctor) -> Result<Doctor, AppError> {
    require_id(id)?;
    validate_name(&input.name)?;
    validate_specialty(input.specialty.as_deref())?;
    validate_specialty(input.specialty_detail.as_deref())?;
    if input.default_fee_paise < 0 {
        return Err(AppError::Validation(
            "default fee cannot be negative".into(),
        ));
    }
    let mut input = input;
    input.pmdc_number = input
        .pmdc_number
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    if input.pmdc_number.as_ref().is_some_and(|value| value.len() > 40) {
        return Err(AppError::Validation("PMDC number must be at most 40 characters".into()));
    }
    doctor_repo::update(&db::open(db_path)?, id, &input)
}

pub fn deactivate(db_path: &Path, id: i64) -> Result<Doctor, AppError> {
    require_id(id)?;
    doctor_repo::deactivate(&db::open(db_path)?, id)
}

pub fn list_on_duty(db_path: &Path) -> Result<Vec<Doctor>, AppError> {
    doctor_repo::list_on_duty(&db::open(db_path)?)
}

pub fn list_available_doctors(db_path: &Path) -> Result<Vec<AvailableDoctor>, AppError> {
    doctor_repo::list_available_doctors(&db::open(db_path)?)
}

/// Administrators manage any doctor; doctors manage their own duty flag.
pub fn set_duty(
    db_path: &Path,
    actor: &SessionUser,
    id: i64,
    on_duty: bool,
) -> Result<Doctor, AppError> {
    require_id(id)?;
    if !matches!(actor.role, Role::Admin | Role::Doctor) {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "Your role cannot change doctor duty".into(),
        });
    }
    let connection = db::open(db_path)?;
    let doctor = doctor_repo::find_by_id(&connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("doctor {id}")))?;
    if actor.role == Role::Doctor && actor.doctor_id != Some(id) {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "A doctor can only change their own duty status".into(),
        });
    }
    if on_duty && !doctor.active {
        return Err(AppError::Domain {
            code: "DOCTOR_INACTIVE",
            message: "An inactive doctor cannot go on duty".into(),
        });
    }
    doctor_repo::set_duty(&connection, id, on_duty)
}

fn require_id(id: i64) -> Result<(), AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    Ok(())
}

fn validate_name(name: &str) -> Result<(), AppError> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.len() > 100 {
        return Err(AppError::Validation("name must be 1-100 characters".into()));
    }
    Ok(())
}

fn validate_specialty(specialty: Option<&str>) -> Result<(), AppError> {
    if specialty.is_some_and(|value| value.len() > 100) {
        return Err(AppError::Validation(
            "specialty must be at most 100 characters".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn test_db_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-doctor-test-{nanos}.db"))
    }

    #[test]
    fn create_update_deactivate_round_trip() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let doctor = create(
            &path,
            CreateDoctor {
                name: "Dr. Rao".into(),
                specialty: Some("General".into()),
                default_fee_paise: 30_000,
                specialty_detail: None,
            },
        )
        .expect("create");
        assert_eq!(doctor.default_fee_paise, 30_000);
        assert!(doctor.active);

        let updated = update(
            &path,
            doctor.id,
            UpdateDoctor {
                name: "Dr. Rao".into(),
                specialty: None,
                default_fee_paise: 35_000,
                active: false,
                pmdc_number: Some(" 12345-P ".into()),
                specialty_detail: None,
            },
        )
        .expect("update");
        assert_eq!(updated.default_fee_paise, 35_000);
        assert!(!updated.active);
        assert_eq!(updated.pmdc_number.as_deref(), Some("12345-P"));
        assert!(!deactivate(&path, doctor.id).expect("deactivate").active);
        std::fs::remove_file(path).ok();
    }
}
