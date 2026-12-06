use std::path::Path;

use chrono::NaiveDate;

use crate::db::{self, repositories::staff_repo};
use crate::errors::AppError;
use crate::models::staff::{CreateStaff, Staff, UpdateStaff};

const ROLES: [&str; 7] = [
    "doctor",
    "nurse",
    "receptionist",
    "technician",
    "admin",
    "cleaner",
    "other",
];

pub fn list(db_path: &Path) -> Result<Vec<Staff>, AppError> {
    staff_repo::list(&db::open(db_path)?)
}

pub fn create(db_path: &Path, mut input: CreateStaff) -> Result<Staff, AppError> {
    validate_name(&input.name)?;
    validate_role(&input.role)?;
    validate_salary(input.monthly_salary_paise)?;
    validate_optional(&input.phone, 20, "phone")?;
    validate_optional(&input.notes, 500, "notes")?;
    validate_date(input.joined_on.as_deref(), "joinedOn")?;
    let connection = db::open(db_path)?;
    input.assigned_ward_id = ward_for_role(&connection, &input.role, input.assigned_ward_id)?;
    staff_repo::create(&connection, &input)
}

pub fn update(db_path: &Path, id: i64, mut input: UpdateStaff) -> Result<Staff, AppError> {
    require_id(id)?;
    validate_name(&input.name)?;
    validate_role(&input.role)?;
    validate_salary(input.monthly_salary_paise)?;
    validate_optional(&input.phone, 20, "phone")?;
    validate_optional(&input.notes, 500, "notes")?;
    validate_date(input.joined_on.as_deref(), "joinedOn")?;
    let connection = db::open(db_path)?;
    input.assigned_ward_id = ward_for_role(&connection, &input.role, input.assigned_ward_id)?;
    staff_repo::update(&connection, id, &input)
}

pub fn deactivate(db_path: &Path, id: i64) -> Result<Staff, AppError> {
    require_id(id)?;
    staff_repo::set_active(&db::open(db_path)?, id, false)
}

pub fn reactivate(db_path: &Path, id: i64) -> Result<Staff, AppError> {
    require_id(id)?;
    staff_repo::set_active(&db::open(db_path)?, id, true)
}

pub(crate) fn require_id(id: i64) -> Result<(), AppError> {
    if id <= 0 {
        Err(AppError::Validation("id must be positive".into()))
    } else {
        Ok(())
    }
}

fn validate_name(name: &str) -> Result<(), AppError> {
    let name = name.trim();
    if name.is_empty() || name.len() > 100 {
        Err(AppError::Validation("name must be 1-100 characters".into()))
    } else {
        Ok(())
    }
}

fn validate_role(role: &str) -> Result<(), AppError> {
    if ROLES.contains(&role) {
        Ok(())
    } else {
        Err(AppError::Validation("invalid staff role".into()))
    }
}

/// Only nurses carry a ward; it must be an active ward. Other roles store none.
fn ward_for_role(
    connection: &rusqlite::Connection,
    role: &str,
    ward_id: Option<i64>,
) -> Result<Option<i64>, AppError> {
    use rusqlite::OptionalExtension;
    let Some(ward_id) = ward_id.filter(|_| role == "nurse") else {
        return Ok(None);
    };
    let active: Option<i64> = connection
        .query_row("SELECT active FROM wards WHERE id = ?1", [ward_id], |row| row.get(0))
        .optional()?;
    match active {
        Some(1) => Ok(Some(ward_id)),
        Some(_) => Err(AppError::Domain {
            code: "WARD_INACTIVE",
            message: "That ward is inactive".into(),
        }),
        None => Err(AppError::NotFound(format!("ward {ward_id}"))),
    }
}

fn validate_salary(paise: i64) -> Result<(), AppError> {
    if paise < 0 {
        Err(AppError::Validation("salary cannot be negative".into()))
    } else {
        Ok(())
    }
}

fn validate_optional(value: &Option<String>, max: usize, label: &str) -> Result<(), AppError> {
    if value.as_deref().is_some_and(|value| value.len() > max) {
        Err(AppError::Validation(format!(
            "{label} must be at most {max} characters"
        )))
    } else {
        Ok(())
    }
}

fn validate_date(value: Option<&str>, label: &str) -> Result<(), AppError> {
    if value.is_some_and(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").is_err()) {
        Err(AppError::Validation(format!("{label} must be YYYY-MM-DD")))
    } else {
        Ok(())
    }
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
        std::env::temp_dir().join(format!("bismi-staff-test-{nanos}.db"))
    }

    fn sample(name: &str) -> CreateStaff {
        CreateStaff {
            name: name.into(),
            role: "nurse".into(),
            phone: None,
            monthly_salary_paise: 45_000,
            joined_on: Some("2026-01-01".into()),
            notes: None,
            assigned_ward_id: None,
        }
    }

    #[test]
    fn deactivates_and_reactivates_without_deleting() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let staff = create(&path, sample("Fatima")).expect("create");
        deactivate(&path, staff.id).expect("deactivate");
        assert!(!list(&path).expect("list")[0].active);
        assert!(staff_repo::active(&db::open(&path).expect("connection"))
            .expect("active list")
            .is_empty());
        reactivate(&path, staff.id).expect("reactivate");
        assert!(list(&path).expect("list")[0].active);

        let mut invalid = sample("Bad role");
        invalid.role = "surgeon".into();
        assert!(create(&path, invalid).is_err());
        std::fs::remove_file(path).ok();
    }
}
