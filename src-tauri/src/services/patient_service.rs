use std::path::Path;

use chrono::NaiveDate;

use crate::db::{self, repositories::patient_repo};
use crate::errors::AppError;
use crate::models::patient::{CreatePatient, Patient, PatientSummary, UpdatePatient};
use crate::models::user::{Role, SessionUser};
use crate::services::doctor_scope;

const GENDERS: [&str; 3] = ["male", "female", "other"];
const BLOOD_GROUPS: [&str; 8] = ["A+", "A-", "B+", "B-", "O+", "O-", "AB+", "AB-"];

/// Wording shown to the desk when a patient genuinely has no CNIC.
pub const WALK_IN_REASON: &str = "No CNIC available (walk-in)";

pub fn list(db_path: &Path) -> Result<Vec<PatientSummary>, AppError> {
    patient_repo::list(&db::open(db_path)?)
}

/// Clinical roles can browse patients but never see billed totals.
pub fn list_clinical(db_path: &Path) -> Result<Vec<PatientSummary>, AppError> {
    Ok(list(db_path)?
        .into_iter()
        .map(|mut summary| {
            summary.total_billed_paise = 0;
            summary
        })
        .collect())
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

/// Role-aware patient list: clinical roles lose billed totals, and doctors
/// only see patients they have treated.
pub fn list_for(db_path: &Path, actor: &SessionUser) -> Result<Vec<PatientSummary>, AppError> {
    let mut patients = if matches!(actor.role, Role::Doctor | Role::Lab) {
        list_clinical(db_path)?
    } else {
        list(db_path)?
    };
    if let Some(doctor_id) = doctor_scope::scope(actor) {
        let allowed = doctor_scope::doctor_patient_ids(&db::open(db_path)?, doctor_id)?;
        patients.retain(|summary| allowed.contains(&summary.patient.id));
    }
    Ok(patients)
}

pub fn search_for(
    db_path: &Path,
    query: &str,
    actor: &SessionUser,
) -> Result<Vec<Patient>, AppError> {
    let mut patients = search(db_path, query)?;
    if let Some(doctor_id) = doctor_scope::scope(actor) {
        let allowed = doctor_scope::doctor_patient_ids(&db::open(db_path)?, doctor_id)?;
        patients.retain(|patient| allowed.contains(&patient.id));
    }
    Ok(patients)
}

pub fn get_for(db_path: &Path, id: i64, actor: &SessionUser) -> Result<Patient, AppError> {
    let patient = get(db_path, id)?;
    doctor_scope::ensure_patient_access(&db::open(db_path)?, actor, id)?;
    Ok(patient)
}

/// Desk-facing creation: a CNIC or an explicit walk-in reason is mandatory.
pub fn create_from_desk(db_path: &Path, input: CreatePatient) -> Result<Patient, AppError> {
    if normalized(input.cnic.as_deref()).is_none()
        && normalized(input.cnic_reason.as_deref()).is_none()
    {
        return Err(AppError::Validation(
            "CNIC is required; select \"No CNIC available (walk-in)\" and give a reason".into(),
        ));
    }
    create_or_find(db_path, input)
}

/// Creates a patient unless a phone number or CNIC already identifies one.
/// Internal callers (visits, reports, seeding) auto-create walk-ins, so a
/// missing CNIC is recorded with the standard walk-in reason.
pub fn create_or_find(db_path: &Path, input: CreatePatient) -> Result<Patient, AppError> {
    let mut input = input;
    validate_name(&input.name)?;
    validate_optional(&input.phone, 20, "phone")?;
    validate_phone(input.phone.as_deref())?;
    validate_optional(&input.alt_phone, 20, "altPhone")?;
    validate_phone(input.alt_phone.as_deref())?;
    validate_cnic(input.cnic.as_deref())?;
    validate_optional(&input.cnic_reason, 200, "cnicReason")?;
    validate_gender(input.gender.as_deref())?;
    validate_date(input.date_of_birth.as_deref(), "dateOfBirth")?;
    validate_age(input.age_years)?;
    validate_optional(&input.address, 500, "address")?;
    validate_blood_group(input.blood_group.as_deref())?;
    validate_optional(&input.allergies, 500, "allergies")?;
    validate_optional(&input.chronic_conditions, 500, "chronicConditions")?;
    validate_optional(&input.notes, 1000, "notes")?;

    if input.cnic.is_none() && normalized(input.cnic_reason.as_deref()).is_none() {
        input.cnic_reason = Some(WALK_IN_REASON.into());
    }

    let connection = db::open(db_path)?;
    let by_phone = phone_key(input.phone.as_deref())
        .and_then(|key| patient_repo::find_by_phone(&connection, &key).transpose())
        .transpose()?;
    let by_cnic = cnic_key(input.cnic.as_deref())
        .and_then(|key| patient_repo::find_by_cnic(&connection, &key).transpose())
        .transpose()?;

    match (by_phone, by_cnic) {
        (Some(phone), Some(cnic)) if phone.id != cnic.id => {
            return Err(AppError::PatientConflict {
                ids: vec![phone.id, cnic.id],
            });
        }
        (Some(phone), _) => return Ok(phone),
        (None, Some(cnic)) => return Ok(cnic),
        (None, None) => {}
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
    validate_cnic(input.cnic.as_deref())?;
    validate_optional(&input.cnic_reason, 200, "cnicReason")?;
    validate_gender(input.gender.as_deref())?;
    validate_date(input.date_of_birth.as_deref(), "dateOfBirth")?;
    validate_age(input.age_years)?;
    validate_optional(&input.address, 500, "address")?;
    validate_blood_group(input.blood_group.as_deref())?;
    validate_optional(&input.allergies, 500, "allergies")?;
    validate_optional(&input.chronic_conditions, 500, "chronicConditions")?;
    validate_optional(&input.notes, 1000, "notes")?;

    let connection = db::open(db_path)?;
    // Legacy patients with a null CNIC stay valid. Clearing a real CNIC needs
    // an explicit reason so the record does not silently lose identity.
    if input.cnic.is_none() && normalized(input.cnic_reason.as_deref()).is_none() {
        let current = patient_repo::find_by_id(&connection, id)?
            .ok_or_else(|| AppError::NotFound(format!("patient {id}")))?;
        if current.cnic.is_some() {
            return Err(AppError::Validation(
                "CNIC is required; select \"No CNIC available (walk-in)\" and give a reason".into(),
            ));
        }
    }

    let by_phone = phone_key(input.phone.as_deref())
        .and_then(|key| patient_repo::find_by_phone(&connection, &key).transpose())
        .transpose()?;
    let by_cnic = cnic_key(input.cnic.as_deref())
        .and_then(|key| patient_repo::find_by_cnic(&connection, &key).transpose())
        .transpose()?;

    for other in [by_phone.as_ref(), by_cnic.as_ref()].into_iter().flatten() {
        if other.id != id {
            return Err(AppError::PatientConflict {
                ids: vec![id, other.id],
            });
        }
    }
    match (&by_phone, &by_cnic) {
        (Some(phone), Some(cnic)) if phone.id != cnic.id => {
            return Err(AppError::PatientConflict {
                ids: vec![phone.id, cnic.id],
            });
        }
        _ => {}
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

fn cnic_key(value: Option<&str>) -> Option<String> {
    phone_key(value)
}

/// Pakistani CNIC: 5 digits, 7 digits, 1 check digit (#####-#######-#).
fn validate_cnic(value: Option<&str>) -> Result<(), AppError> {
    let Some(value) = normalized(value) else {
        return Ok(());
    };
    let bytes = value.as_bytes();
    let valid = bytes.len() == 15
        && bytes[5] == b'-'
        && bytes[13] == b'-'
        && bytes
            .iter()
            .enumerate()
            .all(|(index, byte)| matches!(index, 5 | 13) || byte.is_ascii_digit());
    if valid {
        Ok(())
    } else {
        Err(AppError::Validation(
            "CNIC must be in the format #####-#######-#".into(),
        ))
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

fn validate_optional(value: &Option<String>, max: usize, label: &str) -> Result<(), AppError> {
    if value
        .as_deref()
        .is_some_and(|value| value.trim().len() > max)
    {
        Err(AppError::Validation(format!(
            "{label} must be at most {max} characters"
        )))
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
            cnic: None,
            cnic_reason: None,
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
        let second =
            create_or_find(&path, sample("Ayesha Khan", Some("03001234567"))).expect("second");
        assert_eq!(first.id, second.id);

        let no_phone_one = create_or_find(&path, sample("Unknown", None)).expect("no phone one");
        let no_phone_two = create_or_find(&path, sample("Unknown", None)).expect("no phone two");
        assert_ne!(no_phone_one.id, no_phone_two.id);
        assert_eq!(list(&path).expect("list").len(), 3);
        assert_eq!(search(&path, "Ayesha").expect("search").len(), 1);
        std::fs::remove_file(path).ok();
    }

    fn with_cnic(mut patient: CreatePatient, cnic: &str) -> CreatePatient {
        patient.cnic = Some(cnic.into());
        patient.cnic_reason = None;
        patient
    }

    #[test]
    fn cnic_is_required_unless_a_walk_in_reason_is_given() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let error = create_from_desk(&path, sample("Ayesha", None)).expect_err("missing cnic");
        assert_eq!(error.code(), "VALIDATION_ERROR");

        let mut walk_in = sample("Unknown", None);
        walk_in.cnic_reason = Some(WALK_IN_REASON.into());
        let created = create_from_desk(&path, walk_in).expect("walk-in");
        assert_eq!(created.cnic_reason.as_deref(), Some(WALK_IN_REASON));

        let bad = with_cnic(sample("Bad CNIC", None), "12345-123456-1");
        assert!(create_from_desk(&path, bad).is_err());
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn deduplicates_by_cnic_and_reports_conflicting_ids_without_merging() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let first = create_from_desk(
            &path,
            with_cnic(sample("Ayesha", Some("0300-1111111")), "12345-1234567-1"),
        )
        .expect("first");
        let again = create_from_desk(
            &path,
            with_cnic(sample("Ayesha Khan", None), "12345-1234567-1"),
        )
        .expect("cnic match");
        assert_eq!(first.id, again.id);

        let other = create_from_desk(
            &path,
            with_cnic(sample("Other", Some("0300-2222222")), "99999-9999999-9"),
        )
        .expect("second patient");
        let conflicting = create_from_desk(
            &path,
            with_cnic(sample("Merged?", Some("0300-1111111")), "99999-9999999-9"),
        )
        .expect_err("two different records");
        assert_eq!(conflicting.code(), "PATIENT_CONFLICT");
        assert_eq!(
            conflicting.patient_ids(),
            Some(vec![first.id, other.id].as_slice())
        );
        assert_eq!(list(&path).expect("list").len(), 2);
        std::fs::remove_file(path).ok();
    }
}
