use std::path::Path;

use crate::db::{self, repositories::ipd_repo};
use crate::errors::AppError;
use crate::models::ipd::{
    Admission, Bed, BedTransfer, CreateAdmission, CreateBed, CreateWard, DischargeAdmission,
    IpdSummary, TransferAdmission, UpdateBed, UpdateWard, Ward,
};
use crate::models::user::{Role, SessionUser};
use crate::services::audit_service;

const WARD_TYPES: [&str; 7] = [
    "general",
    "private",
    "semi_private",
    "icu",
    "emergency",
    "maternity",
    "pediatric",
];
/// Occupancy is changed by admit/discharge/transfer; this endpoint only edits
/// the other fields or keeps the current occupancy unchanged.
const EDITABLE_BED_STATUSES: [&str; 3] = ["available", "maintenance", "occupied"];

pub fn list_wards(db_path: &Path) -> Result<Vec<Ward>, AppError> {
    ipd_repo::list_wards(&db::open(db_path)?)
}

pub fn create_ward(db_path: &Path, input: CreateWard, actor: &str) -> Result<Ward, AppError> {
    let input = clean_ward(input);
    validate_ward(
        &input.name,
        &input.ward_type,
        input.floor.as_deref(),
        input.notes.as_deref(),
    )?;
    let connection = db::open(db_path)?;
    let ward = map_conflict(
        ipd_repo::create_ward(&connection, &input),
        "WARD_NAME_TAKEN",
        "An active ward with that name already exists",
    )?;
    audit_service::record_in(
        &connection,
        "IPD_WARD_CREATED",
        "ward",
        Some(&ward.id.to_string()),
        &format!("Ward {} created", ward.name),
        Some(actor),
    )?;
    Ok(ward)
}

pub fn update_ward(
    db_path: &Path,
    id: i64,
    input: UpdateWard,
    actor: &str,
) -> Result<Ward, AppError> {
    require_id(id)?;
    let input = clean_update_ward(input);
    validate_ward(
        &input.name,
        &input.ward_type,
        input.floor.as_deref(),
        input.notes.as_deref(),
    )?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let existing = ipd_repo::find_ward(&transaction, id)?
        .ok_or_else(|| AppError::NotFound(format!("ward {id}")))?;
    if existing.active && !input.active {
        let active = ipd_repo::active_admissions_in_ward(&transaction, id)?;
        if active > 0 {
            return Err(domain(
                "WARD_HAS_ACTIVE_ADMISSIONS",
                "Discharge patients before deactivating this ward",
            ));
        }
    }
    let ward = map_conflict(
        ipd_repo::update_ward(&transaction, id, &input),
        "WARD_NAME_TAKEN",
        "An active ward with that name already exists",
    )?;
    audit_service::record_in(
        &transaction,
        "IPD_WARD_UPDATED",
        "ward",
        Some(&id.to_string()),
        &format!("Ward {} updated", ward.name),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(ward)
}

pub fn list_beds(db_path: &Path, actor: &SessionUser) -> Result<Vec<Bed>, AppError> {
    let beds = ipd_repo::list_beds(&db::open(db_path)?)?;
    Ok(beds.into_iter().map(|bed| redact_bed(bed, actor)).collect())
}

pub fn create_bed(db_path: &Path, input: CreateBed, actor: &str) -> Result<Bed, AppError> {
    let input = clean_bed(input);
    require_id(input.ward_id)?;
    validate_bed_number(&input.bed_number)?;
    validate_rate(input.daily_rate_paise)?;
    validate_notes(input.notes.as_deref())?;
    let connection = db::open(db_path)?;
    let ward = ipd_repo::find_ward(&connection, input.ward_id)?
        .ok_or_else(|| AppError::NotFound(format!("ward {}", input.ward_id)))?;
    if !ward.active {
        return Err(domain(
            "WARD_INACTIVE",
            "Cannot add beds to an inactive ward",
        ));
    }
    let bed = map_conflict(
        ipd_repo::create_bed(&connection, &input),
        "BED_NUMBER_TAKEN",
        "That bed number is already used in this ward",
    )?;
    audit_service::record_in(
        &connection,
        "IPD_BED_CREATED",
        "bed",
        Some(&bed.id.to_string()),
        &format!("Bed {} added to {}", bed.bed_number, ward.name),
        Some(actor),
    )?;
    Ok(bed)
}

pub fn update_bed(db_path: &Path, id: i64, input: UpdateBed, actor: &str) -> Result<Bed, AppError> {
    require_id(id)?;
    let input = clean_update_bed(input);
    require_id(input.ward_id)?;
    validate_bed_number(&input.bed_number)?;
    validate_rate(input.daily_rate_paise)?;
    validate_notes(input.notes.as_deref())?;
    if !EDITABLE_BED_STATUSES.contains(&input.status.as_str()) {
        return Err(AppError::Validation("unknown bed status".into()));
    }

    let connection = db::open(db_path)?;
    let existing = ipd_repo::find_bed(&connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("bed {id}")))?;
    if existing.status != input.status
        && (existing.status == "occupied" || input.status == "occupied")
    {
        return Err(domain(
            "BED_OCCUPIED",
            "Use admit, discharge or transfer to change bed occupancy",
        ));
    }
    let ward = ipd_repo::find_ward(&connection, input.ward_id)?
        .ok_or_else(|| AppError::NotFound(format!("ward {}", input.ward_id)))?;
    if !ward.active && input.ward_id != existing.ward_id {
        return Err(domain(
            "WARD_INACTIVE",
            "Cannot move a bed to an inactive ward",
        ));
    }
    let bed = map_conflict(
        ipd_repo::update_bed(&connection, id, &input),
        "BED_NUMBER_TAKEN",
        "That bed number is already used in this ward",
    )?;
    audit_service::record_in(
        &connection,
        "IPD_BED_UPDATED",
        "bed",
        Some(&id.to_string()),
        &format!("Bed {} updated", bed.bed_number),
        Some(actor),
    )?;
    Ok(bed)
}

