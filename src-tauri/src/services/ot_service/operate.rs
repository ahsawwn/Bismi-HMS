//! In theatre and after: start, operative notes, complete, sign/reopen,
//! post-op rounds and the signed consent scan.

use std::path::Path;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde_json::json;

use super::{clean, detail_in, dr, domain, ensure_enabled, ensure_read, ensure_unsigned, ensure_write, find, COMPLETED_KIND};
use crate::db::{
    self,
    repositories::{ot_extra_repo, ot_repo},
};
use crate::errors::AppError;
use crate::models::notification::NewNotification;
use crate::models::ot::{ConsentScan, OperativeNotesInput, PostOpRoundInput, Surgery, SurgeryDetail};
use crate::models::user::{Role, SessionUser};
use crate::services::events::EventBus;
use crate::services::notification_worker::enqueue_and_broadcast;
use crate::services::audit_service;

const STARTABLE: [&str; 3] = ["scheduled", "pre_op", "postponed"];
const WOUND: [&str; 4] = ["clean", "oozing", "infected", "dehisced"];
const MAX_SCAN_BYTES: usize = 4 * 1024 * 1024;

pub fn start_surgery(db_path: &Path, actor: &SessionUser, surgery_id: i64) -> Result<SurgeryDetail, AppError> {
    let mut connection = db::open(db_path)?;
    let settings = ensure_enabled(&connection)?;
    let surgery = find(&connection, surgery_id)?;
    ensure_write(&connection, actor, &surgery)?;
    ensure_unsigned(&surgery)?;
    if !STARTABLE.contains(&surgery.status.as_str()) {
        return Err(domain("SURGERY_NOT_STARTABLE", format!("A surgery that is {} cannot be started", surgery.status.replace('_', "-"))));
    }
    if settings.safety_checklist_required {
        let missing: Vec<&str> = [(surgery.signin_done, "sign-in"), (surgery.timeout_done, "time-out")]
            .into_iter()
            .filter(|(done, _)| !done)
            .map(|(_, phase)| phase)
            .collect();
        if !missing.is_empty() {
            return Err(domain(
                "CHECKLIST_INCOMPLETE",
                format!("Complete the safety checklist {} phase before starting the surgery", missing.join(" and ")),
            ));
        }
    }
    let transaction = connection.transaction()?;
    if !ot_repo::set_status(&transaction, surgery_id, &STARTABLE, "in_progress", actor.id, None)? {
        return Err(domain("SURGERY_CHANGED", "The surgery was changed by someone else; reload and try again"));
    }
    audit_service::record_in(&transaction, "ot.surgery.start", "surgery", Some(&surgery_id.to_string()),
        &format!("Surgery {surgery_id} ({}) started", surgery.procedure_name), Some(&actor.username))?;
    transaction.commit()?;
    detail_in(&connection, actor, surgery_id, Vec::new())
}

fn validate_notes(notes: &mut OperativeNotesInput) -> Result<(), AppError> {
    for value in [
        &mut notes.intra_op_findings, &mut notes.procedure_performed, &mut notes.complications, &mut notes.post_op_plan,
        &mut notes.post_op_diet, &mut notes.post_op_mobility, &mut notes.post_op_drains, &mut notes.post_op_follow_up,
    ] {
        if value.as_deref().is_some_and(|text| text.chars().count() > 4000) {
            return Err(AppError::Validation("Each note may be up to 4000 characters".into()));
        }
        *value = clean(value.as_deref());
    }
    if notes.estimated_blood_loss_ml.is_some_and(|ml| !(0..=20_000).contains(&ml)) {
        return Err(AppError::Validation("Blood loss must be 0-20000 ml".into()));
    }
    Ok(())
}

fn notes_open(surgery: &Surgery) -> Result<(), AppError> {
    ensure_unsigned(surgery)?;
    if !matches!(surgery.status.as_str(), "in_progress" | "completed") {
        return Err(domain("SURGERY_NOT_STARTED", "Operative notes are written once the surgery has started"));
    }
    Ok(())
}

