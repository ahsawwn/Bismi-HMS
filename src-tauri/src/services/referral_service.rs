//! External lab referrals (IDC): `lab_only` tests the lab orders itself, with a
//! charge per test for reception to collect, and a WhatsApp link that carries
//! the details to the external lab's representative. No WhatsApp API: the user
//! taps Send in WhatsApp, then the client reports it (`mark_referral_shared`).

use std::path::Path;

use rusqlite::{Connection, TransactionBehavior};

use crate::db::{
    self,
    repositories::{ipd_repo, patient_repo, print_request_repo, referral_repo, settings_repo, shift_repo},
};
use crate::errors::AppError;
use crate::models::lab::CreateLabOrder;
use crate::models::referral::{CreateReferral, ReferralPatient, ReferralResult, ReferralShare, WhatsappSettings};
use crate::models::user::{Role, SessionUser};
use crate::models::visit::CreateVisit;
use crate::services::events::EventBus;
use crate::services::{audit_service, lab_notifications, lab_service, patient_service, visit_service, walkin_lab_service};

pub mod message;

const HANDOFF_NOTE: &str = "Referral tests (IDC) — send to reception for invoice";

fn require_lab(actor: &SessionUser) -> Result<(), AppError> {
    if matches!(actor.role, Role::Admin | Role::Lab) {
        return Ok(());
    }
    Err(AppError::Domain { code: "FORBIDDEN", message: "Only the lab orders referral tests".into() })
}

/// Name, CNIC or phone search for the referral screen (lab and admin).
pub fn search_patients(db_path: &Path, actor: &SessionUser, query: &str) -> Result<Vec<ReferralPatient>, AppError> {
    require_lab(actor)?;
    if query.trim().chars().count() < 2 {
        return Ok(Vec::new());
    }
    let found = patient_service::search_in(&db::open(db_path)?, query, 20)?;
    Ok(found.into_iter().map(|p| ReferralPatient { id: p.id, name: p.name, cnic: p.cnic, phone: p.phone }).collect())
}

/// The visit the referral joins: the one named, the patient's open visit today,
/// or a new walk-in lab visit (no doctor, no token) handed to reception.
fn visit_for(conn: &Connection, actor: &SessionUser, input: &mut CreateReferral) -> Result<(i64, bool), AppError> {
    if let Some(visit_id) = input.visit_id {
        visit_service::assert_mutable_on(conn, visit_id)?;
        return Ok((visit_id, false));
    }
    let shift = shift_repo::any_open(conn)?.ok_or_else(|| AppError::Domain {
        code: "SHIFT_CLOSED",
        message: "Open a shift before ordering referral tests".into(),
    })?;
    let patient = match (input.patient_id, input.patient.take()) {
        (Some(id), _) => patient_repo::find_by_id(conn, id)?.ok_or_else(|| AppError::NotFound(format!("patient {id}")))?,
        (None, Some(new)) => patient_service::register_for_lab(conn, actor, new, input.existing_patient_id, input.allow_shared_phone)?,
        (None, None) => return Err(AppError::Validation("choose a patient or a visit from today's queue".into())),
    };
    if let Some(open) = patient_service::open_visit_on(conn, patient.id, &shift.business_date)? {
        return Ok((open.visit_id, false));
    }
    let visit = visit_service::create_in(
        conn,
        &CreateVisit { shift_id: shift.id, patient_id: patient.id, doctor_id: None, notes: Some(HANDOFF_NOTE.into()) },
    )?;
    ipd_repo::set_visit_type(conn, visit.id, walkin_lab_service::VISIT_TYPE)?;
    Ok((visit.id, true))
}

