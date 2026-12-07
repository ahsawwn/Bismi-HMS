//! Booking, editing, rescheduling, postponing and cancelling surgeries.
//! Every booking is checked against the room's other bookings (no overlap).

use std::path::Path;

use chrono::{Duration, NaiveDate};
use rusqlite::Connection;

use super::{billing, can_price, clean, detail_in, domain, ensure_enabled, ensure_unsigned, ensure_write, find, minutes_of};
use crate::db::{
    self,
    repositories::{ot_extra_repo, ot_repo},
};
use crate::errors::AppError;
use crate::models::bloodbank::CreateRequestInput;
use crate::models::ot::{ScheduleSurgeryInput, Surgery, SurgeryDetail, SurgeryPlan};
use crate::models::user::{Role, SessionUser};
use crate::services::events::EventBus;
use crate::services::{audit_service, bloodbank_service, doctor_scope};

pub const ANESTHESIA_TYPES: [&str; 7] = ["general", "spinal", "epidural", "local", "sedation", "regional", "combined"];
const FITNESS: [&str; 4] = ["pending", "fit", "fit_with_risk", "unfit"];
const EDITABLE: [&str; 3] = ["scheduled", "pre_op", "postponed"];
const MAX_TEXT: usize = 4000;
pub const MAX_CHARGE_PAISE: i64 = 10_000_000_000;

fn text_ok(label: &str, value: Option<&str>) -> Result<(), AppError> {
    if value.is_some_and(|value| value.chars().count() > MAX_TEXT) {
        return Err(AppError::Validation(format!("{label} may be up to {MAX_TEXT} characters")));
    }
    Ok(())
}

fn doctor(connection: &Connection, id: i64, role: &str) -> Result<(), AppError> {
    match ot_extra_repo::doctor_active(connection, id)? {
        Some(true) => Ok(()),
        Some(false) => Err(domain("DOCTOR_INACTIVE", format!("The {role} is not an active doctor"))),
        None => Err(domain("DOCTOR_NOT_FOUND", format!("The {role} does not exist"))),
    }
}

fn nurse(connection: &Connection, id: Option<i64>, role: &str) -> Result<(), AppError> {
    match id.map(|id| ot_extra_repo::staff_is_active_nurse(connection, id)).transpose()? {
        None | Some(Some(true)) => Ok(()),
        _ => Err(domain("NURSE_INVALID", format!("The {role} must be an active nurse on the staff list"))),
    }
}

/// Normalises the plan; returns its duration and any warnings.
fn validate_plan(connection: &Connection, plan: &mut SurgeryPlan) -> Result<(i64, Vec<String>), AppError> {
    let mut warnings = Vec::new();
    match ot_extra_repo::find_room(connection, plan.ot_room_id)? {
        Some(room) if room.active => {}
        Some(room) => return Err(domain("ROOM_INACTIVE", format!("{} is deactivated", room.name))),
        None => return Err(AppError::NotFound(format!("ot room {}", plan.ot_room_id))),
    }
    NaiveDate::parse_from_str(&plan.scheduled_date, "%Y-%m-%d")
        .map_err(|_| AppError::Validation("Scheduled date must be YYYY-MM-DD".into()))?;
    plan.scheduled_start = plan.scheduled_start.trim().to_owned();
    if minutes_of(&plan.scheduled_start).is_none() {
        return Err(AppError::Validation("Start time must be HH:MM (24-hour)".into()));
    }
    let duration = plan.scheduled_duration_minutes.unwrap_or(60);
    if !(5..=1440).contains(&duration) {
        return Err(AppError::Validation("Duration must be 5-1440 minutes".into()));
    }
    let procedure = plan.procedure_name.trim();
    if procedure.is_empty() || procedure.chars().count() > 200 {
        return Err(AppError::Validation("Procedure must be 1-200 characters".into()));
    }
    doctor(connection, plan.primary_surgeon_id, "surgeon")?;
    if let Some(id) = plan.assistant_surgeon_id {
        if id == plan.primary_surgeon_id {
            return Err(AppError::Validation("The assistant must be a different doctor from the surgeon".into()));
        }
        doctor(connection, id, "assistant surgeon")?;
    }
    if let Some(id) = plan.anesthetist_id {
        doctor(connection, id, "anesthetist")?;
    }
    nurse(connection, plan.scrub_nurse_id, "scrub nurse")?;
    nurse(connection, plan.circulating_nurse_id, "circulating nurse")?;
    plan.anesthesia_type = clean(plan.anesthesia_type.as_deref());
    if plan.anesthesia_type.is_none() {
        plan.anesthesia_type = super::load_settings(connection)?.default_anesthesia.get(procedure).cloned();
    }
    if let Some(kind) = plan.anesthesia_type.as_deref() {
        if !ANESTHESIA_TYPES.contains(&kind) {
            return Err(AppError::Validation("Unknown anesthesia type".into()));
        }
        if plan.anesthetist_id.is_none() && kind != "local" {
            warnings.push("No anesthetist assigned".to_owned());
        }
    }
    plan.fitness_status = clean(plan.fitness_status.as_deref());
    if plan.fitness_status.as_deref().is_some_and(|value| !FITNESS.contains(&value)) {
        return Err(AppError::Validation("Unknown fitness status".into()));
    }
    for (label, value) in [("Diagnosis", &plan.diagnosis), ("Pre-op notes", &plan.pre_op_notes), ("Notes", &plan.notes)] {
        text_ok(label, value.as_deref())?;
    }
    plan.diagnosis = clean(plan.diagnosis.as_deref());
    plan.pre_op_notes = clean(plan.pre_op_notes.as_deref());
    plan.notes = clean(plan.notes.as_deref());
    Ok((duration, warnings))
}