/// Saves intra-op and post-op notes without changing the status (unsigned only).
pub fn save_operative_notes(db_path: &Path, actor: &SessionUser, surgery_id: i64, mut notes: OperativeNotesInput) -> Result<SurgeryDetail, AppError> {
    validate_notes(&mut notes)?;
    let mut connection = db::open(db_path)?;
    let surgery = find(&connection, surgery_id)?;
    ensure_write(&connection, actor, &surgery)?;
    notes_open(&surgery)?;
    let transaction = connection.transaction()?;
    ot_repo::save_notes(&transaction, surgery_id, &notes)?;
    audit_service::record_in(&transaction, "ot.surgery.notes", "surgery", Some(&surgery_id.to_string()),
        &format!("Operative notes saved for surgery {surgery_id}"), Some(&actor.username))?;
    transaction.commit()?;
    detail_in(&connection, actor, surgery_id, Vec::new())
}

pub fn complete_surgery(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    surgery_id: i64,
    mut notes: OperativeNotesInput,
) -> Result<SurgeryDetail, AppError> {
    validate_notes(&mut notes)?;
    if notes.procedure_performed.is_none() {
        return Err(AppError::Validation("Describe the procedure performed before completing".into()));
    }
    let mut connection = db::open(db_path)?;
    ensure_enabled(&connection)?;
    let surgery = find(&connection, surgery_id)?;
    ensure_write(&connection, actor, &surgery)?;
    ensure_unsigned(&surgery)?;
    if surgery.status != "in_progress" {
        return Err(domain("SURGERY_NOT_STARTED", "Only a surgery in progress can be completed"));
    }
    // Sign-out is never optional, whatever the checklist setting says.
    if !surgery.signout_done {
        return Err(domain("CHECKLIST_INCOMPLETE", "Complete the safety checklist sign-out phase before completing the surgery"));
    }
    let transaction = connection.transaction()?;
    ot_repo::save_notes(&transaction, surgery_id, &notes)?;
    if !ot_repo::set_status(&transaction, surgery_id, &["in_progress"], "completed", actor.id, None)? {
        return Err(domain("SURGERY_CHANGED", "The surgery was changed by someone else; reload and try again"));
    }
    audit_service::record_in(&transaction, "ot.surgery.complete", "surgery", Some(&surgery_id.to_string()),
        &format!("Surgery {surgery_id} ({}) completed", surgery.procedure_name), Some(&actor.username))?;
    transaction.commit()?;
    if let Err(error) = notify_completed(db_path, events, actor, &surgery) {
        eprintln!("surgery completion notification failed: {error}");
    }
    detail_in(&connection, actor, surgery_id, Vec::new())
}

/// Ward nurses (and the OT nurses) hear that post-op rounds are due.
fn notify_completed(db_path: &Path, events: &EventBus, actor: &SessionUser, surgery: &Surgery) -> Result<(), AppError> {
    let connection = db::open(db_path)?;
    let ward = surgery.admission_id.map(|id| ot_extra_repo::admission_ward(&connection, id)).transpose()?.flatten();
    let staff: Vec<i64> = [surgery.scrub_nurse_id, surgery.circulating_nurse_id].into_iter().flatten().collect();
    for user_id in ot_extra_repo::nurse_recipients(&connection, ward, &staff)? {
        if user_id == actor.id {
            continue;
        }
        enqueue_and_broadcast(
            db_path,
            events,
            NewNotification {
                user_id,
                sender_user_id: Some(actor.id),
                kind: COMPLETED_KIND.into(),
                title: format!("Surgery completed — {}", surgery.patient_name),
                body: format!("Surgery for {} completed — post-op rounds due ({})", surgery.patient_name, surgery.procedure_name),
                payload: json!({
                    "surgeryId": surgery.id,
                    "admissionId": surgery.admission_id,
                    "visitId": surgery.visit_id,
                    "visit_id": surgery.visit_id,
                }),
                scheduled_for: None,
            },
        )?;
    }
    Ok(())
}

