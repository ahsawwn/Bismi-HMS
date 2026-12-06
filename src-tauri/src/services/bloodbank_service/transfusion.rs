//! Transfusion at the bedside: start (unit must be issued, unexpired and still
//! compatible), end with post-vitals and any reaction. A reaction rings the
//! patient's doctor and, with review on, waits for an admin to review it.

use std::path::Path;

use serde_json::json;

use super::{clean, crossmatch, domain, ensure_enabled, load_settings, requests, scope};
use crate::db::{
    self,
    repositories::{blood_unit_repo, cross_match_repo, user_repo},
};
use crate::errors::AppError;
use crate::models::bloodbank::{EndTransfusionInput, Transfusion, TransfusionFilter, TransfusionVitals};
use crate::models::notification::NewNotification;
use crate::models::user::{Role, SessionUser};
use crate::services::audit_service;
use crate::services::events::EventBus;
use crate::services::notification_center_service::STAFF_CALL_URGENT_KIND;
use crate::services::notification_worker::enqueue_and_broadcast;

pub const REACTION_KIND: &str = "transfusion_reaction";
const REACTIONS: [&str; 5] = ["mild_febrile", "allergic", "hemolytic", "trali", "other"];

fn reaction_label(reaction: &str) -> &'static str {
    match reaction {
        "mild_febrile" => "mild febrile",
        "allergic" => "allergic",
        "hemolytic" => "HEMOLYTIC",
        "trali" => "TRALI",
        _ => "other",
    }
}

fn checked_vitals(vitals: &TransfusionVitals) -> Result<String, AppError> {
    let mut vitals = vitals.clone();
    vitals.bp = clean(vitals.bp.as_deref());
    if vitals.temp.is_none() && vitals.bp.is_none() && vitals.pulse.is_none() && vitals.spo2.is_none() {
        return Err(AppError::Validation("Record at least one vital sign".into()));
    }
    if vitals.temp.is_some_and(|temp| !(30.0..=45.0).contains(&temp)) {
        return Err(AppError::Validation("Temperature must be 30-45 °C".into()));
    }
    if vitals.pulse.is_some_and(|pulse| !(20..=250).contains(&pulse)) {
        return Err(AppError::Validation("Pulse must be 20-250 /min".into()));
    }
    if vitals.spo2.is_some_and(|spo2| !(50..=100).contains(&spo2)) {
        return Err(AppError::Validation("SpO2 must be 50-100 %".into()));
    }
    if let Some(bp) = vitals.bp.as_deref() {
        let parts: Vec<Option<i64>> = bp.split('/').map(|part| part.trim().parse().ok()).collect();
        let valid = matches!(parts.as_slice(), [Some(sys), Some(dia)]
            if (40..=300).contains(sys) && (20..=200).contains(dia) && dia < sys);
        if !valid {
            return Err(AppError::Validation("Blood pressure must look like 120/80".into()));
        }
    }
    Ok(serde_json::to_string(&vitals).unwrap_or_default())
}

fn find(connection: &rusqlite::Connection, id: i64) -> Result<Transfusion, AppError> {
    cross_match_repo::find_transfusion(connection, id)?.ok_or_else(|| AppError::NotFound(format!("transfusion {id}")))
}

pub fn start_transfusion(
    db_path: &Path,
    actor: &SessionUser,
    cross_match_id: i64,
    pre_vitals: TransfusionVitals,
) -> Result<Transfusion, AppError> {
    let pre_vitals = checked_vitals(&pre_vitals)?;
    let mut connection = db::open(db_path)?;
    let settings = ensure_enabled(&connection)?;
    let cross_match = cross_match_repo::find(&connection, cross_match_id)?
        .ok_or_else(|| AppError::NotFound(format!("cross-match {cross_match_id}")))?;
    let request = requests::find(&connection, cross_match.blood_request_id)?;
    scope::ensure_visit_write(&connection, actor, request.visit_id)?;
    if cross_match.transfusion_id.is_some() {
        return Err(domain("ALREADY_STARTED", format!("Bag {} is already being transfused", cross_match.bag_number)));
    }
    // Expiry, the matrix and the patient's group are checked again at the bedside.
    if let Some(problem) = crossmatch::usable(&connection, &cross_match)? {
        let code = if problem.contains("EXPIRED") { "UNIT_EXPIRED" } else { "CROSSMATCH_NOT_USABLE" };
        return Err(domain(code, problem));
    }
    if cross_match.unit_status != "issued" || cross_match.released_at.is_some() {
        return Err(domain("UNIT_NOT_ISSUED", format!("Bag {} has not been issued (it is {})", cross_match.bag_number, cross_match.unit_status)));
    }
    if settings.require_second_verification && cross_match.verified_at.is_none() {
        return Err(domain("CROSSMATCH_NOT_VERIFIED", "This cross-match was never verified"));
    }
    let transaction = connection.transaction()?;
    if !blood_unit_repo::set_status(&transaction, cross_match.blood_unit_id, "issued", "transfused", Some(actor.id), None)? {
        return Err(domain("UNIT_CHANGED", "This unit changed meanwhile; reload and try again"));
    }
    let id = cross_match_repo::insert_transfusion(&transaction, cross_match_id, request.visit_id, actor.id, &pre_vitals)?;
    requests::refresh_status(&transaction, request.id)?;
    audit_service::record_in(&transaction, "bloodbank.transfusion.start", "transfusion", Some(&id.to_string()),
        &format!("Transfusion of bag {} started for visit {}", cross_match.bag_number, request.visit_id), Some(&actor.username))?;
    transaction.commit()?;
    find(&connection, id)
}

