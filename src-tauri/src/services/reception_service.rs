//! The 15-second desk flow: register the patient if new, then the visit, and
//! issue its token together. All writes share one transaction, so a failed token issue never leaves an
//! orphaned visit behind.

use std::path::Path;

use rusqlite::{Connection, TransactionBehavior};

use crate::db::{
    self,
    repositories::{doctor_repo, ipd_repo, nurse_duty_repo, patient_search_repo, visit_repo},
};
use crate::errors::AppError;
use crate::models::queue::IssueToken;
use crate::models::reception::{NewReceptionVisit, ReceptionVisitResult};
use crate::models::user::{Role, SessionUser};
use crate::models::visit::{CreateVisit, CreateVisitCharge};
use crate::services::{
    audit_service, patient_service, permission_service, queue_service, shift_service,
    visit_service,
};

pub fn create(
    db_path: &Path,
    actor: &SessionUser,
    input: NewReceptionVisit,
) -> Result<ReceptionVisitResult, AppError> {
    if !matches!(actor.role, Role::Admin | Role::Reception) {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "Your role cannot register patients at the desk".into(),
        });
    }
    // Registering a new patient needs the same permission as `create_patient`;
    // a visit for an existing record does not.
    if input.new_patient.is_some() {
        permission_service::require(db_path, actor, "edit_patients")?;
    }
    let relation = relation_of(input.patient_relation.as_deref())?;

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    // The visit joins the desk user's own running shift.
    let shift = shift_service::require_active_shift_named(&transaction, &actor.username)?;
    let patient_id = match (input.patient_id, input.new_patient) {
        (Some(id), None) => id,
        (None, Some(new)) => patient_service::register_in(&transaction, actor, new)?.id,
        _ => {
            return Err(AppError::Validation(
                "choose an existing patient or enter a new one".into(),
            ))
        }
    };
    if !input.allow_second_visit {
        ensure_no_open_visit(&transaction, patient_id, &shift.business_date)?;
    }
    let visit = visit_service::create_in(
        &transaction,
        &CreateVisit {
            shift_id: shift.id,
            patient_id,
            doctor_id: Some(input.doctor_id),
            notes: input.notes,
        },
    )?;
    let token = queue_service::issue_in(
        &transaction,
        actor,
        &IssueToken {
            visit_id: visit.id,
            doctor_id: input.doctor_id,
            business_date: shift.business_date,
        },
    )?;
    audit_service::record_in(
        &transaction,
        "visit.create",
        "visit",
        Some(&visit.id.to_string()),
        &format!(
            "Registered {} for {}",
            visit.patient_name, token.token_label
        ),
        Some(&actor.username),
    )?;
    if let Some(relation) = relation {
        visit_repo::set_patient_relation(&transaction, visit.id, relation)?;
    }
    // The doctor's fee is booked as a visit charge here, in the same
    // transaction as the visit and token, so a visit never exists without
    // its fee (or a failed charge insert never leaves an orphaned visit).
    // Never a hardcoded fallback: a doctor with no fee configured gets no
    // charge, not a guessed one.
    let doctor = doctor_repo::find_by_id(&transaction, input.doctor_id)?
        .ok_or_else(|| AppError::NotFound(format!("doctor {}", input.doctor_id)))?;
    if input.home_visit && !doctor.home_visit_enabled {
        return Err(AppError::Domain {
            code: "HOME_VISIT_DISABLED",
            message: format!("{} does not take home visits (Settings → Doctors)", doctor.name),
        });
    }
    if doctor.default_fee_paise > 0 {
        visit_service::add_charge_in(
            &transaction,
            CreateVisitCharge {
                visit_id: visit.id,
                category: "doctor_fee".into(),
                description: if input.home_visit {
                    "Home visit".into()
                } else {
                    "Consultation fee".into()
                },
                amount_paise: doctor.default_fee_paise,
                paid_method: None,
                paid_reference: None,
            },
            &actor.username,
        )?;
    }
    if input.home_visit {
        ipd_repo::set_visit_type(&transaction, visit.id, HOME_VISIT)?;
        if let Some(nurse_staff_id) = input.home_visit_nurse_staff_id {
            if !nurse_duty_repo::is_on_duty_nurse(&transaction, nurse_staff_id)? {
                return Err(AppError::Domain {
                    code: "NURSE_NOT_ON_DUTY",
                    message: "That nurse is no longer on duty".into(),
                });
            }
            nurse_duty_repo::set_home_visit_nurse(&transaction, visit.id, nurse_staff_id)?;
        }
    }
    patient_search_repo::record_view(&transaction, actor.id, patient_id)?;
    transaction.commit()?;
    Ok(ReceptionVisitResult {
        visit,
        token,
        patient_relation: relation.map(str::to_owned),
    })
}

pub const HOME_VISIT: &str = "home_visit";

const RELATIONS: [&str; 5] = ["self", "spouse", "child", "parent", "other"];