/// Attestation: only the primary surgeon signs, and only a completed record.
pub fn sign_surgery(db_path: &Path, actor: &SessionUser, surgery_id: i64) -> Result<SurgeryDetail, AppError> {
    let mut connection = db::open(db_path)?;
    let surgery = find(&connection, surgery_id)?;
    if actor.role != Role::Doctor || actor.doctor_id != Some(surgery.primary_surgeon_id) {
        return Err(domain("NOT_SURGEON", format!("Only the operating surgeon ({}) can sign this record", dr(&surgery.primary_surgeon_name))));
    }
    ensure_unsigned(&surgery)?;
    if surgery.status != "completed" {
        return Err(domain("SURGERY_NOT_COMPLETED", "Complete the surgery before signing the operative notes"));
    }
    let transaction = connection.transaction()?;
    if !ot_repo::sign(&transaction, surgery_id, actor.id)? {
        return Err(domain("SURGERY_CHANGED", "The surgery was changed by someone else; reload and try again"));
    }
    audit_service::record_in(&transaction, "ot.surgery.sign", "surgery", Some(&surgery_id.to_string()),
        &format!("Operative notes for surgery {surgery_id} signed and locked"), Some(&actor.username))?;
    transaction.commit()?;
    detail_in(&connection, actor, surgery_id, Vec::new())
}

/// Unlocks a signed record for correction; it must be signed again. Audited.
pub fn reopen_surgery(db_path: &Path, actor: &SessionUser, surgery_id: i64, reason: &str) -> Result<SurgeryDetail, AppError> {
    let reason = reason.trim();
    if reason.is_empty() || reason.chars().count() > 500 {
        return Err(AppError::Validation("A reason (up to 500 characters) is required".into()));
    }
    let mut connection = db::open(db_path)?;
    let surgery = find(&connection, surgery_id)?;
    let surgeon = actor.role == Role::Doctor && actor.doctor_id == Some(surgery.primary_surgeon_id);
    if !surgeon && actor.role != Role::Admin {
        return Err(domain("FORBIDDEN", "Only the operating surgeon or an admin can reopen a signed record"));
    }
    let transaction = connection.transaction()?;
    if !ot_repo::unsign(&transaction, surgery_id)? {
        return Err(domain("SURGERY_NOT_SIGNED", "This record is not signed"));
    }
    audit_service::record_in(&transaction, "ot.surgery.reopen", "surgery", Some(&surgery_id.to_string()),
        &format!("Signed operative notes for surgery {surgery_id} reopened for correction: {reason}"), Some(&actor.username))?;
    transaction.commit()?;
    detail_in(&connection, actor, surgery_id, Vec::new())
}

fn validate_round(input: &mut PostOpRoundInput) -> Result<(), AppError> {
    if let Some(wound) = input.wound_status.as_deref() {
        if !WOUND.contains(&wound) {
            return Err(AppError::Validation("Wound status must be clean, oozing, infected or dehisced".into()));
        }
    }
    if let Some(vitals) = input.vitals.as_mut() {
        vitals.bp = clean(vitals.bp.as_deref());
        let bp_ok = vitals.bp.as_deref().is_none_or(|bp| {
            bp.split_once('/').is_some_and(|(s, d)| {
                matches!((s.trim().parse::<i64>(), d.trim().parse::<i64>()), (Ok(s), Ok(d)) if (50..=260).contains(&s) && (20..=180).contains(&d) && d < s)
            })
        });
        let ok = bp_ok
            && vitals.temp.is_none_or(|t| (30.0..=45.0).contains(&t))
            && vitals.pulse.is_none_or(|p| (20..=250).contains(&p))
            && vitals.spo2.is_none_or(|s| (50..=100).contains(&s))
            && vitals.pain_score.is_none_or(|p| (0..=10).contains(&p));
        if !ok {
            return Err(AppError::Validation(
                "Check the vitals: temp 30-45 °C, BP like 120/80, pulse 20-250, SpO2 50-100, pain 0-10".into(),
            ));
        }
    }
    for value in [input.drain_output_ml, input.urine_output_ml].into_iter().flatten() {
        if !(0..=20_000).contains(&value) {
            return Err(AppError::Validation("Outputs must be 0-20000 ml".into()));
        }
    }
    input.pain_management = clean(input.pain_management.as_deref());
    input.notes = clean(input.notes.as_deref());
    if input.notes.as_deref().is_some_and(|n| n.chars().count() > 2000) || input.pain_management.as_deref().is_some_and(|n| n.chars().count() > 500) {
        return Err(AppError::Validation("Notes are too long".into()));
    }
    let vitals_given = input.vitals.as_ref().is_some_and(|v| {
        v.temp.is_some() || v.bp.is_some() || v.pulse.is_some() || v.spo2.is_some() || v.pain_score.is_some()
    });
    if !vitals_given && input.wound_status.is_none() && input.drain_output_ml.is_none() && input.urine_output_ml.is_none()
        && input.pain_management.is_none() && input.notes.is_none()
    {
        return Err(AppError::Validation("Record at least one observation".into()));
    }
    Ok(())
}

