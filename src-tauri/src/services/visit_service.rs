use std::path::Path;

use chrono::Local;
use rusqlite::{params, Connection, OptionalExtension};

use crate::db::{
    self,
    repositories::{
        daily_record_repo, invoice_sequence_repo, patient_repo, payment_repo, visit_repo,
    },
};
use crate::errors::AppError;
use crate::models::payment::RecordPayment;
use crate::models::user::{Role, SessionUser};
use crate::models::visit::{
    ClinicalVisit, ClinicalVisitDetail, CreateVisit, CreateVisitCharge, SetVisitStatus, Visit,
    VisitCharge, VisitDetail, VisitDetailResponse, VisitListResponse,
};
use crate::services::{audit_service, doctor_scope, payment_service, settings_service, shift_service};

#[cfg(test)]
mod admin_delete_tests;

pub fn list(db_path: &Path, shift_id: Option<i64>) -> Result<Vec<Visit>, AppError> {
    let connection = db::open(db_path)?;
    match shift_id {
        Some(id) => visit_repo::list_for_shift(&connection, id),
        None => visit_repo::list(&connection),
    }
}

/// Clinical roles receive a DTO with no invoice numbers, totals, or charges;
/// redaction happens here, not in the UI or the transport adapters.
pub fn list_for(
    db_path: &Path,
    shift_id: Option<i64>,
    actor: &SessionUser,
) -> Result<VisitListResponse, AppError> {
    let mut visits = list(db_path, shift_id)?;
    if let Some(doctor_id) = doctor_scope::scope(actor) {
        visits.retain(|visit| visit.doctor_id == Some(doctor_id));
    }
    if is_clinical(actor.role) {
        Ok(VisitListResponse::Clinical(
            visits.into_iter().map(ClinicalVisit::from).collect(),
        ))
    } else {
        Ok(VisitListResponse::Full(visits))
    }
}

