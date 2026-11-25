use std::path::Path;

use crate::db::{self, repositories::doctor_repo};
use crate::errors::AppError;
use crate::models::doctor::{CreateDoctor, Doctor, UpdateDoctor};

pub fn list(db_path: &Path) -> Result<Vec<Doctor>, AppError> {
    doctor_repo::list(&db::open(db_path)?)
}

pub fn create(db_path: &Path, input: CreateDoctor) -> Result<Doctor, AppError> {
    validate_name(&input.name)?;
    validate_specialty(input.specialty.as_deref())?;
    if input.default_fee_paise < 0 {
        return Err(AppError::Validation("default fee cannot be negative".into()));
    }
    doctor_repo::create(&db::open(db_path)?, &input)
}

pub fn update(db_path: &Path, id: i64, input: UpdateDoctor) -> Result<Doctor, AppError> {
    require_id(id)?;
    validate_name(&input.name)?;
    validate_specialty(input.specialty.as_deref())?;
    if input.default_fee_paise < 0 {
        return Err(AppError::Validation("default fee cannot be negative".into()));
    }
    doctor_repo::update(&db::open(db_path)?, id, &input)
}

pub fn deactivate(db_path: &Path, id: i64) -> Result<Doctor, AppError> {
    require_id(id)?;
    doctor_repo::deactivate(&db::open(db_path)?, id)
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
        return Err(AppError::Validation("specialty must be at most 100 characters".into()));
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
            },
        )
        .expect("update");
        assert_eq!(updated.default_fee_paise, 35_000);
        assert!(!updated.active);
        assert!(!deactivate(&path, doctor.id).expect("deactivate").active);
        std::fs::remove_file(path).ok();
    }
}
