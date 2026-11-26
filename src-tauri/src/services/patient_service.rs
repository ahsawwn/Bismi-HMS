use std::path::Path;

use chrono::NaiveDate;

use crate::db::{self, repositories::patient_repo};
use crate::errors::AppError;
use crate::models::patient::{CreatePatient, Patient, PatientSummary, UpdatePatient};

const GENDERS: [&str; 3] = ["male", "female", "other"];
const BLOOD_GROUPS: [&str; 8] = ["A+", "A-", "B+", "B-", "O+", "O-", "AB+", "AB-"];

pub fn list(db_path: &Path) -> Result<Vec<PatientSummary>, AppError> {
    patient_repo::list(&db::open(db_path)?)
}

pub fn search(db_path: &Path, query: &str) -> Result<Vec<Patient>, AppError> {
    let query = query.trim();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    patient_repo::search(&db::open(db_path)?, query, 20)
}

pub fn get(db_path: &Path, id: i64) -> Result<Patient, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    patient_repo::find_by_id(&db::open(db_path)?, id)?
        .ok_or_else(|| AppError::NotFound(format!("patient {id}")))
}

/// Creates a patient unless a phone number already identifies one.
pub fn create_or_find(db_path: &Path, input: CreatePatient) -> Result<Patient, AppError> {
    validate_name(&input.name)?;
    validate_optional(&input.phone, 20, "phone")?;
    validate_phone(input.phone.as_deref())?;
    validate_optional(&input.alt_phone, 20, "altPhone")?;
    validate_phone(input.alt_phone.as_deref())?;
    validate_gender(input.gender.as_deref())?;
    validate_date(input.date_of_birth.as_deref(), "dateOfBirth")?;
    validate_age(input.age_years)?;
    validate_optional(&input.address, 500, "address")?;
    validate_blood_group(input.blood_group.as_deref())?;
    validate_optional(&input.allergies, 500, "allergies")?;
    validate_optional(&input.chronic_conditions, 500, "chronicConditions")?;
    validate_optional(&input.notes, 1000, "notes")?;

    let connection = db::open(db_path)?;
    if let Some(key) = phone_key(input.phone.as_deref()) {
        if let Some(existing) = patient_repo::find_by_phone(&connection, &key)? {
            return Ok(existing);
        }
    }
    patient_repo::create(&connection, &input)
}

pub fn update(db_path: &Path, id: i64, input: UpdatePatient) -> Result<Patient, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    validate_name(&input.name)?;
    validate_optional(&input.phone, 20, "phone")?;
    validate_phone(input.phone.as_deref())?;
    validate_optional(&input.alt_phone, 20, "altPhone")?;
    validate_phone(input.alt_phone.as_deref())?;
    validate_gender(input.gender.as_deref())?;
    validate_date(input.date_of_birth.as_deref(), "dateOfBirth")?;
    validate_age(input.age_years)?;
    validate_optional(&input.address, 500, "address")?;
    validate_blood_group(input.blood_group.as_deref())?;
    validate_optional(&input.allergies, 500, "allergies")?;
    validate_optional(&input.chronic_conditions, 500, "chronicConditions")?;
    validate_optional(&input.notes, 1000, "notes")?;

    let connection = db::open(db_path)?;
    if let Some(key) = phone_key(input.phone.as_deref()) {
        if let Some(existing) = patient_repo::find_by_phone(&connection, &key)? {
            if existing.id != id {
                return Err(AppError::Domain {
                    code: "PHONE_IN_USE",
                    message: "Another patient already uses this phone number".into(),
                });
            }
        }
    }
    patient_repo::update(&connection, id, &input)
}

fn normalized(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn phone_key(value: Option<&str>) -> Option<String> {
    let key: String = normalized(value)?
        .chars()
        .filter(|character| character.is_ascii_digit())
        .collect();
    (!key.is_empty()).then_some(key)
}

fn validate_name(name: &str) -> Result<(), AppError> {
    let name = name.trim();
    if name.is_empty() || name.len() > 100 {
        Err(AppError::Validation("name must be 1-100 characters".into()))
    } else {
        Ok(())
    }
}

fn validate_optional(value: &Option<String>, max: usize, label: &str) -> Result<(), AppError> {
    if value.as_deref().is_some_and(|value| value.trim().len() > max) {
        Err(AppError::Validation(format!("{label} must be at most {max} characters")))
    } else {
        Ok(())
    }
}

fn validate_phone(value: Option<&str>) -> Result<(), AppError> {
    if value.is_some_and(|value| {
        !value.trim().is_empty()
            && !value
                .trim()
                .chars()
                .all(|character| character.is_ascii_digit() || matches!(character, '+' | ' ' | '-'))
    }) {
        Err(AppError::Validation(
            "phone may contain only digits, spaces, dashes and +".into(),
        ))
    } else {
        Ok(())
    }
}

fn validate_gender(value: Option<&str>) -> Result<(), AppError> {
    match normalized(value) {
        Some(value) if !GENDERS.contains(&value.as_str()) => {
            Err(AppError::Validation("invalid gender".into()))
        }
        _ => Ok(()),
    }
}

fn validate_blood_group(value: Option<&str>) -> Result<(), AppError> {
    match normalized(value) {
        Some(value) if !BLOOD_GROUPS.contains(&value.as_str()) => {
            Err(AppError::Validation("invalid blood group".into()))
        }
        _ => Ok(()),
    }
}

fn validate_date(value: Option<&str>, label: &str) -> Result<(), AppError> {
    if value.is_some_and(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").is_err()) {
        Err(AppError::Validation(format!("{label} must be YYYY-MM-DD")))
    } else {
        Ok(())
    }
}

fn validate_age(value: Option<i64>) -> Result<(), AppError> {
    if value.is_some_and(|age| !(0..=150).contains(&age)) {
        Err(AppError::Validation("ageYears must be 0-150".into()))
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
        std::env::temp_dir().join(format!("bismi-patient-test-{nanos}.db"))
    }

    fn sample(name: &str, phone: Option<&str>) -> CreatePatient {
        CreatePatient {
            name: name.into(),
            phone: phone.map(str::to_owned),
            alt_phone: None,
            gender: Some("female".into()),
            date_of_birth: None,
            age_years: Some(32),
            address: None,
            blood_group: None,
            allergies: None,
            chronic_conditions: None,
            notes: None,
        }
    }

    #[test]
    fn deduplicates_by_phone_but_allows_duplicate_names_without_phone() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let first = create_or_find(&path, sample("Ayesha", Some("0300-1234567"))).expect("first");
        let second = create_or_find(&path, sample("Ayesha Khan", Some("03001234567")))
            .expect("second");
        assert_eq!(first.id, second.id);

        let no_phone_one = create_or_find(&path, sample("Unknown", None)).expect("no phone one");
        let no_phone_two = create_or_find(&path, sample("Unknown", None)).expect("no phone two");
        assert_ne!(no_phone_one.id, no_phone_two.id);
        assert_eq!(list(&path).expect("list").len(), 3);
        assert_eq!(search(&path, "Ayesha").expect("search").len(), 1);
        std::fs::remove_file(path).ok();
    }
}