pub fn end_transfusion(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    transfusion_id: i64,
    input: EndTransfusionInput,
) -> Result<Transfusion, AppError> {
    let post_vitals = checked_vitals(&input.post_vitals)?;
    let reaction = clean(input.reaction.as_deref());
    let details = clean(input.reaction_details.as_deref());
    if let Some(reaction) = reaction.as_deref() {
        if !REACTIONS.contains(&reaction) {
            return Err(AppError::Validation("Unknown reaction type".into()));
        }
        if details.is_none() {
            return Err(AppError::Validation("Describe the reaction".into()));
        }
    }
    let connection = db::open(db_path)?;
    let transfusion = find(&connection, transfusion_id)?;
    scope::ensure_visit_write(&connection, actor, transfusion.visit_id)?;
    if transfusion.ended_at.is_some() {
        return Err(domain("ALREADY_ENDED", "This transfusion has already ended"));
    }
    let ended = cross_match_repo::end_transfusion(&connection, transfusion_id, &cross_match_repo::EndRow {
        by: actor.id,
        post_vitals: &post_vitals,
        reaction: reaction.as_deref(),
        reaction_details: details.as_deref(),
        notes: clean(input.notes.as_deref()).as_deref(),
    })?;
    if !ended {
        return Err(domain("ALREADY_ENDED", "This transfusion has already ended"));
    }
    audit_service::record_in(&connection, "bloodbank.transfusion.end", "transfusion", Some(&transfusion_id.to_string()),
        &match reaction.as_deref() {
            Some(reaction) => format!("Transfusion of bag {} ended with a {} reaction", transfusion.bag_number, reaction_label(reaction)),
            None => format!("Transfusion of bag {} ended, no reaction", transfusion.bag_number),
        },
        Some(&actor.username))?;
    let saved = find(&connection, transfusion_id)?;
    if saved.reaction.is_some() {
        if let Err(error) = notify_reaction(db_path, events, actor, &saved) {
            eprintln!("transfusion reaction notification failed: {error}");
        }
    }
    Ok(saved)
}

/// The visit's doctor gets an urgent (ringing) call; admins a review item.
fn notify_reaction(db_path: &Path, events: &EventBus, actor: &SessionUser, transfusion: &Transfusion) -> Result<(), AppError> {
    let connection = db::open(db_path)?;
    let review = load_settings(&connection)?.require_reaction_review;
    let doctor_id = cross_match_repo::visit_doctor(&connection, transfusion.visit_id)?;
    let reaction = reaction_label(transfusion.reaction.as_deref().unwrap_or("other"));
    let body = format!("Bag {} ({} {}): {}", transfusion.bag_number, transfusion.blood_group, transfusion.component,
        transfusion.reaction_details.as_deref().unwrap_or(""));
    let payload = json!({
        "urgent": true, "callId": format!("tx-{}", transfusion.id), "visitId": transfusion.visit_id,
        "transfusionId": transfusion.id, "reaction": transfusion.reaction,
    });
    for user in user_repo::list(&connection)?.into_iter().filter(|user| user.active && user.id != actor.id) {
        let (kind, title) = if doctor_id.is_some() && user.doctor_id == doctor_id {
            (STAFF_CALL_URGENT_KIND, format!("URGENT: Transfusion reaction ({reaction}) — {}", transfusion.patient_name))
        } else if review && user.role == Role::Admin {
            (REACTION_KIND, format!("Transfusion reaction to review — {}", transfusion.patient_name))
        } else {
            continue;
        };
        enqueue_and_broadcast(db_path, events, NewNotification {
            user_id: user.id, sender_user_id: Some(actor.id), kind: kind.into(), title, body: body.clone(),
            payload: payload.clone(), scheduled_for: None,
        })?;
    }
    Ok(())
}

pub fn list_transfusions(db_path: &Path, filter: TransfusionFilter) -> Result<Vec<Transfusion>, AppError> {
    cross_match_repo::list_transfusions(&db::open(db_path)?, &filter)
}

pub fn review_reaction(db_path: &Path, actor: &SessionUser, transfusion_id: i64, notes: Option<&str>) -> Result<Transfusion, AppError> {
    let connection = db::open(db_path)?;
    let transfusion = find(&connection, transfusion_id)?;
    if transfusion.reaction.is_none() {
        return Err(domain("NO_REACTION", "This transfusion has no reaction to review"));
    }
    if !cross_match_repo::review(&connection, transfusion_id, actor.id, clean(notes).as_deref())? {
        return Err(domain("ALREADY_REVIEWED", "This reaction was already reviewed"));
    }
    audit_service::record_in(&connection, "bloodbank.reaction.review", "transfusion", Some(&transfusion_id.to_string()),
        &format!("Transfusion reaction on bag {} reviewed", transfusion.bag_number), Some(&actor.username))?;
    find(&connection, transfusion_id)
}