/// No two bookings in one room overlap, across midnight too.
pub(super) fn check_overlap(
    connection: &Connection,
    room_id: i64,
    date: &str,
    start: &str,
    duration: i64,
    except: Option<i64>,
) -> Result<(), AppError> {
    let day = NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|_| AppError::Validation("bad date".into()))?;
    let start_minutes = minutes_of(start).ok_or_else(|| AppError::Validation("bad start time".into()))?;
    let iso = |d: NaiveDate| d.format("%Y-%m-%d").to_string();
    let dates = [iso(day - Duration::days(1)), iso(day), iso(day + Duration::days(1))];
    let (from, to) = (start_minutes, start_minutes + duration);
    for (id, other_date, other_start, other_duration) in ot_repo::room_bookings(connection, room_id, &dates)? {
        if Some(id) == except {
            continue;
        }
        let Some(other_start) = other_start.as_deref().and_then(minutes_of) else { continue };
        let offset = if other_date == dates[0] { -1440 } else if other_date == dates[2] { 1440 } else { 0 };
        let (other_from, other_to) = (offset + other_start, offset + other_start + other_duration);
        if from < other_to && other_from < to {
            let clock = |m: i64| format!("{:02}:{:02}", m.rem_euclid(1440) / 60, m.rem_euclid(60));
            return Err(domain(
                "OT_ROOM_BUSY",
                format!("This room is booked {other_date} {}–{} (surgery #{id})", clock(other_from), clock(other_to)),
            ));
        }
    }
    Ok(())
}

/// Doctors book for visits they own or surgeries they take part in.
fn ensure_may_book(connection: &Connection, actor: &SessionUser, visit_id: i64, plan: &SurgeryPlan) -> Result<(), AppError> {
    if actor.role == Role::Doctor {
        let me = actor.doctor_id.unwrap_or(-1);
        if [Some(plan.primary_surgeon_id), plan.assistant_surgeon_id, plan.anesthetist_id].contains(&Some(me)) {
            return Ok(());
        }
    }
    doctor_scope::ensure_visit_access(connection, actor, visit_id)
}