/// Ward nurse: append-only post-op round. Allowed after signing too.
pub fn add_post_op_round(db_path: &Path, actor: &SessionUser, surgery_id: i64, mut input: PostOpRoundInput) -> Result<SurgeryDetail, AppError> {
    validate_round(&mut input)?;
    let mut connection = db::open(db_path)?;
    let surgery = find(&connection, surgery_id)?;
    ensure_read(&connection, actor, &surgery)?;
    if surgery.status != "completed" {
        return Err(domain("SURGERY_NOT_COMPLETED", "Post-op rounds start once the surgery is completed"));
    }
    let transaction = connection.transaction()?;
    let id = ot_extra_repo::insert_round(&transaction, surgery_id, &input, actor.id)?;
    audit_service::record_in(&transaction, "ot.post_op_round", "surgery", Some(&surgery_id.to_string()),
        &format!("Post-op round {id} recorded for surgery {surgery_id}"), Some(&actor.username))?;
    transaction.commit()?;
    detail_in(&connection, actor, surgery_id, Vec::new())
}

pub fn upload_consent_scan(db_path: &Path, actor: &SessionUser, surgery_id: i64, mime: &str, data: &str) -> Result<SurgeryDetail, AppError> {
    if !["image/jpeg", "image/png", "image/webp"].contains(&mime) {
        return Err(AppError::Validation("The consent scan must be a JPEG, PNG or WebP image".into()));
    }
    let payload = data.split_once("base64,").map_or(data, |(_, rest)| rest);
    let bytes = STANDARD.decode(payload.trim()).map_err(|_| AppError::Validation("The image could not be read".into()))?;
    if bytes.is_empty() || bytes.len() > MAX_SCAN_BYTES {
        return Err(AppError::Validation("The image must be under 4 MB".into()));
    }
    let mut connection = db::open(db_path)?;
    let surgery = find(&connection, surgery_id)?;
    ensure_write(&connection, actor, &surgery)?;
    ensure_unsigned(&surgery)?;
    if surgery.status == "cancelled" {
        return Err(domain("SURGERY_CANCELLED", "This surgery was cancelled"));
    }
    let transaction = connection.transaction()?;
    ot_extra_repo::insert_consent(&transaction, surgery_id, mime, &bytes, actor.id)?;
    audit_service::record_in(&transaction, "ot.consent.upload", "surgery", Some(&surgery_id.to_string()),
        &format!("Signed consent scan uploaded for surgery {surgery_id} ({} KB)", bytes.len() / 1024), Some(&actor.username))?;
    transaction.commit()?;
    detail_in(&connection, actor, surgery_id, Vec::new())
}

pub fn consent_scan(db_path: &Path, actor: &SessionUser, surgery_id: i64) -> Result<Option<ConsentScan>, AppError> {
    let connection = db::open(db_path)?;
    ensure_read(&connection, actor, &find(&connection, surgery_id)?)?;
    Ok(ot_extra_repo::latest_consent(&connection, surgery_id)?.map(|(mime, bytes, uploaded_at, name)| ConsentScan {
        mime,
        data: STANDARD.encode(bytes),
        uploaded_at,
        uploaded_by_name: name,
    }))
}