pub fn list_admissions(db_path: &Path, actor: &SessionUser) -> Result<Vec<Admission>, AppError> {
    let admissions = ipd_repo::list_admissions(&db::open(db_path)?)?;
    let scope = crate::services::doctor_scope::scope(actor);
    Ok(admissions
        .into_iter()
        .filter(|a| scope.is_none_or(|id| a.doctor_id == Some(id)))
        .map(|admission| redact_admission(admission, actor))
        .collect())
}

pub fn list_transfers(db_path: &Path) -> Result<Vec<BedTransfer>, AppError> {
    ipd_repo::list_transfers(&db::open(db_path)?)
}

/// Doctors only see transfers for their own admissions; other roles see all.
pub fn list_transfers_for(
    db_path: &Path,
    actor: &SessionUser,
) -> Result<Vec<BedTransfer>, AppError> {
    let allowed: Vec<i64> = list_admissions(db_path, actor)?
        .into_iter()
        .map(|admission| admission.id)
        .collect();
    Ok(list_transfers(db_path)?
        .into_iter()
        .filter(|transfer| allowed.contains(&transfer.admission_id))
        .collect())
}

pub fn summary(db_path: &Path) -> Result<IpdSummary, AppError> {
    let connection = db::open(db_path)?;
    let (available, occupied, maintenance) = ipd_repo::bed_counts(&connection)?;
    Ok(IpdSummary {
        active_admissions: ipd_repo::active_admission_count(&connection)?,
        available_beds: available,
        occupied_beds: occupied,
        maintenance_beds: maintenance,
    })
}