/// Blank means not recorded; anything outside the fixed list is refused.
fn relation_of(value: Option<&str>) -> Result<Option<&'static str>, AppError> {
    let Some(value) = value.map(str::trim).filter(|v| !v.is_empty()) else {
        return Ok(None);
    };
    RELATIONS
        .iter()
        .find(|known| known.eq_ignore_ascii_case(value))
        .map(|known| Some(*known))
        .ok_or_else(|| {
            AppError::Validation("relation must be self, spouse, child, parent or other".into())
        })
}

fn ensure_no_open_visit(
    connection: &Connection,
    patient_id: i64,
    business_date: &str,
) -> Result<(), AppError> {
    let Some(open) = patient_service::open_visit_on(connection, patient_id, business_date)? else {
        return Ok(());
    };
    let token = open.token_label.unwrap_or_else(|| "no token".into());
    let doctor = open.doctor_name.map(|name| format!(" with {name}")).unwrap_or_default();
    Err(AppError::Domain {
        code: "VISIT_ALREADY_OPEN",
        message: format!(
            "This patient already has an open visit ({token}{doctor}). \
             Open it or create a new visit?"
        ),
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use crate::db;
    use crate::models::doctor::CreateDoctor;
    use crate::models::patient::CreatePatient;
    use crate::models::shift::OpenShift;
    use crate::models::user::Role;
    use crate::services::{doctor_service, patient_service, shift_service, visit_service};

    use super::*;

    fn actor(role: Role) -> SessionUser {
        SessionUser::test(role, None)
    }

    fn patient(db_path: &Path) -> i64 {
        patient_service::create_or_find(
            db_path,
            CreatePatient {
                name: "Ayesha Khan".into(),
                phone: None,
                alt_phone: None,
                cnic: None,
                cnic_reason: Some(patient_service::WALK_IN_REASON.into()),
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

    fn doctor(db_path: &Path, on_duty: bool) -> i64 {
        doctor_with_fee(db_path, on_duty, 50_000)
    }

    fn doctor_with_fee(db_path: &Path, on_duty: bool, default_fee_paise: i64) -> i64 {
        let admin = actor(Role::Admin);
        let doctor = doctor_service::create(
            db_path,
            CreateDoctor {
                name: "Dr Ahmed".into(),
                specialty: Some("General Medicine".into()),
                default_fee_paise,
                specialty_detail: None,
            },
        )
        .expect("doctor");
        doctor_service::set_duty(
            db_path,
            &crate::services::events::EventBus::new(),
            &admin,
            doctor.id,
            on_duty,
            None,
        )
        .expect("duty");
        doctor.id
    }

    fn charges_for(db_path: &Path, visit_id: i64) -> Vec<(String, i64)> {
        let connection = db::open(db_path).expect("db");
        let mut stmt = connection
            .prepare("SELECT category, amount_paise FROM visit_charges WHERE visit_id = ?1")
            .expect("prepare");
        stmt.query_map([visit_id], |row| Ok((row.get(0)?, row.get(1)?)))
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("rows")
    }

    fn open_shift(db_path: &Path) {
        shift_service::open(
            db_path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-28".into(),
                opened_by: Some("tester".into()),
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
    }

    fn test_db() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-reception-{nanos}.db"))
    }

    #[test]
    fn creates_a_visit_and_token_in_one_step() {
        let db_path = test_db();
        db::run_migrations(&db_path).expect("migrations");
        open_shift(&db_path);
        let patient_id = patient(&db_path);
        let doctor_id = doctor(&db_path, true);
        let result = create(
            &db_path,
            &actor(Role::Reception),
            NewReceptionVisit {
                patient_id: Some(patient_id),
                new_patient: None,
                allow_second_visit: false,
                doctor_id,
                notes: Some("Walk-in".into()),
                patient_relation: None,
                home_visit: false,
                home_visit_nurse_staff_id: None,
            },
        )
        .expect("reception visit");
        assert_eq!(result.visit.doctor_id, Some(doctor_id));
        assert_eq!(result.token.visit_id, result.visit.id);
        assert_eq!(result.token.token_label, "T-001");
        assert_eq!(
            visit_service::list(&db_path, None).expect("visits").len(),
            1
        );
        std::fs::remove_file(db_path).ok();
    }

    #[test]
    fn a_failed_token_issue_rolls_back_the_visit() {
        let db_path = test_db();
        db::run_migrations(&db_path).expect("migrations");
        open_shift(&db_path);
        let patient_id = patient(&db_path);
        let doctor_id = doctor(&db_path, false);
        let error = create(
            &db_path,
            &actor(Role::Reception),
            NewReceptionVisit {
                patient_id: Some(patient_id),
                new_patient: None,
                allow_second_visit: false,
                doctor_id,
                notes: None,
                patient_relation: None,
                home_visit: false,
                home_visit_nurse_staff_id: None,
            },
        )
        .expect_err("doctor is off duty");
        assert_eq!(error.code(), "DOCTOR_NOT_ON_DUTY");
        assert!(visit_service::list(&db_path, None)
            .expect("visits")
            .is_empty());
        std::fs::remove_file(db_path).ok();
    }

    fn visit_for(patient_id: Option<i64>, doctor_id: i64) -> NewReceptionVisit {
        NewReceptionVisit {
            patient_id,
            new_patient: None,
            allow_second_visit: false,
            doctor_id,
            notes: None,
            patient_relation: None,
            home_visit: false,
            home_visit_nurse_staff_id: None,
        }
    }

    #[test]
    fn a_second_visit_the_same_day_needs_confirmation() {
        let db_path = test_db();
        db::run_migrations(&db_path).expect("migrations");
        open_shift(&db_path);
        let patient_id = patient(&db_path);
        let doctor_id = doctor(&db_path, true);
        let desk = actor(Role::Reception);
        create(&db_path, &desk, visit_for(Some(patient_id), doctor_id)).expect("first");
        let error = create(&db_path, &desk, visit_for(Some(patient_id), doctor_id))
            .expect_err("already open");
        assert_eq!(error.code(), "VISIT_ALREADY_OPEN");
        assert!(error.to_string().contains("T-001 with Dr Ahmed"), "{error}");
        let mut again = visit_for(Some(patient_id), doctor_id);
        again.allow_second_visit = true;
        again.patient_relation = Some("Child".into());
        let second = create(&db_path, &desk, again.clone()).expect("confirmed");
        assert_eq!(second.patient_relation.as_deref(), Some("child"));
        let stored: Option<String> = db::open(&db_path)
            .expect("db")
            .query_row(
                "SELECT patient_relation FROM visits WHERE id = ?1",
                [second.visit.id],
                |row| row.get(0),
            )
            .expect("relation");
        assert_eq!(stored.as_deref(), Some("child"));
        again.patient_relation = Some("cousin".into());
        let error = create(&db_path, &desk, again).expect_err("unknown relation");
        assert_eq!(error.code(), "VALIDATION_ERROR");
        std::fs::remove_file(db_path).ok();
    }

    #[test]
    fn a_new_patient_and_their_visit_are_saved_together_or_not_at_all() {
        let db_path = test_db();
        db::run_migrations(&db_path).expect("migrations");
        open_shift(&db_path);
        let desk = actor(Role::Reception);
        // The HTTP door sends both spellings of every key.
        let new_patient = serde_json::json!({
            "name": "Bilal", "cnic": "35202-1234567-1", "cnicReason": null, "cnic_reason": null,
            "gender": "male", "ageYears": 40, "age_years": 40, "phone": "03001234567",
            "allowSharedPhone": false, "allow_shared_phone": false
        });
        let mut input = visit_for(None, doctor(&db_path, false));
        input.new_patient = Some(serde_json::from_value(new_patient).expect("patient"));
        create(&db_path, &desk, input.clone()).expect_err("doctor off duty");
        assert!(patient_service::list(&db_path).expect("list").is_empty());
        doctor_service::set_duty(
            &db_path,
            &crate::services::events::EventBus::new(),
            &actor(Role::Admin),
            input.doctor_id,
            true,
            None,
        )
        .expect("duty");
        let result = create(&db_path, &desk, input).expect("registered");
        assert_eq!(result.visit.patient_cnic.as_deref(), Some("35202-1234567-1"));
        std::fs::remove_file(db_path).ok();
    }

    #[test]
    fn a_doctor_with_a_fee_gets_a_doctor_fee_charge_booked_with_the_visit() {
        let db_path = test_db();
        db::run_migrations(&db_path).expect("migrations");
        open_shift(&db_path);
        let patient_id = patient(&db_path);
        let doctor_id = doctor_with_fee(&db_path, true, 500);
        let result = create(
            &db_path,
            &actor(Role::Reception),
            visit_for(Some(patient_id), doctor_id),
        )
        .expect("reception visit");
        let charges = charges_for(&db_path, result.visit.id);
        assert_eq!(charges, vec![("doctor_fee".to_string(), 500)]);
        std::fs::remove_file(db_path).ok();
    }

    #[test]
    fn a_doctor_with_no_fee_configured_gets_no_charge_and_no_crash() {
        let db_path = test_db();
        db::run_migrations(&db_path).expect("migrations");
        open_shift(&db_path);
        let patient_id = patient(&db_path);
        let doctor_id = doctor_with_fee(&db_path, true, 0);
        let result = create(
            &db_path,
            &actor(Role::Reception),
            visit_for(Some(patient_id), doctor_id),
        )
        .expect("reception visit");
        assert!(charges_for(&db_path, result.visit.id).is_empty());
        std::fs::remove_file(db_path).ok();
    }

    #[test]
    fn the_doctor_fee_shows_in_the_visit_total() {
        let db_path = test_db();
        db::run_migrations(&db_path).expect("migrations");
        open_shift(&db_path);
        let patient_id = patient(&db_path);
        let doctor_id = doctor_with_fee(&db_path, true, 500);
        let result = create(
            &db_path,
            &actor(Role::Reception),
            visit_for(Some(patient_id), doctor_id),
        )
        .expect("reception visit");
        let detail = visit_service::get(&db_path, result.visit.id).expect("visit detail");
        let total: i64 = detail.charges.iter().map(|c| c.amount_paise).sum();
        assert_eq!(total, 500);
        std::fs::remove_file(db_path).ok();
    }
}
