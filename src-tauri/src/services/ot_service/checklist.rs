//! WHO surgical safety checklist: sign-in (before induction), time-out
//! (before incision), sign-out (before leaving the OT). Ticks save as they
//! change; completing a phase stamps who and when and locks it (also a DB
//! trigger). Phases complete in order. An emergency override completes a
//! phase without every tick; it needs a reason and is audited.

use std::path::Path;

use super::{clean, detail_in, domain, ensure_enabled, ensure_unsigned, ensure_write, find};
use crate::db::{
    self,
    repositories::{ot_checklist_repo as repo, ot_repo},
};
use crate::errors::AppError;
use crate::models::ot::{ChecklistPhaseInput, SurgeryDetail};
use crate::models::role::Capability;
use crate::models::user::SessionUser;
use crate::services::audit_service;

fn phase_label(phase: &str) -> &'static str {
    match phase {
        "signin" => "Sign-in",
        "timeout" => "Time-out",
        _ => "Sign-out",
    }
}

/// HTTP clients may send both spellings (`siteConfirmed` and `site_confirmed`).
fn normalise(items: std::collections::BTreeMap<String, bool>) -> std::collections::BTreeMap<String, bool> {
    items
        .into_iter()
        .map(|(key, value)| {
            let mut snake = String::with_capacity(key.len() + 4);
            for character in key.chars() {
                if character.is_ascii_uppercase() {
                    snake.push('_');
                    snake.push(character.to_ascii_lowercase());
                } else {
                    snake.push(character);
                }
            }
            (snake, value)
        })
        .collect()
}

pub fn update_checklist(
    db_path: &Path,
    actor: &SessionUser,
    surgery_id: i64,
    phase: &str,
    input: ChecklistPhaseInput,
) -> Result<SurgeryDetail, AppError> {
    let items = repo::items(phase).ok_or_else(|| AppError::Validation("Phase must be signin, timeout or signout".into()))?;
    let mut input = input;
    input.items = normalise(input.items);
    if let Some(unknown) = input.items.keys().find(|key| !items.contains(&key.as_str())) {
        return Err(AppError::Validation(format!("Unknown {phase} item: {unknown}")));
    }
    let override_reason = clean(input.override_reason.as_deref());
    if override_reason.as_deref().is_some_and(|reason| reason.chars().count() > 500) {
        return Err(AppError::Validation("Override reason may be up to 500 characters".into()));
    }
    if override_reason.is_some() && !actor.permissions.contains(&Capability::Consult) {
        return Err(domain("FORBIDDEN", "Only a doctor may override the safety checklist"));
    }
    let mut connection = db::open(db_path)?;
    let settings = ensure_enabled(&connection)?;
    let surgery = find(&connection, surgery_id)?;
    ensure_write(&connection, actor, &surgery)?;
    ensure_unsigned(&surgery)?;
    if matches!(surgery.status.as_str(), "cancelled" | "completed") {
        return Err(domain("CHECKLIST_CLOSED", format!("The surgery is {}; the checklist is closed", surgery.status)));
    }
    let (mut ticks, done) = repo::phase_state(&connection, surgery_id, phase)?;
    if done {
        return Err(domain("PHASE_COMPLETED", format!("{} was already completed and is locked", phase_label(phase))));
    }
    for (index, item) in items.iter().enumerate() {
        if let Some(value) = input.items.get(*item) {
            ticks[index] = *value;
        }
    }
    if input.complete {
        let (signin, timeout) = (surgery.signin_done, surgery.timeout_done);
        match phase {
            "timeout" if settings.safety_checklist_required && !signin => {
                return Err(domain("CHECKLIST_ORDER", "Complete the sign-in phase before the time-out"));
            }
            "signout" if surgery.status != "in_progress" => {
                return Err(domain("CHECKLIST_ORDER", "Sign-out is done at the end of the operation, after Start Surgery"));
            }
            "signout" if settings.safety_checklist_required && !timeout => {
                return Err(domain("CHECKLIST_ORDER", "Complete the time-out phase before the sign-out"));
            }
            "signin" | "timeout" if surgery.status == "in_progress" && settings.safety_checklist_required => {
                return Err(domain("CHECKLIST_ORDER", "This phase belongs before the operation started"));
            }
            _ => {}
        }
        let missing: Vec<String> = items
            .iter()
            .zip(&ticks)
            .filter(|(_, on)| !**on)
            .map(|(item, _)| item.replace('_', " "))
            .collect();
        if !missing.is_empty() && override_reason.is_none() {
            return Err(domain(
                "CHECKLIST_INCOMPLETE",
                format!("{} is not complete. Still to confirm: {}", phase_label(phase), missing.join(", ")),
            ));
        }
    }
    let transaction = connection.transaction()?;
    repo::set_ticks(&transaction, surgery_id, phase, &ticks)?;
    if let Some(notes) = clean(input.notes.as_deref()) {
        if notes.chars().count() > 2000 {
            return Err(AppError::Validation("Checklist notes may be up to 2000 characters".into()));
        }
        repo::set_notes(&transaction, surgery_id, &notes)?;
    }
    if input.complete {
        let reason = override_reason.as_deref().filter(|_| ticks.iter().any(|on| !on));
        if !repo::complete(&transaction, surgery_id, phase, actor.id, reason)? {
            return Err(domain("PHASE_COMPLETED", format!("{} was completed by someone else", phase_label(phase))));
        }
        let (event, summary) = match reason {
            Some(reason) => ("ot.checklist.override", format!("{} completed by EMERGENCY OVERRIDE for surgery {surgery_id}: {reason}", phase_label(phase))),
            None => ("ot.checklist.complete", format!("{} completed for surgery {surgery_id}", phase_label(phase))),
        };
        audit_service::record_in(&transaction, event, "surgery", Some(&surgery_id.to_string()), &summary, Some(&actor.username))?;
        if phase == "signin" {
            ot_repo::set_status(&transaction, surgery_id, &["scheduled", "postponed"], "pre_op", actor.id, None)?;
        }
    }
    transaction.commit()?;
    detail_in(&connection, actor, surgery_id, Vec::new())
}