pub fn create(db_path: &Path, events: &EventBus, actor: &SessionUser, mut input: CreateReferral) -> Result<ReferralResult, AppError> {
    require_lab(actor)?;
    if input.test_ids.is_empty() {
        return Err(AppError::Validation("select at least one referral test".into()));
    }
    let mut conn = db::open(db_path)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let (visit_id, new_visit) = visit_for(&tx, actor, &mut input)?;
    for id in &input.test_ids {
        let test = crate::db::repositories::lab_repo::find_test(&tx, *id)?
            .ok_or_else(|| AppError::NotFound(format!("lab test {id}")))?;
        if test.visibility != lab_service::LAB_ONLY || !test.active {
            return Err(AppError::Domain {
                code: "NOT_A_REFERRAL_TEST",
                message: format!("{} is not an active referral test", test.name),
            });
        }
    }
    let order = lab_service::create_referral_order_in(
        &tx,
        CreateLabOrder { visit_id, test_ids: input.test_ids.clone(), profile_ids: Vec::new(), notes: input.notes.clone() },
    )?;
    referral_repo::mark_referral(&tx, order.id, input.sample_collected)?;
    if new_visit {
        print_request_repo::insert(&tx, visit_id, Some(order.id), "billing_handoff", &actor.username, "approved")?;
    }
    let data = referral_repo::share_data(&tx, order.id)?.ok_or_else(|| AppError::NotFound(format!("lab order {}", order.id)))?;
    audit_service::record_in(
        &tx,
        "referral.created",
        "lab_order",
        Some(&order.id.to_string()),
        &format!("Referred {} for {}", data.patient_name, data.tests.join(", ")),
        Some(&actor.username),
    )?;
    let share = message::share(&message::settings(&tx)?, message::text(&data));
    tx.commit()?;
    lab_notifications::order_created(db_path, events, &order, actor);
    let patient_id = order.patient_id.unwrap_or_default();
    Ok(ReferralResult { lab_order_id: order.id, visit_id, patient_id, patient_name: data.patient_name, test_names: data.tests, share })
}

/// The link for an existing referral order (lab and desk).
pub fn share_for(db_path: &Path, order_id: i64) -> Result<ReferralShare, AppError> {
    let conn = db::open(db_path)?;
    let data = referral_repo::share_data(&conn, order_id)?.ok_or_else(|| AppError::NotFound(format!("lab order {order_id}")))?;
    if !data.is_referral {
        return Err(AppError::Domain { code: "NOT_A_REFERRAL", message: "This lab order is not a referral".into() });
    }
    Ok(message::share(&message::settings(&conn)?, message::text(&data)))
}

/// Called after WhatsApp opened: stamps the order and audits `referral.shared`.
pub fn mark_shared(db_path: &Path, actor: &SessionUser, order_id: i64) -> Result<bool, AppError> {
    let conn = db::open(db_path)?;
    share_for(db_path, order_id)?;
    referral_repo::stamp_shared(&conn, order_id)?;
    audit_service::record_in(
        &conn,
        "referral.shared",
        "lab_order",
        Some(&order_id.to_string()),
        "Referral details opened in WhatsApp for the external lab",
        Some(&actor.username),
    )?;
    Ok(true)
}

pub fn whatsapp_settings(db_path: &Path) -> Result<WhatsappSettings, AppError> {
    message::settings(&db::open(db_path)?)
}

pub fn save_whatsapp_settings(db_path: &Path, input: WhatsappSettings, actor: &str) -> Result<WhatsappSettings, AppError> {
    let number = message::normalize_number(&input.idc_number);
    if !number.is_empty() && !(10..=15).contains(&number.len()) {
        return Err(AppError::Validation("IDC number must be 10-15 digits, e.g. 923001234567".into()));
    }
    let name = input.idc_name.trim();
    if name.chars().count() > 80 {
        return Err(AppError::Validation("IDC name must be at most 80 characters".into()));
    }
    let mut conn = db::open(db_path)?;
    let tx = conn.transaction()?;
    settings_repo::set(&tx, "whatsapp.enabled", if input.enabled { "true" } else { "false" })?;
    settings_repo::set(&tx, "whatsapp.idc_number", &number)?;
    settings_repo::set(&tx, "whatsapp.idc_name", if name.is_empty() { "IDC Representative" } else { name })?;
    audit_service::record_in(&tx, "settings.whatsapp", "settings", None, "Updated WhatsApp referral settings", Some(actor))?;
    let saved = message::settings(&tx)?;
    tx.commit()?;
    Ok(saved)
}

#[cfg(test)]
mod tests;
