use std::path::Path;

use crate::db::{self, repositories::iv_repo};
use crate::errors::AppError;
use crate::models::ipd::CreateAdmission;
use crate::models::iv::{
    ConvertIvToIpd, CreateIvRecording, IvAdditive, IvFluid, IvRecording, WardIvOrder,
};
use crate::models::user::SessionUser;
use crate::models::visit::CreateVisitCharge;
use crate::services::{audit_service, doctor_scope, ipd_service, visit_service};

fn clean(required: &str, value: Option<String>, max: usize) -> Result<Option<String>, AppError> {
    let trimmed = value
        .map(|item| item.trim().to_owned())
        .filter(|item| !item.is_empty());
    if trimmed.as_ref().is_some_and(|item| item.len() > max) {
        return Err(AppError::Validation(format!(
            "{required} must be at most {max} characters"
        )));
    }
    Ok(trimmed)
}

pub fn create(
    db_path: &Path,
    actor: &SessionUser,
    input: CreateIvRecording,
) -> Result<IvRecording, AppError> {
    let mut input = input;
    input.medicine_name = input.medicine_name.trim().to_owned();
    if input.medicine_name.is_empty() || input.medicine_name.len() > 120 {
        return Err(AppError::Validation(
            "Medicine name must be 1-120 characters".into(),
        ));
    }
    input.dosage = clean("Dosage", input.dosage, 80)?;
    input.frequency = clean("Frequency", input.frequency, 80)?;
    input.reason = clean("Reason", input.reason, 300)?;
    if input.visit_id <= 0 {
        return Err(AppError::Validation("visitId must be positive".into()));
    }
    if let Some(rate) = input.rate_ml_hr {
        if rate <= 0 {
            return Err(AppError::Validation("rateMlHr must be positive".into()));
        }
    }
    if let Some(volume) = input.volume_ml {
        if volume <= 0 {
            return Err(AppError::Validation("volumeMl must be positive".into()));
        }
    }
    for additive in &mut input.additives {
        additive.name = additive.name.trim().to_owned();
        if additive.name.is_empty() || additive.name.len() > 120 {
            return Err(AppError::Validation(
                "Additive name must be 1-120 characters".into(),
            ));
        }
        additive.dose = clean("Additive dose", additive.dose.clone(), 80)?;
    }

    let mut connection = db::open(db_path)?;
    doctor_scope::ensure_visit_access(&connection, actor, input.visit_id)?;
    let visit = crate::db::repositories::visit_repo::find_summary(&connection, input.visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {}", input.visit_id)))?;
    if visit.status == "cancelled" {
        return Err(AppError::Domain {
            code: "VISIT_CANCELLED",
            message: "Cannot record IV medication on a cancelled visit".into(),
        });
    }
    let doctor_id = doctor_scope::scope(actor)
        .or(visit.doctor_id)
        .ok_or_else(|| {
            AppError::Validation("Assign a doctor before recording IV medication".into())
        })?;
    if doctor_scope::scope(actor).is_none() {
        let doctor = crate::db::repositories::doctor_repo::find_by_id(&connection, doctor_id)?
            .ok_or_else(|| AppError::NotFound(format!("doctor {doctor_id}")))?;
        if !doctor.active {
            return Err(AppError::Domain {
                code: "DOCTOR_INACTIVE",
                message: "The visiting doctor is inactive".into(),
            });
        }
    }

    // A catalog fluid prices the order and books one charge, at order time
    // (never at start). A plain free-text IV (no fluid_id) is unpriced, as
    // before — it never blocks or requires a rate (some IVs are PRN).
    let mut charge_amount_paise: i64 = 0;
    let mut charge_description = input.medicine_name.clone();
    if let Some(fluid_id) = input.fluid_id {
        let fluid = iv_repo::find_fluid(&connection, fluid_id)?
            .ok_or_else(|| AppError::NotFound(format!("IV fluid {fluid_id}")))?;
        if !fluid.active {
            return Err(AppError::Domain {
                code: "IV_FLUID_INACTIVE",
                message: "This IV fluid is no longer active".into(),
            });
        }
        charge_amount_paise += fluid.price_paise;
        let additive_ids: Vec<i64> = input.additives.iter().filter_map(|a| a.additive_id).collect();
        let catalog_additives = iv_repo::find_additives_by_ids(&connection, &additive_ids)?;
        let mut description = fluid.name.clone();
        if let Some(volume) = input.volume_ml {
            description.push_str(&format!(" {volume}ml"));
        }
        for additive in &input.additives {
            let price = additive
                .additive_id
                .and_then(|id| catalog_additives.iter().find(|row| row.id == id))
                .map(|catalog| catalog.price_paise)
                .unwrap_or(0);
            charge_amount_paise += price;
            description.push_str(" + ");
            description.push_str(&additive.name);
            if let Some(dose) = &additive.dose {
                description.push(' ');
                description.push_str(dose);
            }
        }
        charge_description = description;
    }

    let transaction = connection.transaction()?;
    let id = iv_repo::create(&transaction, &input, doctor_id, &actor.username)?;
    if input.fluid_id.is_some() {
        visit_service::add_charge_in(
            &transaction,
            CreateVisitCharge {
                visit_id: input.visit_id,
                category: "pharmacy".into(),
                description: format!("IV: {charge_description}").chars().take(200).collect(),
                amount_paise: charge_amount_paise,
                paid_method: None,
                paid_reference: None,
            },
            &actor.username,
        )?;
    }
    audit_service::record_in(
        &transaction,
        "iv.recording.create",
        "visit",
        Some(&input.visit_id.to_string()),
        &format!(
            "IV medication {} recorded for visit {}",
            input.medicine_name, input.visit_id
        ),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    drop(connection);

    let connection = db::open(db_path)?;
    iv_repo::find_by_visit(&connection, input.visit_id)?
        .into_iter()
        .find(|item| item.id == id)
        .ok_or_else(|| AppError::InvariantViolated("IV recording disappeared".into()))
}

/// The IV fluid catalog for the doctor's ordering picker. Prices are shown
/// here deliberately (never on a patient-level IV read) so the doctor sees a
/// running total while ordering.
pub fn list_fluids(db_path: &Path) -> Result<Vec<IvFluid>, AppError> {
    iv_repo::list_fluids(&db::open(db_path)?, false)
}

pub fn list_additives(db_path: &Path) -> Result<Vec<IvAdditive>, AppError> {
    iv_repo::list_additives(&db::open(db_path)?, false)
}

/// Active IVs across every patient the doctor is seeing, for the doctor's
/// mobile "IVs running in your patients" card. Read-only; never money.
pub fn active_for_doctor(
    db_path: &Path,
    actor: &SessionUser,
) -> Result<Vec<WardIvOrder>, AppError> {
    let connection = db::open(db_path)?;
    let doctor_id = doctor_scope::scope(actor).ok_or_else(|| AppError::Domain {
        code: "FORBIDDEN",
        message: "Only a doctor login has active IV patients".into(),
    })?;
    iv_repo::find_active_by_doctor(&connection, doctor_id)
}

pub fn pending(db_path: &Path) -> Result<Vec<IvRecording>, AppError> {
    iv_repo::list_pending(&db::open(db_path)?)
}

pub fn for_visit(db_path: &Path, visit_id: i64) -> Result<Vec<IvRecording>, AppError> {
    if visit_id <= 0 {
        return Err(AppError::Validation("visitId must be positive".into()));
    }
    iv_repo::find_by_visit(&db::open(db_path)?, visit_id)
}

/// A patient's IV orders, newest first. Doctors see their own orders only.
pub fn for_patient(
    db_path: &Path,
    patient_id: i64,
    actor: &SessionUser,
) -> Result<Vec<IvRecording>, AppError> {
    let connection = db::open(db_path)?;
    doctor_scope::ensure_patient_read(&connection, actor, patient_id)?;
    let mut recordings = iv_repo::find_by_patient(&connection, patient_id)?;
    if let Some(doctor_id) = doctor_scope::read_scope(&connection, actor)? {
        recordings.retain(|recording| recording.doctor_id == doctor_id);
    }
    Ok(recordings)
}

/// Front-desk conversion: the existing `admit` service owns all bed and
/// duplicate-stay guards. This wrapper only proves the IV order exists and
/// links the admission back to the original OPD visit.
pub fn convert_to_ipd(
    db_path: &Path,
    actor: &SessionUser,
    input: ConvertIvToIpd,
) -> Result<crate::models::ipd::Admission, AppError> {
    if input.visit_id <= 0 || input.bed_id <= 0 {
        return Err(AppError::Validation(
            "visitId and bedId must be positive".into(),
        ));
    }
    let notes = clean("Notes", input.notes, 300)?;
    let connection = db::open(db_path)?;
    let recordings = iv_repo::find_by_visit(&connection, input.visit_id)?;
    if recordings.is_empty() {
        return Err(AppError::Domain {
            code: "IV_RECORDING_REQUIRED",
            message: "Record IV medication before converting to inpatient".into(),
        });
    }
    let visit = crate::db::repositories::visit_repo::find_summary(&connection, input.visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {}", input.visit_id)))?;
    let patient_id = visit
        .patient_id
        .ok_or_else(|| AppError::Validation("Visit has no linked patient".into()))?;
    let doctor_id = visit.doctor_id;
    drop(connection);

    let admission = ipd_service::admit(
        db_path,
        CreateAdmission {
            patient_id,
            bed_id: input.bed_id,
            doctor_id,
            visit_id: Some(input.visit_id),
            daily_rate_paise: None,
            notes,
        },
        &actor.username,
    )?;
    audit_service::record(
        db_path,
        "iv.converted_to_ipd",
        "visit",
        Some(&input.visit_id.to_string()),
        &format!(
            "OPD visit {} converted to IPD admission {}",
            input.visit_id, admission.id
        ),
        Some(&actor.username),
    )?;
    Ok(admission)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;
    use crate::models::patient::CreatePatient;
    use crate::models::shift::OpenShift;
    use crate::models::user::Role;
    use crate::services::{doctor_service, patient_service, shift_service, visit_service};
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_path(tag: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bch-iv-{tag}-{nanos}.db"))
    }

    #[test]
    fn recording_requires_a_visit_and_is_scoped_to_its_doctor() {
        let path = test_path("scope");
        db::run_migrations(&path).expect("migrations");
        let patient = patient_service::create_or_find(
            &path,
            CreatePatient {
                name: "IV Patient".into(),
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
        .expect("patient");
        let doctor = doctor_service::create(
            &path,
            crate::models::doctor::CreateDoctor {
                name: "Dr IV".into(),
                specialty: None,
                default_fee_paise: 0,
                specialty_detail: None,
            },
        )
        .expect("doctor");
        let shift = shift_service::open(
            &path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-28".into(),
                opened_by: None,
                opening_cash_paise: 100_000,
            },
        )
        .expect("shift");
        let visit = visit_service::create(
            &path,
            crate::models::visit::CreateVisit {
                shift_id: shift.id,
                patient_id: patient.id,
                doctor_id: Some(doctor.id),
                notes: None,
            },
        )
        .expect("visit");

        let actor = SessionUser::test_as(1, "doc", "Doc", Role::Doctor, Some(doctor.id));
        let created = create(
            &path,
            &actor,
            CreateIvRecording {
                visit_id: visit.id,
                medicine_name: "Normal saline".into(),
                dosage: Some("1 L".into()),
                frequency: Some("once".into()),
                reason: Some("Dehydration".into()),
                fluid_id: None,
                volume_ml: None,
                rate_ml_hr: None,
                additives: Vec::new(),
            },
        )
        .expect("recording");
        assert_eq!(created.visit_id, visit.id);
        assert_eq!(created.doctor_id, doctor.id);

        let other = SessionUser::test_as(2, "other", "Other", Role::Doctor, Some(doctor.id + 1));
        assert!(matches!(
            create(
                &path,
                &other,
                CreateIvRecording {
                    visit_id: visit.id,
                    medicine_name: "IV drug".into(),
                    dosage: None,
                    frequency: None,
                    reason: None,
                    fluid_id: None,
                    volume_ml: None,
                    rate_ml_hr: None,
                    additives: Vec::new(),
                },
            ),
            Err(AppError::Domain { code, .. }) if code == "FORBIDDEN"
        ));
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn catalog_fluid_prices_one_pharmacy_charge_but_free_text_iv_stays_unpriced() {
        let path = test_path("pricing");
        db::run_migrations(&path).expect("migrations");
        let patient = patient_service::create_or_find(
            &path,
            CreatePatient {
                name: "IV Priced Patient".into(),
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
        .expect("patient");
        let doctor = doctor_service::create(
            &path,
            crate::models::doctor::CreateDoctor {
                name: "Dr IV2".into(),
                specialty: None,
                default_fee_paise: 0,
                specialty_detail: None,
            },
        )
        .expect("doctor");
        let shift = shift_service::open(
            &path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-12-01".into(),
                opened_by: None,
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
        let visit = visit_service::create(
            &path,
            crate::models::visit::CreateVisit {
                shift_id: shift.id,
                patient_id: patient.id,
                doctor_id: Some(doctor.id),
                notes: None,
            },
        )
        .expect("visit");
        let actor = SessionUser::test_as(1, "doc2", "Doc2", Role::Doctor, Some(doctor.id));

        // A catalog fluid (id 1 = NS, seeded) plus one catalog additive (id 1 = KCl)
        // books one pharmacy charge for fluid price + additive price.
        let fluids = iv_repo::list_fluids(&db::open(&path).expect("open"), false).expect("fluids");
        let ns = fluids.iter().find(|fluid| fluid.short_name == "NS").expect("NS seeded");
        let additives = iv_repo::list_additives(&db::open(&path).expect("open"), false).expect("additives");
        let kcl = additives.iter().find(|item| item.short_name == "KCl").expect("KCl seeded");
        let expected_total = ns.price_paise + kcl.price_paise;

        create(
            &path,
            &actor,
            CreateIvRecording {
                visit_id: visit.id,
                medicine_name: "Normal Saline".into(),
                dosage: None,
                frequency: None,
                reason: None,
                fluid_id: Some(ns.id),
                volume_ml: Some(500),
                rate_ml_hr: Some(100),
                additives: vec![crate::models::iv::IvAdditiveInput {
                    additive_id: Some(kcl.id),
                    name: kcl.name.clone(),
                    dose: kcl.default_dose.clone(),
                }],
            },
        )
        .expect("priced iv");
        let connection = db::open(&path).expect("open");
        let charged: i64 = connection
            .query_row(
                "SELECT COALESCE(SUM(amount_paise), 0) FROM visit_charges WHERE visit_id = ?1 AND category = 'pharmacy'",
                [visit.id],
                |row| row.get(0),
            )
            .expect("charge total");
        assert_eq!(charged, expected_total);

        // A plain free-text IV (no fluid_id) is unpriced, as before.
        create(
            &path,
            &actor,
            CreateIvRecording {
                visit_id: visit.id,
                medicine_name: "PRN flush".into(),
                dosage: None,
                frequency: None,
                reason: None,
                fluid_id: None,
                volume_ml: None,
                rate_ml_hr: None,
                additives: Vec::new(),
            },
        )
        .expect("unpriced iv");
        let charge_rows: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM visit_charges WHERE visit_id = ?1 AND category = 'pharmacy'",
                [visit.id],
                |row| row.get(0),
            )
            .expect("charge rows");
        assert_eq!(charge_rows, 1, "the free-text IV never booked a second charge");
        std::fs::remove_file(path).ok();
    }
}