pub fn schedule_surgery(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    mut input: ScheduleSurgeryInput,
) -> Result<SurgeryDetail, AppError> {
    let mut connection = db::open(db_path)?;
    let settings = ensure_enabled(&connection)?;
    let (patient_id, status) = ot_extra_repo::visit_state(&connection, input.visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {}", input.visit_id)))?;
    let patient_id = patient_id.ok_or_else(|| domain("PATIENT_REQUIRED", "Link this visit to a registered patient first"))?;
    if status != "open" {
        return Err(domain("VISIT_NOT_ACTIVE", format!("This visit is {status}; surgery needs an active visit")));
    }
    let admission_id = match input.admission_id {
        Some(id) => match ot_extra_repo::admission_state(&connection, id)? {
            Some((owner, state)) if owner == patient_id && state == "admitted" => Some(id),
            Some((owner, _)) if owner != patient_id => return Err(domain("ADMISSION_MISMATCH", "That admission belongs to another patient")),
            Some(_) => return Err(domain("ADMISSION_NOT_ACTIVE", "That admission is no longer active")),
            None => return Err(AppError::NotFound(format!("admission {id}"))),
        },
        None => ot_extra_repo::current_admission(&connection, patient_id)?,
    };
    let (duration, mut warnings) = validate_plan(&connection, &mut input.plan)?;
    ensure_may_book(&connection, actor, input.visit_id, &input.plan)?;
    let plan = &input.plan;
    check_overlap(&connection, plan.ot_room_id, &plan.scheduled_date, &plan.scheduled_start, duration, None)?;
    let amounts = if can_price(actor) {
        [input.ot_charge_paise, input.surgery_charge_paise, input.anesthesia_charge_paise].map(|v| v.unwrap_or(0))
    } else {
        [0; 3]
    };
    if amounts.iter().any(|amount| !(0..=MAX_CHARGE_PAISE).contains(amount)) {
        return Err(AppError::Validation("Charges must be zero or more".into()));
    }
    let transaction = connection.transaction()?;
    let id = ot_repo::insert(&transaction, input.visit_id, admission_id, plan, duration, actor.id)?;
    audit_service::record_in(&transaction, "ot.surgery.schedule", "surgery", Some(&id.to_string()),
        &format!("{} scheduled for visit {} on {} {} (room {})", plan.procedure_name.trim(), input.visit_id,
            plan.scheduled_date, plan.scheduled_start, plan.ot_room_id), Some(&actor.username))?;
    let surgery = find(&transaction, id)?;
    warnings.extend(billing::book_charges(&transaction, &surgery, amounts, &actor.username)?);
    transaction.commit()?;
    if let Some(blood) = input.blood.as_ref().filter(|blood| blood.units > 0) {
        if !settings.crossmatch_for_surgery {
            warnings.push("Cross match for surgery is off (Settings → Blood Bank); no blood request was raised".into());
        } else {
            let request = CreateRequestInput {
                visit_id: input.visit_id,
                component: blood.component.clone(),
                units_requested: blood.units,
                urgency: blood.urgency.clone(),
                indication: Some(format!("Surgery: {} on {} {}", plan.procedure_name.trim(), plan.scheduled_date, plan.scheduled_start)),
                notes: Some(format!("OT surgery #{id}")),
            };
            match bloodbank_service::create_request(db_path, events, actor, request) {
                Ok(request) => ot_extra_repo::link_blood_request(&connection, id, request.id)?,
                Err(error) => warnings.push(format!("Blood request was not raised: {error}")),
            }
        }
    }
    detail_in(&connection, actor, id, warnings)
}

fn editable(surgery: &Surgery) -> Result<(), AppError> {
    ensure_unsigned(surgery)?;
    if EDITABLE.contains(&surgery.status.as_str()) {
        Ok(())
    } else {
        Err(domain("SURGERY_NOT_EDITABLE", format!("A surgery that is {} can no longer be rescheduled or edited", surgery.status.replace('_', "-"))))
    }
}

pub fn update_surgery(db_path: &Path, actor: &SessionUser, surgery_id: i64, mut plan: SurgeryPlan) -> Result<SurgeryDetail, AppError> {
    let mut connection = db::open(db_path)?;
    ensure_enabled(&connection)?;
    let surgery = find(&connection, surgery_id)?;
    ensure_write(&connection, actor, &surgery)?;
    editable(&surgery)?;
    let (duration, mut warnings) = validate_plan(&connection, &mut plan)?;
    check_overlap(&connection, plan.ot_room_id, &plan.scheduled_date, &plan.scheduled_start, duration, Some(surgery_id))?;
    let transaction = connection.transaction()?;
    ot_repo::update_plan(&transaction, surgery_id, &plan, duration)?;
    audit_service::record_in(&transaction, "ot.surgery.update", "surgery", Some(&surgery_id.to_string()),
        &format!("Surgery {surgery_id} edited: {} on {} {}", plan.procedure_name.trim(), plan.scheduled_date, plan.scheduled_start),
        Some(&actor.username))?;
    if plan.anesthetist_id.is_none() {
        warnings.extend(billing::drop_anesthesia_without_anesthetist(&transaction, &find(&transaction, surgery_id)?, &actor.username)?);
    }
    transaction.commit()?;
    detail_in(&connection, actor, surgery_id, warnings)
}

/// Calendar drag: new date, start and room; nothing else changes.
pub fn reschedule_surgery(
    db_path: &Path,
    actor: &SessionUser,
    surgery_id: i64,
    date: &str,
    start: &str,
    room_id: Option<i64>,
) -> Result<SurgeryDetail, AppError> {
    let mut connection = db::open(db_path)?;
    ensure_enabled(&connection)?;
    let surgery = find(&connection, surgery_id)?;
    ensure_write(&connection, actor, &surgery)?;
    editable(&surgery)?;
    NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|_| AppError::Validation("Date must be YYYY-MM-DD".into()))?;
    minutes_of(start).ok_or_else(|| AppError::Validation("Start time must be HH:MM".into()))?;
    let room_id = room_id.unwrap_or(surgery.ot_room_id);
    if room_id != surgery.ot_room_id && !ot_extra_repo::find_room(&connection, room_id)?.is_some_and(|room| room.active) {
        return Err(domain("ROOM_INACTIVE", "That OT room is not available"));
    }
    check_overlap(&connection, room_id, date, start, surgery.scheduled_duration_minutes, Some(surgery_id))?;
    let transaction = connection.transaction()?;
    ot_repo::reschedule(&transaction, surgery_id, date, start, room_id)?;
    audit_service::record_in(&transaction, "ot.surgery.reschedule", "surgery", Some(&surgery_id.to_string()),
        &format!("Surgery {surgery_id} moved from {} {} to {date} {start} (room {room_id})",
            surgery.scheduled_date, surgery.scheduled_start.as_deref().unwrap_or("—")), Some(&actor.username))?;
    transaction.commit()?;
    detail_in(&connection, actor, surgery_id, Vec::new())
}