pub fn get(db_path: &Path, id: i64) -> Result<VisitDetail, AppError> {
    require_id(id)?;
    visit_repo::find_detail(&db::open(db_path)?, id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {id}")))
}

pub fn get_for(
    db_path: &Path,
    id: i64,
    actor: &SessionUser,
) -> Result<VisitDetailResponse, AppError> {
    let detail = get(db_path, id)?;
    if let Some(doctor_id) = doctor_scope::scope(actor) {
        if detail.visit.doctor_id != Some(doctor_id) {
            return Err(AppError::Domain {
                code: "FORBIDDEN",
                message: "This visit belongs to another doctor".into(),
            });
        }
    }
    if is_clinical(actor.role) {
        Ok(VisitDetailResponse::Clinical(ClinicalVisitDetail {
            visit: ClinicalVisit::from(detail.visit),
        }))
    } else {
        Ok(VisitDetailResponse::Full(detail))
    }
}

fn is_clinical(role: Role) -> bool {
    matches!(role, Role::Doctor | Role::Lab | Role::Nurse | Role::Cleaner)
}

/// Test fixture: no shift gate. Commands use `create_as`.
#[cfg(test)]
pub fn create(db_path: &Path, input: CreateVisit) -> Result<Visit, AppError> {
    create_in(&db::open(db_path)?, &input)
}

/// Desk entry point: the visit always joins the actor's own running shift,
/// whatever shift id the client sent.
pub fn create_as(db_path: &Path, mut input: CreateVisit, actor: &str) -> Result<Visit, AppError> {
    let connection = db::open(db_path)?;
    input.shift_id = shift_service::require_active_session_named(&connection, actor)?.shift_id;
    create_in(&connection, &input)
}

/// Transaction-safe primitive shared with the combined reception flow.
pub fn create_in(connection: &Connection, input: &CreateVisit) -> Result<Visit, AppError> {
    require_id(input.shift_id)?;
    require_id(input.patient_id)?;
    validate_optional(&input.notes, 500, "notes")?;

    let patient = patient_repo::find_by_id(connection, input.patient_id)?.ok_or_else(|| {
        AppError::NotFound(format!("patient {} does not exist", input.patient_id))
    })?;
    if !visit_repo::shift_is_open(connection, input.shift_id)? {
        return Err(AppError::Domain {
            code: "SHIFT_CLOSED",
            message: "Visits can only be added to an open shift".into(),
        });
    }
    if let Some(doctor_id) = input.doctor_id {
        require_id(doctor_id)?;
        if !visit_repo::doctor_active(connection, doctor_id)? {
            return Err(AppError::Validation("doctor is not active".into()));
        }
    }
    visit_repo::create(connection, input, &patient)
}

pub fn set_status(
    db_path: &Path,
    id: i64,
    input: SetVisitStatus,
    actor: Option<&str>,
) -> Result<Visit, AppError> {
    require_id(id)?;
    if !matches!(input.status.as_str(), "open" | "completed" | "cancelled") {
        return Err(AppError::Validation("invalid visit status".into()));
    }
    let mut connection = db::open(db_path)?;
    assert_day_mutable(&connection, id)?;
    require_mutable(&connection, id)?;
    if input.status != "completed" {
        return visit_repo::set_status(&connection, id, &input.status);
    }

    let transaction = connection.transaction()?;
    require_out_of_queue(&transaction, id)?;
    let day = visit_repo::business_date(&transaction, id)?
        .ok_or_else(|| AppError::InvariantViolated("visit has no business date".into()))?;
    let prefix = settings_service::prefix_from(&transaction)?;
    let compact_day = day.replace('-', "");
    let sequence = invoice_sequence_repo::next_number(&transaction, &day)?;
    let invoice_number = format!("{prefix}-{compact_day}-{sequence:04}");
    let generated_at = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let visit =
        visit_repo::set_completed_with_invoice(&transaction, id, &invoice_number, &generated_at)?;
    audit_service::record_in(
        &transaction,
        audit_service::INVOICE_ISSUE,
        "visit",
        Some(&id.to_string()),
        &invoice_number,
        actor,
    )?;
    transaction.commit()?;
    Ok(visit)
}

pub fn add_charge(
    db_path: &Path,
    input: CreateVisitCharge,
    actor: &str,
) -> Result<VisitCharge, AppError> {
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    shift_service::require_active_session_named(&transaction, actor)?;
    let charge = add_charge_in(&transaction, input, actor)?;
    transaction.commit()?;
    Ok(charge)
}

/// Adds a charge inside the caller's transaction (the emergency trolley bills
/// a visit this way), with the same guards and audit as `add_charge`.
pub fn add_charge_in(
    connection: &Connection,
    input: CreateVisitCharge,
    actor: &str,
) -> Result<VisitCharge, AppError> {
    require_id(input.visit_id)?;
    if !matches!(
        input.category.as_str(),
        "doctor_fee" | "lab" | "pharmacy" | "other" | "surgery" | "ot_charges" | "anesthesia"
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
    assert_money_mutable_on(connection, input.visit_id)?;
    let charge = visit_repo::add_charge(connection, &input)?;
    audit_service::record_in(
        connection,
        "visit_charge.create",
        "visit_charge",
        Some(&charge.id.to_string()),
        &format!(
            "{} charge of {} paisa on visit {}: {}",
            input.category, input.amount_paise, input.visit_id, input.description
        ),
        Some(actor),
    )?;
    if let Some(method) = input.paid_method.filter(|method| method != "unpaid") {
        // A free charge owes nothing, so there is no payment to record.
        if charge.amount_paise > 0 {
            payment_service::record_in(
                connection,
                RecordPayment {
                    charge_id: charge.id,
                    amount_paise: charge.amount_paise,
                    method,
                    reference: input.paid_reference,
                    notes: None,
                },
                actor,
            )?;
        }
    }
    let charge = visit_repo::find_charge(connection, charge.id)?
        .ok_or_else(|| AppError::NotFound("created charge".into()))?;
    Ok(charge)
}

pub fn delete_charge(db_path: &Path, id: i64, actor: &str) -> Result<bool, AppError> {
    require_id(id)?;
    let mut connection = db::open(db_path)?;
    let charge = visit_repo::find_charge(&connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("charge {id}")))?;
    assert_money_mutable_on(&connection, charge.visit_id)?;
    // Even a fully reversed charge keeps its ledger rows, so it stays.
    if payment_repo::exists_for_charge(&connection, id)? {
        return Err(AppError::Domain {
            code: "CHARGE_ALREADY_PAID",
            message: "A charge with payments cannot be deleted; void it instead".into(),
        });
    }
    let transaction = connection.transaction()?;
    let deleted = visit_repo::delete_charge(&transaction, id)?;
    audit_service::record_in(
        &transaction,
        "visit_charge.delete",
        "visit_charge",
        Some(&id.to_string()),
        &format!(
            "Deleted {} charge of {} paisa from visit {}",
            charge.category, charge.amount_paise, charge.visit_id
        ),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(deleted)
}

#[cfg(test)]
pub fn delete_visit(db_path: &Path, id: i64, actor: &str) -> Result<bool, AppError> {
    require_id(id)?;
    let mut connection = db::open(db_path)?;
    assert_money_mutable_on(&connection, id)?;
    let transaction = connection.transaction()?;
    let deleted = visit_repo::delete_visit(&transaction, id)?;
    audit_service::record_in(
        &transaction,
        "visit.delete",
        "visit",
        Some(&id.to_string()),
        &format!("Deleted visit {id} and its charges"),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(deleted)
}

/// Admin-only hard delete. Bypasses the desk-side freeze so a bad visit can be
/// corrected, while preserving invoice sequence rows and non-visit history.
/// A visit that ever took money stays: the payments ledger is append-only.
pub fn delete_visit_as_admin(db_path: &Path, id: i64, actor: &str) -> Result<bool, AppError> {
    require_id(id)?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    if crate::db::repositories::ot_repo::exists_for_visit(&transaction, id)? {
        return Err(AppError::Domain {
            code: "VISIT_HAS_SURGERY",
            message: "A visit with a surgery cannot be deleted; cancel the surgery and the visit instead".into(),
        });
    }
    if payment_repo::exists_for_visit(&transaction, id)? {
        return Err(AppError::Domain {
            code: "VISIT_HAS_PAYMENTS",
            message: "A visit with payments is a financial record and cannot be deleted. \
                      Reverse its payments and cancel it instead"
                .into(),
        });
    }
    visit_repo::unlink_external_references(&transaction, id)?;
    let deleted = visit_repo::delete_visit(&transaction, id)?;
    if deleted {
        audit_service::record_in(
            &transaction,
            "visit.delete_admin",
            "visit",
            Some(&id.to_string()),
            &format!("Administrator deleted visit {id} and its linked records"),
            Some(actor),
        )?;
    }
    transaction.commit()?;
    Ok(deleted)
}

/// Invoiced visits and finalized days are frozen before any money row changes.
/// Callers that also create/delete charges use `assert_money_mutable_on`;
/// clinical callers that only void a linked unpaid charge use this narrower guard.
pub fn assert_day_mutable(connection: &Connection, visit_id: i64) -> Result<String, AppError> {
    require_id(visit_id)?;
    assert_invoice_free(connection, visit_id)?;
    let business_date = visit_repo::business_date(connection, visit_id)?
        .ok_or_else(|| AppError::InvariantViolated("visit has no business date".into()))?;
    daily_record_repo::assert_not_finalized(connection, &business_date)?;
    Ok(business_date)
}

/// Full desk-side guard: invoice marker, finalized day, then visit status/shift.
pub fn assert_money_mutable_on(connection: &Connection, visit_id: i64) -> Result<String, AppError> {
    let business_date = assert_day_mutable(connection, visit_id)?;
    require_mutable(connection, visit_id)?;
    Ok(business_date)
}

/// Shared guard for clinical records tied to a visit.
pub fn assert_mutable_on(connection: &rusqlite::Connection, visit_id: i64) -> Result<(), AppError> {
    require_id(visit_id)?;
    require_mutable(connection, visit_id)
}

/// Results and follow-up work can arrive after a shift closes, but never on a cancelled visit.
pub fn assert_not_cancelled_on(
    connection: &rusqlite::Connection,
    visit_id: i64,
) -> Result<(), AppError> {
    require_id(visit_id)?;
    if visit_repo::status(connection, visit_id)?.as_deref() == Some("cancelled") {
        return Err(AppError::Domain {
            code: "VISIT_CANCELLED",
            message: "Clinical work on a cancelled visit is not allowed".into(),
        });
    }
    Ok(())
}

/// An invoice marker wins over every other status. A visit tampered to
/// `cancelled` after issue must still reject charges, deletion and reissue.
pub(crate) fn assert_invoice_free(connection: &Connection, visit_id: i64) -> Result<(), AppError> {
    require_id(visit_id)?;
    let invoiced: bool = connection
        .query_row(
            "SELECT invoice_number IS NOT NULL FROM visits WHERE id = ?1",
            params![visit_id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
    if invoiced {
        Err(AppError::Domain {
            code: "INVOICE_ALREADY_ISSUED",
            message: "An invoiced visit is read-only; reopening is not supported".into(),
        })
    } else {
        Ok(())
    }
}

/// An invoiced visit can never be reopened, so it must not be invoiced while
/// its patient still waits for (or is with) the doctor: the doctor's lab and
/// IV orders would then be refused with no way back.
fn require_out_of_queue(connection: &rusqlite::Connection, visit_id: i64) -> Result<(), AppError> {
    use crate::db::repositories::token_repo;
    use crate::models::queue::TokenStatus;
    let Some(token) = token_repo::find_by_visit(connection, visit_id)? else {
        return Ok(());
    };
    if matches!(token.status, TokenStatus::Waiting | TokenStatus::InConsult) {
        return Err(AppError::Domain {
            code: "VISIT_IN_QUEUE",
            message: format!(
                "{} is still {} for {}. Let the doctor finish, or cancel the token, before completing the visit.",
                token.token_label,
                if token.status == TokenStatus::Waiting { "waiting" } else { "in consultation" },
                token.doctor_name
            ),
        });
    }
    Ok(())
}

fn require_mutable(connection: &rusqlite::Connection, visit_id: i64) -> Result<(), AppError> {
    if visit_repo::shift_closed(connection, visit_id)?.unwrap_or(false) {
        return Err(AppError::Domain {
            code: "SHIFT_CLOSED",
            message: "This visit belongs to a closed shift and is read-only".into(),
        });
    }
    match visit_repo::status(connection, visit_id)?.as_deref() {
        Some("cancelled") => {
            return Err(AppError::Domain {
                code: "VISIT_CANCELLED",
                message: "Charges on a cancelled visit cannot be changed".into(),
            });
        }
        Some("completed") => {
            return Err(AppError::Domain {
                code: "INVOICE_ALREADY_ISSUED",
                message: "An invoiced visit is read-only; reopening is not supported".into(),
            });
        }
        _ => {}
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
    use crate::db;
    use crate::db::repositories::doctor_repo;
    use crate::models::doctor::CreateDoctor;
    use crate::models::patient::CreatePatient;
    use crate::models::user::{Role, SessionUser};
    use crate::services::patient_service;

    fn test_db_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-visit-test-{nanos}.db"))
    }

    fn new_patient(path: &std::path::Path, name: &str) -> i64 {
        patient_service::create_or_find(
            path,
            CreatePatient {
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
                specialty_detail: None,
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
        let patient = patient_service::create_or_find(
            &path,
            CreatePatient {
                name: "Patient".into(),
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
        let visit = create(
            &path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: patient.id,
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
                paid_method: None,
                paid_reference: None,
            },
            "tester",
        )
        .expect("charge");
        assert!(delete_visit(&path, visit.id, "tester").expect("delete"));
        let remaining: i64 = connection
            .query_row("SELECT COUNT(*) FROM visit_charges", [], |row| row.get(0))
            .expect("count");
        assert_eq!(remaining, 0);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn a_visit_still_in_the_queue_cannot_be_invoiced() {
        use crate::db::repositories::token_repo;
        use crate::models::queue::{IssueToken, TokenStatus};
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let shift = crate::services::shift_service::open(
            &path,
            crate::models::shift::OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: None,
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
        let connection = db::open(&path).expect("open");
        let doctor = doctor_repo::create(
            &connection,
            &CreateDoctor { name: "Dr. Rao".into(), specialty: None, default_fee_paise: 0, specialty_detail: None },
        )
        .expect("doctor");
        let visit = create(
            &path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: new_patient(&path, "Queued patient"),
                doctor_id: Some(doctor.id),
                notes: None,
            },
        )
        .expect("visit");
        let token = token_repo::issue(
            &connection,
            &IssueToken { visit_id: visit.id, doctor_id: doctor.id, business_date: "2026-11-26".into() },
            1,
        )
        .expect("token");
        let complete = || {
            set_status(&path, visit.id, SetVisitStatus { status: "completed".into() }, Some("cashier"))
        };

        match complete().expect_err("waiting token") {
            AppError::Domain { code, .. } => assert_eq!(code, "VISIT_IN_QUEUE"),
            other => panic!("unexpected error: {other:?}"),
        }
        token_repo::set_status(&connection, token.id, TokenStatus::Waiting, TokenStatus::InConsult)
            .expect("call");
        assert!(complete().is_err(), "in consultation");
        token_repo::set_status(&connection, token.id, TokenStatus::InConsult, TokenStatus::Done)
            .expect("done");
        assert!(complete().expect("done token").invoice_number.is_some());
    }

    #[test]
    fn completing_visits_assigns_sequential_invoices_only_once() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let shift = crate::services::shift_service::open(
            &path,
            crate::models::shift::OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: None,
                opening_cash_paise: 0,
            },
        )
        .expect("shift");

        let mut visits = Vec::new();
        for name in ["First patient", "Second patient"] {
            visits.push(
                create(
                    &path,
                    CreateVisit {
                        shift_id: shift.id,
                        patient_id: new_patient(&path, name),
                        doctor_id: None,
                        notes: None,
                    },
                )
                .expect("visit"),
            );
        }

        let first = set_status(
            &path,
            visits[0].id,
            SetVisitStatus {
                status: "completed".into(),
            },
            Some("cashier"),
        )
        .expect("complete first");
        assert_eq!(first.invoice_number.as_deref(), Some("BCH-20261126-0001"));
        assert!(first.invoice_generated_at.is_some());

        let second = set_status(
            &path,
            visits[1].id,
            SetVisitStatus {
                status: "completed".into(),
            },
            Some("cashier"),
        )
        .expect("complete second");
        assert_eq!(second.invoice_number.as_deref(), Some("BCH-20261126-0002"));

        let error = set_status(
            &path,
            visits[0].id,
            SetVisitStatus {
                status: "completed".into(),
            },
            Some("cashier"),
        )
        .expect_err("invoice cannot be re-issued");
        match error {
            AppError::Domain { code, .. } => assert_eq!(code, "INVOICE_ALREADY_ISSUED"),
            other => panic!("unexpected error: {other:?}"),
        }

        let connection = db::open(&path).expect("open");
        let audit_count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM audit_log WHERE event_type = 'invoice.issue'",
                [],
                |row| row.get(0),
            )
            .expect("audit count");
        assert_eq!(audit_count, 2);
        let last_seq: i64 = connection
            .query_row(
                "SELECT last_seq FROM invoice_sequences WHERE business_date = '2026-11-26'",
                [],
                |row| row.get(0),
            )
            .expect("sequence");
        assert_eq!(last_seq, 2);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn invoice_marker_blocks_mutations_even_after_status_tampering() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let shift = crate::services::shift_service::open(
            &path,
            crate::models::shift::OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: None,
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
        let visit = create(
            &path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: new_patient(&path, "Invoiced patient"),
                doctor_id: None,
                notes: None,
            },
        )
        .expect("visit");
        let charge = add_charge(
            &path,
            CreateVisitCharge {
                visit_id: visit.id,
                category: "other".into(),
                description: "Consultation".into(),
                amount_paise: 10_000,
                paid_method: Some("unpaid".into()),
                paid_reference: None,
            },
            "tester",
        )
        .expect("charge");
        set_status(
            &path,
            visit.id,
            SetVisitStatus {
                status: "completed".into(),
            },
            Some("cashier"),
        )
        .expect("invoice");

        let connection = db::open(&path).expect("open");
        connection
            .execute(
                "UPDATE visits SET status = 'cancelled' WHERE id = ?1",
                [visit.id],
            )
            .expect("tamper status");
        drop(connection);

        assert_eq!(
            add_charge(
                &path,
                CreateVisitCharge {
                    visit_id: visit.id,
                    category: "other".into(),
                    description: "Late charge".into(),
                    amount_paise: 500,
                    paid_method: Some("unpaid".into()),
                    paid_reference: None,
                },
                "tester",
            )
            .err()
            .map(|error| error.code()),
            Some("INVOICE_ALREADY_ISSUED")
        );
        assert_eq!(
            delete_charge(&path, charge.id, "tester")
                .err()
                .map(|error| error.code()),
            Some("INVOICE_ALREADY_ISSUED")
        );
        assert_eq!(
            delete_visit(&path, visit.id, "tester")
                .err()
                .map(|error| error.code()),
            Some("INVOICE_ALREADY_ISSUED")
        );
        let detail = crate::db::repositories::visit_repo::find_summary(
            &db::open(&path).expect("open"),
            visit.id,
        )
        .expect("summary")
        .expect("visit still exists");
        assert!(detail.invoice_number.is_some());
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn invoice_numbers_are_not_reused_after_a_raw_visit_deletion() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let shift = crate::services::shift_service::open(
            &path,
            crate::models::shift::OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: None,
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
        let first = create(
            &path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: new_patient(&path, "Deleted patient"),
                doctor_id: None,
                notes: None,
            },
        )
        .expect("first visit");
        set_status(
            &path,
            first.id,
            SetVisitStatus {
                status: "completed".into(),
            },
            Some("cashier"),
        )
        .expect("first invoice");

        let connection = db::open(&path).expect("open");
        connection
            .execute("DELETE FROM visits WHERE id = ?1", [first.id])
            .expect("raw delete");
        drop(connection);

        let second = create(
            &path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: new_patient(&path, "Next patient"),
                doctor_id: None,
                notes: None,
            },
        )
        .expect("second visit");
        let invoiced = set_status(
            &path,
            second.id,
            SetVisitStatus {
                status: "completed".into(),
            },
            Some("cashier"),
        )
        .expect("second invoice");
        assert_eq!(
            invoiced.invoice_number.as_deref(),
            Some("BCH-20261126-0002")
        );
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn finalized_day_freezes_charges_invoices_and_visit_deletion() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let shift = crate::services::shift_service::open(
            &path,
            crate::models::shift::OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: Some("cashier".into()),
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
        let visit = create(
            &path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: new_patient(&path, "Finalized day patient"),
                doctor_id: None,
                notes: None,
            },
        )
        .expect("visit");
        let charge = add_charge(
            &path,
            CreateVisitCharge {
                visit_id: visit.id,
                category: "other".into(),
                description: "Late charge".into(),
                amount_paise: 5_000,
                paid_method: Some("unpaid".into()),
                paid_reference: None,
            },
            "reception",
        )
        .expect("charge");
        // Close at the repository level so the visit remains open for the guards.
        let connection = db::open(&path).expect("open");
        connection
            .execute(
                "UPDATE shifts SET closed_at = datetime('now') WHERE id = ?1",
                [shift.id],
            )
            .expect("close shift");
        drop(connection);
        crate::services::daily_record_service::finalize(
            &path,
            "2026-11-26",
            crate::models::daily_record::FinalizeDailyRecord {
                finalized_by: "manager".into(),
                notes: None,
            },
            "admin",
        )
        .expect("finalize day");

        assert_eq!(
            add_charge(
                &path,
                CreateVisitCharge {
                    visit_id: visit.id,
                    category: "other".into(),
                    description: "After finalize".into(),
                    amount_paise: 500,
                    paid_method: Some("unpaid".into()),
                    paid_reference: None,
                },
                "reception",
            )
            .err()
            .map(|error| error.code()),
            Some("DAY_FINALIZED")
        );
        assert_eq!(
            delete_charge(&path, charge.id, "reception")
                .err()
                .map(|error| error.code()),
            Some("DAY_FINALIZED")
        );
        assert_eq!(
            delete_visit(&path, visit.id, "reception")
                .err()
                .map(|error| error.code()),
            Some("DAY_FINALIZED")
        );
        assert_eq!(
            set_status(
                &path,
                visit.id,
                SetVisitStatus {
                    status: "completed".into(),
                },
                Some("cashier"),
            )
            .err()
            .map(|error| error.code()),
            Some("DAY_FINALIZED")
        );

        let connection = db::open(&path).expect("open");
        let charges: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM visit_charges WHERE id = ?1",
                [charge.id],
                |row| row.get(0),
            )
            .expect("charge still present");
        assert_eq!(charges, 1);
        let invoice: Option<String> = connection
            .query_row(
                "SELECT invoice_number FROM visits WHERE id = ?1",
                [visit.id],
                |row| row.get(0),
            )
            .expect("visit still open");
        assert_eq!(invoice, None);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn settled_charges_cannot_be_deleted_and_unpaid_deletes_are_audited() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let shift = crate::services::shift_service::open(
            &path,
            crate::models::shift::OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: None,
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
        let visit = create(
            &path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: new_patient(&path, "Charge patient"),
                doctor_id: None,
                notes: None,
            },
        )
        .expect("visit");
        let paid = add_charge(
            &path,
            CreateVisitCharge {
                visit_id: visit.id,
                category: "doctor_fee".into(),
                description: "Consultation".into(),
                amount_paise: 50_000,
                paid_method: Some("cash".into()),
                paid_reference: None,
            },
            "reception",
        )
        .expect("paid charge");
        let unpaid = add_charge(
            &path,
            CreateVisitCharge {
                visit_id: visit.id,
                category: "other".into(),
                description: "Saline".into(),
                amount_paise: 5_000,
                paid_method: Some("unpaid".into()),
                paid_reference: None,
            },
            "reception",
        )
        .expect("unpaid charge");

        assert_eq!(
            delete_charge(&path, paid.id, "reception")
                .err()
                .map(|error| error.code()),
            Some("CHARGE_ALREADY_PAID")
        );
        assert!(delete_charge(&path, unpaid.id, "reception").expect("delete unpaid"));
        let connection = db::open(&path).expect("open");
        let count = |event: &str| -> i64 {
            connection
                .query_row(
                    "SELECT COUNT(*) FROM audit_log WHERE event_type = ?1 AND actor = 'reception'",
                    [event],
                    |row| row.get(0),
                )
                .expect("audit count")
        };
        assert_eq!(count("visit_charge.create"), 2);
        assert_eq!(count("visit_charge.delete"), 1);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    fn actor(role: Role) -> SessionUser {
        SessionUser::test(role, None)
    }

    #[test]
    fn clinical_visit_payload_contains_no_billing_fields() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let shift = crate::services::shift_service::open(
            &path,
            crate::models::shift::OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: None,
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
        let visit = create(
            &path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: new_patient(&path, "Billing patient"),
                doctor_id: None,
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
                paid_reference: None,
            },
            "tester",
        )
        .expect("charge");
        set_status(
            &path,
            visit.id,
            SetVisitStatus {
                status: "completed".into(),
            },
            Some("cashier"),
        )
        .expect("completed");

        let doctor = doctor_scope::linked_doctor_for_visit(&path, visit.id);
        let list = serde_json::to_value(list_for(&path, None, &doctor).expect("clinical list"))
            .expect("list json");
        for field in ["invoiceNumber", "invoiceGeneratedAt", "totalPaise"] {
            assert!(list[0].get(field).is_none(), "doctor saw {field}");
        }
        let detail =
            serde_json::to_value(get_for(&path, visit.id, &doctor).expect("clinical detail"))
                .expect("detail json");
        for field in [
            "invoiceNumber",
            "invoiceGeneratedAt",
            "totalPaise",
            "charges",
        ] {
            assert!(detail.get(field).is_none(), "doctor saw {field}");
        }

        let reception = actor(Role::Reception);
        let full_list = serde_json::to_value(list_for(&path, None, &reception).expect("full list"))
            .expect("full list json");
        assert!(full_list[0]["totalPaise"].as_i64().unwrap_or(0) > 0);
        let full_detail =
            serde_json::to_value(get_for(&path, visit.id, &reception).expect("full detail"))
                .expect("full detail json");
        assert_eq!(full_detail["charges"].as_array().map(Vec::len), Some(1));
        std::fs::remove_file(path).ok();
    }
}
