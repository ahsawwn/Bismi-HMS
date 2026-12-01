//! Cleaning and checking patient fields before they are stored.

use chrono::{Datelike, Local, NaiveDate};

use super::identifiers::{canonical_cnic, canonical_phone};
use super::WALK_IN_REASON;
use crate::errors::AppError;
use crate::models::patient::{CreatePatient, UpdatePatient};

const GENDERS: [&str; 3] = ["male", "female", "other"];
const BLOOD_GROUPS: [&str; 8] = ["A+", "A-", "B+", "B-", "O+", "O-", "AB+", "AB-"];

/// Both inputs carry the same fields but are separate types.
macro_rules! clean {
    ($input:expr) => {{
        let input = $input;
        input.name = input.name.split_whitespace().collect::<Vec<_>>().join(" ");
        if input.name.is_empty() || input.name.len() > 100 {
            return Err(AppError::Validation("name must be 1-100 characters".into()));
        }
        for value in [
            &mut input.phone,
            &mut input.alt_phone,
            &mut input.cnic,
            &mut input.cnic_reason,
            &mut input.gender,
            &mut input.date_of_birth,
            &mut input.address,
            &mut input.blood_group,
            &mut input.allergies,
            &mut input.chronic_conditions,
            &mut input.notes,
        ] {
            *value = normalized(value.as_deref());
        }
        input.cnic = canonical_cnic(input.cnic.as_deref())?;
        input.phone = canonical_phone(input.phone.as_deref(), "phone")?;
        input.alt_phone = canonical_phone(input.alt_phone.as_deref(), "altPhone")?;
        one_of(input.gender.as_deref(), &GENDERS, "gender")?;
        one_of(input.blood_group.as_deref(), &BLOOD_GROUPS, "blood group")?;
        max_length(input.cnic_reason.as_deref(), 200, "cnicReason")?;
        max_length(input.address.as_deref(), 500, "address")?;
        max_length(input.allergies.as_deref(), 500, "allergies")?;
        max_length(input.chronic_conditions.as_deref(), 500, "chronicConditions")?;
        max_length(input.notes.as_deref(), 1000, "notes")?;
        let derived = age_from(input.date_of_birth.as_deref())?;
        // A date of birth is more exact than a remembered age.
        input.age_years = derived.or(input.age_years);
        if input.age_years.is_some_and(|age| !(0..=150).contains(&age)) {
            return Err(AppError::Validation("ageYears must be 0-150".into()));
        }
        Ok(())
    }};
}

pub(super) fn new_patient(input: &mut CreatePatient) -> Result<(), AppError> {
    let cleaned: Result<(), AppError> = clean!(&mut *input);
    cleaned?;
    if input.cnic.is_some() {
        input.cnic_reason = None;
    } else if input.cnic_reason.is_none() {
        input.cnic_reason = Some(WALK_IN_REASON.into());
    }
    Ok(())
}

pub(super) fn updated_patient(input: &mut UpdatePatient) -> Result<(), AppError> {
    let cleaned: Result<(), AppError> = clean!(&mut *input);
    cleaned?;
    if input.cnic.is_some() {
        input.cnic_reason = None;
    }
    Ok(())
}

pub(super) fn blank(value: Option<&str>) -> bool {
    normalized(value).is_none()
}

fn normalized(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn one_of(value: Option<&str>, allowed: &[&str], label: &str) -> Result<(), AppError> {
    match value {
        Some(value) if !allowed.contains(&value) => {
            Err(AppError::Validation(format!("invalid {label}")))
        }
        _ => Ok(()),
    }
}

pub(super) fn max_length(value: Option<&str>, max: usize, label: &str) -> Result<(), AppError> {
    // Characters, not bytes: Urdu text takes two bytes a letter.
    if value.is_some_and(|value| value.chars().count() > max) {
        return Err(AppError::Validation(format!(
            "{label} must be at most {max} characters"
        )));
    }
    Ok(())
}

fn age_from(date_of_birth: Option<&str>) -> Result<Option<i64>, AppError> {
    let Some(value) = date_of_birth else { return Ok(None) };
    let born = NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| AppError::Validation("dateOfBirth must be YYYY-MM-DD".into()))?;
    let today = Local::now().date_naive();
    if born > today {
        return Err(AppError::Validation("dateOfBirth cannot be in the future".into()));
    }
    let had_birthday = (today.month(), today.day()) >= (born.month(), born.day());
    Ok(Some(i64::from(today.year() - born.year()) - i64::from(!had_birthday)))
}