fn reason_ok(reason: &str) -> Result<&str, AppError> {
    let reason = reason.trim();
    if reason.is_empty() || reason.chars().count() > 500 {
        return Err(AppError::Validation("A reason (up to 500 characters) is required".into()));
    }
    Ok(reason)
}

/// New date (and optionally time); charges and checklist are kept as they are.
pub fn postpone_surgery(
    db_path: &Path,
    actor: &SessionUser,
    surgery_id: i64,
    date: &str,
    start: Option<&str>,
    reason: &str,
) -> Result<SurgeryDetail, AppError> {
    let reason = reason_ok(reason)?;
    let mut connection = db::open(db_path)?;
    ensure_enabled(&connection)?;
    let surgery = find(&connection, surgery_id)?;
    ensure_write(&connection, actor, &surgery)?;
    editable(&surgery)?;
    NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|_| AppError::Validation("New date must be YYYY-MM-DD".into()))?;
    let start = clean(start).or(surgery.scheduled_start.clone()).unwrap_or_default();
    minutes_of(&start).ok_or_else(|| AppError::Validation("Start time must be HH:MM".into()))?;
    check_overlap(&connection, surgery.ot_room_id, date, &start, surgery.scheduled_duration_minutes, Some(surgery_id))?;
    let transaction = connection.transaction()?;
    if !ot_repo::postpone(&transaction, surgery_id, date, &start, actor.id, reason)? {
        return Err(domain("SURGERY_CHANGED", "The surgery was changed by someone else; reload and try again"));
    }
    audit_service::record_in(&transaction, "ot.surgery.postpone", "surgery", Some(&surgery_id.to_string()),
        &format!("Surgery {surgery_id} postponed from {} to {date} {start}: {reason}", surgery.scheduled_date), Some(&actor.username))?;
    transaction.commit()?;
    detail_in(&connection, actor, surgery_id, Vec::new())
}

/// Unpaid charges are voided; paid ones stay for the desk to refund through a
/// payment reversal. Linked blood requests are cancelled (units back to stock).
pub fn cancel_surgery(db_path: &Path, actor: &SessionUser, surgery_id: i64, reason: &str) -> Result<SurgeryDetail, AppError> {
    let reason = reason_ok(reason)?;
    let mut connection = db::open(db_path)?;
    let surgery = find(&connection, surgery_id)?;
    ensure_write(&connection, actor, &surgery)?;
    editable(&surgery)?;
    let transaction = connection.transaction()?;
    if !ot_repo::set_status(&transaction, surgery_id, &EDITABLE, "cancelled", actor.id, Some(reason))? {
        return Err(domain("SURGERY_CHANGED", "The surgery was changed by someone else; reload and try again"));
    }
    let mut warnings = billing::void_unpaid(&transaction, &surgery, &format!("Surgery cancelled: {reason}"), &actor.username)?;
    audit_service::record_in(&transaction, "ot.surgery.cancel", "surgery", Some(&surgery_id.to_string()),
        &format!("Surgery {surgery_id} ({}) cancelled: {reason}", surgery.procedure_name), Some(&actor.username))?;
    transaction.commit()?;
    for request_id in ot_extra_repo::blood_request_ids(&connection, surgery_id)? {
        let open = crate::db::repositories::blood_request_repo::find(&connection, request_id)?
            .is_some_and(|request| !matches!(request.status.as_str(), "cancelled" | "rejected" | "transfused"));
        if open {
            if let Err(error) = bloodbank_service::cancel_request(db_path, actor, request_id, &format!("Surgery cancelled: {reason}")) {
                warnings.push(format!("Blood request #{request_id} was not cancelled: {error}"));
            }
        }
    }
    detail_in(&connection, actor, surgery_id, warnings)
}