pub fn admit(db_path: &Path, input: CreateAdmission, actor: &str) -> Result<Admission, AppError> {
    let mut input = input;
    input.notes = clean_optional(input.notes);
    require_id(input.patient_id)?;
    require_id(input.bed_id)?;
    validate_notes(input.notes.as_deref())?;
    if let Some(rate) = input.daily_rate_paise {
        validate_rate(rate)?;
    }

    let mut connection = db::open(db_path)?;
    if crate::db::repositories::patient_repo::find_by_id(&connection, input.patient_id)?.is_none() {
        return Err(AppError::NotFound(format!("patient {}", input.patient_id)));
    }
    if let Some(doctor_id) = input.doctor_id {
        require_id(doctor_id)?;
        let doctor = crate::db::repositories::doctor_repo::find_by_id(&connection, doctor_id)?
            .ok_or_else(|| AppError::NotFound(format!("doctor {doctor_id}")))?;
        if !doctor.active {
            return Err(domain(
                "DOCTOR_INACTIVE",
                "The admitting doctor is inactive",
            ));
        }
    }
    if let Some(visit_id) = input.visit_id {
        require_id(visit_id)?;
        let visit = crate::db::repositories::visit_repo::find_summary(&connection, visit_id)?
            .ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
        if visit.patient_id != Some(input.patient_id) {
            return Err(domain(
                "VISIT_PATIENT_MISMATCH",
                "Visit belongs to a different patient",
            ));
        }
        if visit.status == "cancelled" {
            return Err(domain(
                "VISIT_CANCELLED",
                "Cannot admit from a cancelled visit",
            ));
        }
    }

    let bed = ipd_repo::find_bed(&connection, input.bed_id)?
        .ok_or_else(|| AppError::NotFound(format!("bed {}", input.bed_id)))?;
    let ward = ipd_repo::find_ward(&connection, bed.ward_id)?
        .ok_or_else(|| AppError::NotFound(format!("ward {}", bed.ward_id)))?;
    if !ward.active {
        return Err(domain("WARD_INACTIVE", "Cannot admit to an inactive ward"));
    }
    if bed.status == "maintenance" {
        return Err(domain("BED_NOT_AVAILABLE", "Bed is under maintenance"));
    }
    if ipd_repo::active_for_bed(&connection, input.bed_id)?.is_some() {
        return Err(domain("BED_NOT_AVAILABLE", "Bed is already occupied"));
    }
    if ipd_repo::active_for_patient(&connection, input.patient_id)?.is_some() {
        return Err(domain(
            "PATIENT_ALREADY_ADMITTED",
            "Patient already has an active admission",
        ));
    }

    let rate = input
        .daily_rate_paise
        .or(bed.daily_rate_paise)
        .ok_or_else(|| AppError::InvariantViolated("bed rate missing".into()))?;
    let transaction = connection.transaction()?;
    let admission = map_admission_conflict(ipd_repo::create_admission(
        &transaction,
        input.patient_id,
        &input,
        rate,
    ))?;
    ipd_repo::set_bed_status(&transaction, input.bed_id, "occupied")?;
    if let Some(visit_id) = input.visit_id {
        ipd_repo::set_visit_type(&transaction, visit_id, "ipd")?;
    }
    audit_service::record_in(
        &transaction,
        "IPD_ADMITTED",
        "admission",
        Some(&admission.id.to_string()),
        &format!(
            "{} admitted to bed {} ({})",
            admission.patient_name, bed.bed_number, ward.name
        ),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(admission)
}

pub fn discharge(
    db_path: &Path,
    id: i64,
    mut input: DischargeAdmission,
    actor: &str,
) -> Result<Admission, AppError> {
    require_id(id)?;
    input.notes = clean_optional(input.notes);
    validate_notes(input.notes.as_deref())?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let existing = ipd_repo::find_admission(&transaction, id)?
        .ok_or_else(|| AppError::NotFound(format!("admission {id}")))?;
    if existing.status != "admitted" {
        return Err(domain(
            "ADMISSION_NOT_ACTIVE",
            "This stay is already closed",
        ));
    }
    if !ipd_repo::discharge(&transaction, id, input.notes.as_deref())? {
        return Err(domain(
            "ADMISSION_NOT_ACTIVE",
            "This stay is already closed",
        ));
    }
    let admission = ipd_repo::find_admission(&transaction, id)?
        .ok_or_else(|| AppError::NotFound(format!("admission {id}")))?;
    ipd_repo::set_bed_status(&transaction, existing.bed_id, "available")?;
    audit_service::record_in(
        &transaction,
        "IPD_DISCHARGED",
        "admission",
        Some(&id.to_string()),
        &format!(
            "{} discharged from bed {}",
            admission.patient_name, admission.bed_number
        ),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(admission)
}

pub fn transfer(
    db_path: &Path,
    id: i64,
    input: TransferAdmission,
    actor: &str,
) -> Result<Admission, AppError> {
    require_id(id)?;
    require_id(input.to_bed_id)?;
    let reason = input.reason.trim().to_owned();
    if reason.is_empty() || reason.len() > 200 {
        return Err(AppError::Validation(
            "reason must be 1-200 characters".into(),
        ));
    }

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let existing = ipd_repo::find_admission(&transaction, id)?
        .ok_or_else(|| AppError::NotFound(format!("admission {id}")))?;
    if existing.status != "admitted" {
        return Err(domain(
            "ADMISSION_NOT_ACTIVE",
            "This stay is already closed",
        ));
    }
    if existing.bed_id == input.to_bed_id {
        return Err(domain("SAME_BED", "Patient is already in that bed"));
    }
    let bed = ipd_repo::find_bed(&transaction, input.to_bed_id)?
        .ok_or_else(|| AppError::NotFound(format!("bed {}", input.to_bed_id)))?;
    let ward = ipd_repo::find_ward(&transaction, bed.ward_id)?
        .ok_or_else(|| AppError::NotFound(format!("ward {}", bed.ward_id)))?;
    if !ward.active || bed.status == "maintenance" {
        return Err(domain(
            "BED_NOT_AVAILABLE",
            "Destination bed is not available",
        ));
    }
    if ipd_repo::active_for_bed(&transaction, input.to_bed_id)?.is_some() {
        return Err(domain(
            "BED_NOT_AVAILABLE",
            "Destination bed is already occupied",
        ));
    }
    if !ipd_repo::start_transfer(&transaction, id)? {
        return Err(domain(
            "ADMISSION_NOT_ACTIVE",
            "This stay is already closed",
        ));
    }
    ipd_repo::set_bed_status(&transaction, existing.bed_id, "available")?;
    let next = map_admission_conflict(ipd_repo::reopen_transfer(
        &transaction,
        &existing,
        input.to_bed_id,
    ))?;
    ipd_repo::set_bed_status(&transaction, input.to_bed_id, "occupied")?;
    ipd_repo::record_transfer(
        &transaction,
        next.id,
        existing.bed_id,
        input.to_bed_id,
        &reason,
        actor,
    )?;
    audit_service::record_in(
        &transaction,
        "IPD_TRANSFERRED",
        "admission",
        Some(&next.id.to_string()),
        &format!(
            "{} moved from {} to {} ({})",
            next.patient_name, existing.bed_number, bed.bed_number, reason
        ),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(next)
}

fn redact_bed(mut bed: Bed, actor: &SessionUser) -> Bed {
    if matches!(actor.role, Role::Doctor | Role::Nurse) {
        bed.daily_rate_paise = None;
    }
    bed
}

fn redact_admission(mut admission: Admission, actor: &SessionUser) -> Admission {
    if matches!(actor.role, Role::Doctor | Role::Nurse) {
        admission.daily_rate_paise = None;
    }
    admission
}

fn clean_optional(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn clean_ward(mut input: CreateWard) -> CreateWard {
    input.name = input.name.trim().to_owned();
    input.floor = clean_optional(input.floor);
    input.notes = clean_optional(input.notes);
    input
}

fn clean_update_ward(mut input: UpdateWard) -> UpdateWard {
    input.name = input.name.trim().to_owned();
    input.floor = clean_optional(input.floor);
    input.notes = clean_optional(input.notes);
    input
}

fn clean_bed(mut input: CreateBed) -> CreateBed {
    input.bed_number = input.bed_number.trim().to_owned();
    input.notes = clean_optional(input.notes);
    input
}

fn clean_update_bed(mut input: UpdateBed) -> UpdateBed {
    input.bed_number = input.bed_number.trim().to_owned();
    input.notes = clean_optional(input.notes);
    input
}

fn require_id(id: i64) -> Result<(), AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    Ok(())
}

fn domain(code: &'static str, message: &str) -> AppError {
    AppError::Domain {
        code,
        message: message.into(),
    }
}

/// SQLite extended code 2067 is a UNIQUE constraint failure. Pre-checks give
/// friendly errors in the normal case; this guards concurrent admit/transfer.
fn map_conflict<T>(
    result: Result<T, AppError>,
    code: &'static str,
    message: &str,
) -> Result<T, AppError> {
    match result {
        Err(AppError::Database(rusqlite::Error::SqliteFailure(error, _)))
            if error.extended_code == 2067 =>
        {
            Err(domain(code, message))
        }
        other => other,
    }
}

/// Both active-stay indexes can be hit by a concurrent admit or transfer,
/// so label the conflict by the indexed column SQLite reports.
fn map_admission_conflict(result: Result<Admission, AppError>) -> Result<Admission, AppError> {
    match result {
        Err(AppError::Database(rusqlite::Error::SqliteFailure(error, detail)))
            if error.extended_code == 2067 =>
        {
            if detail
                .as_deref()
                .is_some_and(|text| text.contains("admissions.bed_id"))
            {
                Err(domain("BED_NOT_AVAILABLE", "Bed is already occupied"))
            } else {
                Err(domain(
                    "PATIENT_ALREADY_ADMITTED",
                    "Patient already has an active admission",
                ))
            }
        }
        other => other,
    }
}

fn validate_ward(
    name: &str,
    ward_type: &str,
    floor: Option<&str>,
    notes: Option<&str>,
) -> Result<(), AppError> {
    let name = name.trim();
    if name.is_empty() || name.len() > 80 {
        return Err(AppError::Validation(
            "ward name must be 1-80 characters".into(),
        ));
    }
    if !WARD_TYPES.contains(&ward_type) {
        return Err(AppError::Validation("unknown ward type".into()));
    }
    if floor.is_some_and(|value| value.len() > 40) {
        return Err(AppError::Validation(
            "floor must be at most 40 characters".into(),
        ));
    }
    validate_notes(notes)
}

fn validate_bed_number(number: &str) -> Result<(), AppError> {
    let number = number.trim();
    if number.is_empty() || number.len() > 32 {
        return Err(AppError::Validation(
            "bed number must be 1-32 characters".into(),
        ));
    }
    Ok(())
}

fn validate_rate(rate: i64) -> Result<(), AppError> {
    if rate < 0 {
        return Err(AppError::Validation("daily rate cannot be negative".into()));
    }
    Ok(())
}

fn validate_notes(notes: Option<&str>) -> Result<(), AppError> {
    if notes.is_some_and(|value| value.len() > 500) {
        return Err(AppError::Validation(
            "notes must be at most 500 characters".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::db::repositories::patient_repo;
    use crate::models::doctor::CreateDoctor;
    use crate::models::patient::CreatePatient;
    use crate::services::doctor_service;

    fn test_db_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-ipd-test-{nanos}.db"))
    }

    fn actor(role: Role) -> SessionUser {
        SessionUser::test(role, None)
    }

    fn seed(path: &Path) -> (i64, i64, i64) {
        db::run_migrations(path).expect("migrations");
        let connection = db::open(path).expect("connection");
        let patient = patient_repo::create(
            &connection,
            &CreatePatient {
                name: "Indoor Patient".into(),
                phone: None,
                alt_phone: None,
                cnic: None,
                cnic_reason: None,
                gender: None,
                date_of_birth: None,
                age_years: None,
                address: None,
                blood_group: None,
                allergies: None,
                chronic_conditions: None,
                notes: None,
            },
        )
        .expect("patient")
        .id;
        let ward = create_ward(
            path,
            CreateWard {
                name: "General".into(),
                ward_type: "general".into(),
                floor: Some("1".into()),
                notes: None,
            },
            "reception",
        )
        .expect("ward");
        let bed = create_bed(
            path,
            CreateBed {
                ward_id: ward.id,
                bed_number: "G-1".into(),
                daily_rate_paise: 50_000,
                notes: None,
            },
            "reception",
        )
        .expect("bed");
        (patient, ward.id, bed.id)
    }

    fn create_patient(path: &Path, name: &str) -> i64 {
        patient_repo::create(
            &db::open(path).expect("connection"),
            &CreatePatient {
                name: name.into(),
                phone: None,
                alt_phone: None,
                cnic: None,
                cnic_reason: None,
                gender: None,
                date_of_birth: None,
                age_years: None,
                address: None,
                blood_group: None,
                allergies: None,
                chronic_conditions: None,
                notes: None,
            },
        )
        .expect("patient")
        .id
    }

    #[test]
    fn list_transfers_for_hides_other_doctors_admissions() {
        let path = test_db_path();
        let (_, ward_id, first_bed) = seed(&path);
        let make_bed = |number: &str| {
            create_bed(
                &path,
                CreateBed {
                    ward_id,
                    bed_number: number.into(),
                    daily_rate_paise: 50_000,
                    notes: None,
                },
                "reception",
            )
            .expect("bed")
            .id
        };
        let second_bed = make_bed("G-2");
        let transfer_bed = make_bed("G-3");
        let first_doctor = doctor_service::create(
            &path,
            CreateDoctor {
                name: "Dr. First".into(),
                specialty: None,
                default_fee_paise: 0,
                specialty_detail: None,
            },
        )
        .expect("first doctor");
        let second_doctor = doctor_service::create(
            &path,
            CreateDoctor {
                name: "Dr. Second".into(),
                specialty: None,
                default_fee_paise: 0,
                specialty_detail: None,
            },
        )
        .expect("second doctor");
        let own_patient = create_patient(&path, "Own patient");
        let other_patient = create_patient(&path, "Other patient");

        let own_admission = admit(
            &path,
            CreateAdmission {
                patient_id: own_patient,
                bed_id: first_bed,
                doctor_id: Some(first_doctor.id),
                visit_id: None,
                daily_rate_paise: None,
                notes: None,
            },
            "reception",
        )
        .expect("own admission");
        admit(
            &path,
            CreateAdmission {
                patient_id: other_patient,
                bed_id: second_bed,
                doctor_id: Some(second_doctor.id),
                visit_id: None,
                daily_rate_paise: None,
                notes: None,
            },
            "reception",
        )
        .expect("other admission");
        transfer(
            &path,
            own_admission.id,
            TransferAdmission {
                to_bed_id: transfer_bed,
                reason: "Closer to nursing station".into(),
            },
            "reception",
        )
        .expect("transfer");

        let first = SessionUser::test(Role::Doctor, Some(first_doctor.id));
        let second = SessionUser::test(Role::Doctor, Some(second_doctor.id));
        let first_transfers = list_transfers_for(&path, &first).expect("first transfers");
        assert_eq!(first_transfers.len(), 1);
        assert_eq!(first_transfers[0].patient_name, "Own patient");
        assert!(list_transfers_for(&path, &second)
            .expect("second transfers")
            .is_empty());
        assert_eq!(
            list_transfers_for(&path, &actor(Role::Reception))
                .expect("desk transfers")
                .len(),
            1
        );
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn admit_discharge_and_transfer_keep_one_active_stay_per_bed() {
        let path = test_db_path();
        let (patient, ward_id, bed_id) = seed(&path);
        let second_bed = create_bed(
            &path,
            CreateBed {
                ward_id,
                bed_number: "G-2".into(),
                daily_rate_paise: 60_000,
                notes: None,
            },
            "reception",
        )
        .expect("second bed");

        let admission = admit(
            &path,
            CreateAdmission {
                patient_id: patient,
                bed_id,
                doctor_id: None,
                visit_id: None,
                daily_rate_paise: None,
                notes: None,
            },
            "reception",
        )
        .expect("admit");
        assert_eq!(admission.daily_rate_paise, Some(50_000));
        assert_eq!(admission.status, "admitted");
        assert_eq!(summary(&path).expect("summary").occupied_beds, 1);

        assert_eq!(
            admit(
                &path,
                CreateAdmission {
                    patient_id: patient,
                    bed_id: second_bed.id,
                    doctor_id: None,
                    visit_id: None,
                    daily_rate_paise: None,
                    notes: None,
                },
                "reception",
            )
            .err()
            .map(|error| error.code()),
            Some("PATIENT_ALREADY_ADMITTED")
        );

        let moved = transfer(
            &path,
            admission.id,
            TransferAdmission {
                to_bed_id: second_bed.id,
                reason: "  Closer to nursing station  ".into(),
            },
            "reception",
        )
        .expect("transfer");
        assert!(moved.id != admission.id);
        assert_eq!(moved.bed_id, second_bed.id);
        let beds = list_beds(&path, &actor(Role::Reception)).expect("beds");
        assert_eq!(
            beds.iter().find(|bed| bed.id == bed_id).unwrap().status,
            "available"
        );
        assert_eq!(
            beds.iter()
                .find(|bed| bed.id == second_bed.id)
                .unwrap()
                .status,
            "occupied"
        );
        assert_eq!(
            list_admissions(&path, &actor(Role::Reception))
                .expect("admissions")
                .len(),
            2
        );
        let transfers = list_transfers(&path).expect("transfers");
        assert_eq!(transfers.len(), 1);
        assert_eq!(
            transfers[0].reason.as_deref(),
            Some("Closer to nursing station")
        );

        let discharged = discharge(
            &path,
            moved.id,
            DischargeAdmission {
                notes: Some("Sent home".into()),
            },
            "reception",
        )
        .expect("discharge");
        assert_eq!(discharged.status, "discharged");
        assert_eq!(summary(&path).expect("summary").active_admissions, 0);
        assert_eq!(
            discharge(
                &path,
                moved.id,
                DischargeAdmission { notes: None },
                "reception"
            )
            .err()
            .map(|error| error.code()),
            Some("ADMISSION_NOT_ACTIVE")
        );
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn admits_cannot_overlap_on_one_bed_or_inactive_ward() {
        let path = test_db_path();
        let (patient, ward_id, bed_id) = seed(&path);
        let second_patient = patient_repo::create(
            &db::open(&path).expect("connection"),
            &CreatePatient {
                name: "Another Patient".into(),
                phone: None,
                alt_phone: None,
                cnic: None,
                cnic_reason: None,
                gender: None,
                date_of_birth: None,
                age_years: None,
                address: None,
                blood_group: None,
                allergies: None,
                chronic_conditions: None,
                notes: None,
            },
        )
        .expect("patient")
        .id;
        admit(
            &path,
            CreateAdmission {
                patient_id: patient,
                bed_id,
                doctor_id: None,
                visit_id: None,
                daily_rate_paise: None,
                notes: None,
            },
            "reception",
        )
        .expect("first admit");
        assert_eq!(
            admit(
                &path,
                CreateAdmission {
                    patient_id: second_patient,
                    bed_id,
                    doctor_id: None,
                    visit_id: None,
                    daily_rate_paise: None,
                    notes: None,
                },
                "reception",
            )
            .err()
            .map(|error| error.code()),
            Some("BED_NOT_AVAILABLE")
        );
        assert_eq!(
            update_ward(
                &path,
                ward_id,
                UpdateWard {
                    name: "General".into(),
                    ward_type: "general".into(),
                    floor: Some("1".into()),
                    notes: None,
                    active: false,
                },
                "reception",
            )
            .err()
            .map(|error| error.code()),
            Some("WARD_HAS_ACTIVE_ADMISSIONS")
        );
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn doctor_reads_omit_rates_and_occupied_bed_stays_editable() {
        let path = test_db_path();
        let (patient, ward_id, bed_id) = seed(&path);
        admit(
            &path,
            CreateAdmission {
                patient_id: patient,
                bed_id,
                doctor_id: None,
                visit_id: None,
                daily_rate_paise: None,
                notes: None,
            },
            "reception",
        )
        .expect("admit");

        let doctor = actor(Role::Doctor);
        let doctor_beds = list_beds(&path, &doctor).expect("doctor beds");
        assert!(doctor_beds.iter().all(|bed| bed.daily_rate_paise.is_none()));
        let doctor_admissions = list_admissions(&path, &doctor).expect("doctor admissions");
        assert!(doctor_admissions
            .iter()
            .all(|admission| admission.daily_rate_paise.is_none()));
        let payload = serde_json::to_value(&doctor_beds).expect("doctor bed json");
        assert!(payload[0].get("dailyRatePaise").is_none());

        let reception = actor(Role::Reception);
        let reception_beds = list_beds(&path, &reception).expect("reception beds");
        assert_eq!(
            reception_beds
                .iter()
                .find(|bed| bed.id == bed_id)
                .and_then(|bed| bed.daily_rate_paise),
            Some(50_000)
        );

        let updated = update_bed(
            &path,
            bed_id,
            UpdateBed {
                ward_id,
                bed_number: "G-1".into(),
                status: "occupied".into(),
                daily_rate_paise: 55_000,
                notes: Some("Extra pillow".into()),
            },
            "reception",
        )
        .expect("edit occupied bed");
        assert_eq!(updated.status, "occupied");
        assert_eq!(updated.daily_rate_paise, Some(55_000));
        assert_eq!(summary(&path).expect("summary").occupied_beds, 1);
        std::fs::remove_file(path).ok();
    }
}
