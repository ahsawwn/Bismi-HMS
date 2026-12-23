//! Operation theatre: rooms, surgery scheduling, the three-phase WHO surgical
//! safety checklist, operative notes, consumables and post-op rounds.
//!
//! NEVER BYPASS: start needs the sign-in and time-out phases while
//! `ot.safety_checklist_required` is on; complete always needs sign-out; a
//! signed surgery refuses every edit until it is reopened (audited); two
//! surgeries never overlap in one room; surgeries are cancelled, never deleted.

use std::collections::BTreeMap;
use std::path::Path;

use chrono::{Local, NaiveDate};
use rusqlite::Connection;

use crate::db::{
    self,
    repositories::{blood_request_repo, ot_checklist_repo, ot_extra_repo, ot_repo, settings_repo, visit_repo},
};
use crate::errors::AppError;
use crate::models::ot::{OtAlert, OtDashboard, OtSettings, Surgery, SurgeryDetail, SurgeryFilter};
use crate::models::role::Capability;
use crate::models::user::{Role, SessionUser};
use crate::services::{doctor_scope, nursing_service};

mod billing;
mod checklist;
mod operate;
pub(crate) mod print;
mod rooms;
mod schedule;

pub use billing::{add_consumable, price_consumable, remove_consumable, set_charges};
pub use checklist::update_checklist;
pub use operate::{
    add_post_op_round, complete_surgery, consent_scan, reopen_surgery, save_operative_notes, sign_surgery,
    start_surgery, upload_consent_scan,
};
pub use print::{
    booking_slip_bytes, booking_slip_pdf, checklist_bytes, checklist_pdf, operative_notes_bytes, operative_notes_pdf,
    print_booking_slip,
};
pub use rooms::{create_room, list_nurses, list_rooms, update_room};
pub use schedule::{cancel_surgery, postpone_surgery, reschedule_surgery, schedule_surgery, update_surgery};

pub const COMPLETED_KIND: &str = "surgery_completed";

pub(crate) fn domain(code: &'static str, message: impl Into<String>) -> AppError {
    AppError::Domain { code, message: message.into() }
}

pub(crate) fn clean(value: Option<&str>) -> Option<String> {
    value.map(str::trim).filter(|value| !value.is_empty()).map(str::to_owned)
}

/// "Dr Ahmed" for "Ahmed", unchanged for names already stored as "Dr. Ahmed".
pub(crate) fn dr(name: &str) -> String {
    let lower = name.trim_start().to_lowercase();
    if lower.starts_with("dr ") || lower.starts_with("dr.") { name.trim().to_owned() } else { format!("Dr {}", name.trim()) }
}

pub(crate) fn today() -> NaiveDate {
    Local::now().date_naive()
}

// ===== Settings =====

fn flag(connection: &Connection, key: &str, default: bool) -> Result<bool, AppError> {
    Ok(settings_repo::get(connection, key)?
        .map(|value| value.trim().eq_ignore_ascii_case("true"))
        .unwrap_or(default))
}

fn number(connection: &Connection, key: &str, default: i64, range: (i64, i64)) -> Result<i64, AppError> {
    Ok(settings_repo::get(connection, key)?
        .and_then(|value| value.trim().parse::<i64>().ok())
        .map(|value| value.clamp(range.0, range.1))
        .unwrap_or(default))
}

pub fn load_settings(connection: &Connection) -> Result<OtSettings, AppError> {
    let procedure_list = settings_repo::get(connection, "ot.procedure_list")?
        .and_then(|json| serde_json::from_str::<Vec<String>>(&json).ok())
        .unwrap_or_default();
    let default_anesthesia = settings_repo::get(connection, "ot.default_anesthesia")?
        .and_then(|json| serde_json::from_str::<BTreeMap<String, String>>(&json).ok())
        .unwrap_or_default();
    Ok(OtSettings {
        enabled: flag(connection, "ot.enabled", true)?,
        safety_checklist_required: flag(connection, "ot.safety_checklist_required", true)?,
        procedure_list,
        default_anesthesia,
        report_hours_before: number(connection, "ot.report_hours_before", 2, (0, 24))?,
        npo_hours: number(connection, "ot.npo_hours", 8, (0, 24))?,
        crossmatch_for_surgery: flag(connection, "bloodbank.crossmatch_for_surgery", true)?,
    })
}

pub fn get_settings(db_path: &Path) -> Result<OtSettings, AppError> {
    load_settings(&db::open(db_path)?)
}

/// Writes are refused while the OT module is switched off. Reads stay open.
pub(crate) fn ensure_enabled(connection: &Connection) -> Result<OtSettings, AppError> {
    let settings = load_settings(connection)?;
    if settings.enabled {
        Ok(settings)
    } else {
        Err(domain("OT_DISABLED", "Surgery / OT is switched off in Settings → OT"))
    }
}

// ===== Access =====

/// Charges and prices: reception, accountant, admin (finance capability).
pub(crate) fn sees_money(actor: &SessionUser) -> bool {
    actor.permissions.contains(&Capability::Finance) && Capability::allowed_for(actor.role, Capability::Finance)
}

/// Pricing and charge changes: the desk (reception, admin).
pub(crate) fn can_price(actor: &SessionUser) -> bool {
    actor.permissions.contains(&Capability::Desk) && Capability::allowed_for(actor.role, Capability::Desk)
}

fn on_team(actor: &SessionUser, surgery: &Surgery) -> bool {
    match (actor.role, actor.doctor_id, actor.staff_id) {
        (Role::Doctor, Some(doctor), _) => {
            surgery.primary_surgeon_id == doctor
                || surgery.assistant_surgeon_id == Some(doctor)
                || surgery.anesthetist_id == Some(doctor)
        }
        (Role::Nurse, _, Some(staff)) => {
            surgery.scrub_nurse_id == Some(staff) || surgery.circulating_nurse_id == Some(staff)
        }
        _ => false,
    }
}

/// Nurses: the OT nurses of this surgery, or the ward the patient is admitted in.
fn ensure_nurse(connection: &Connection, actor: &SessionUser, surgery: &Surgery) -> Result<(), AppError> {
    if actor.role != Role::Nurse || on_team(actor, surgery) {
        return Ok(());
    }
    match surgery.admission_id {
        Some(admission) => nursing_service::ensure_admission(connection, actor, admission).map(|_| ()),
        None => Err(domain("FORBIDDEN", "This surgery is not in your ward")),
    }
}

pub(crate) fn ensure_read(connection: &Connection, actor: &SessionUser, surgery: &Surgery) -> Result<(), AppError> {
    ensure_nurse(connection, actor, surgery)?;
    if on_team(actor, surgery) {
        return Ok(());
    }
    doctor_scope::ensure_visit_read(connection, actor, surgery.visit_id)
}

/// Doctors write surgeries they operate on (or on their own visits).
pub(crate) fn ensure_write(connection: &Connection, actor: &SessionUser, surgery: &Surgery) -> Result<(), AppError> {
    ensure_nurse(connection, actor, surgery)?;
    if on_team(actor, surgery) {
        return Ok(());
    }
    doctor_scope::ensure_visit_access(connection, actor, surgery.visit_id)
}

pub(crate) fn ensure_unsigned(surgery: &Surgery) -> Result<(), AppError> {
    match surgery.surgeon_signature_at {
        Some(_) => Err(domain(
            "SURGERY_SIGNED",
            "This surgery record is signed and locked. The surgeon or an admin must reopen it first",
        )),
        None => Ok(()),
    }
}

pub(crate) fn find(connection: &Connection, surgery_id: i64) -> Result<Surgery, AppError> {
    if surgery_id <= 0 {
        return Err(AppError::Validation("surgeryId must be positive".into()));
    }
    ot_repo::find(connection, surgery_id)?.ok_or_else(|| AppError::NotFound(format!("surgery {surgery_id}")))
}

/// Hides money from roles without finance access.
pub(crate) fn present(mut surgery: Surgery, actor: &SessionUser) -> Surgery {
    if !sees_money(actor) {
        surgery.ot_charge_paise = None;
        surgery.surgery_charge_paise = None;
        surgery.anesthesia_charge_paise = None;
    }
    surgery
}

// ===== Reads =====

pub(crate) fn detail_in(connection: &Connection, actor: &SessionUser, surgery_id: i64, warnings: Vec<String>) -> Result<SurgeryDetail, AppError> {
    let surgery = find(connection, surgery_id)?;
    let money = sees_money(actor);
    let mut consumables = ot_extra_repo::consumables(connection, surgery_id)?;
    if !money {
        for item in &mut consumables {
            item.unit_price_paise = None;
            item.total_paise = None;
        }
    }
    let mut blood_requests = Vec::new();
    for id in ot_extra_repo::blood_request_ids(connection, surgery_id)? {
        if let Some(request) = blood_request_repo::find(connection, id)? {
            blood_requests.push(request);
        }
    }
    let charges = if money {
        let mut ids: Vec<i64> = ot_repo::charge_ids(connection, surgery_id)?.into_iter().flatten().collect();
        ids.extend(ot_extra_repo::consumable_charge_ids(connection, surgery_id)?);
        let mut charges = Vec::new();
        for id in ids {
            if let Some(charge) = visit_repo::find_charge(connection, id)? {
                charges.push(charge);
            }
        }
        Some(charges)
    } else {
        None
    };
    Ok(SurgeryDetail {
        checklist: ot_checklist_repo::find(connection, surgery_id)?,
        consumables,
        rounds: ot_extra_repo::rounds(connection, surgery_id)?,
        blood_requests,
        charges,
        warnings,
        surgery: present(surgery, actor),
    })
}

pub fn get_surgery(db_path: &Path, actor: &SessionUser, surgery_id: i64) -> Result<SurgeryDetail, AppError> {
    let connection = db::open(db_path)?;
    ensure_read(&connection, actor, &find(&connection, surgery_id)?)?;
    detail_in(&connection, actor, surgery_id, Vec::new())
}

/// Calendar and list view. Nurses only see surgeries they may reach.
pub fn list_surgeries(db_path: &Path, actor: &SessionUser, filter: SurgeryFilter) -> Result<Vec<Surgery>, AppError> {
    let connection = db::open(db_path)?;
    let rows = ot_repo::list(&connection, &filter)?;
    let mut out = Vec::with_capacity(rows.len());
    for surgery in rows {
        if actor.role == Role::Nurse && ensure_read(&connection, actor, &surgery).is_err() {
            continue;
        }
        out.push(present(surgery, actor));
    }
    out.sort_by(|a, b| {
        (a.scheduled_date.as_str(), a.scheduled_start.as_deref(), a.id)
            .cmp(&(b.scheduled_date.as_str(), b.scheduled_start.as_deref(), b.id))
    });
    Ok(out)
}

pub fn ot_room_schedule(db_path: &Path, actor: &SessionUser, room_id: i64, date: &str) -> Result<Vec<Surgery>, AppError> {
    let filter = SurgeryFilter {
        from: Some(date.into()),
        to: Some(date.into()),
        ot_room_id: Some(room_id),
        ..SurgeryFilter::default()
    };
    list_surgeries(db_path, actor, filter)
}

/// The nurse's Surgery tab: every surgery of this hospital stay.
pub fn admission_surgeries(db_path: &Path, actor: &SessionUser, admission_id: i64) -> Result<Vec<Surgery>, AppError> {
    let connection = db::open(db_path)?;
    nursing_service::ensure_admission(&connection, actor, admission_id)?;
    let mut out = Vec::new();
    for stay in nursing_service::stay_ids(&connection, admission_id)? {
        let filter = SurgeryFilter { admission_id: Some(stay), ..SurgeryFilter::default() };
        out.extend(ot_repo::list(&connection, &filter)?.into_iter().map(|s| present(s, actor)));
    }
    out.sort_by(|a, b| (b.scheduled_date.as_str(), b.id).cmp(&(a.scheduled_date.as_str(), a.id)));
    Ok(out)
}

pub fn surgery_blood_requests(
    db_path: &Path,
    actor: &SessionUser,
    surgery_id: i64,
) -> Result<Vec<crate::models::bloodbank::BloodRequest>, AppError> {
    Ok(get_surgery(db_path, actor, surgery_id)?.blood_requests)
}

/// Minutes from local midnight for "HH:MM".
pub(crate) fn minutes_of(start: &str) -> Option<i64> {
    let (hours, minutes) = start.split_once(':')?;
    let (hours, minutes): (i64, i64) = (hours.parse().ok()?, minutes.parse().ok()?);
    ((0..24).contains(&hours) && (0..60).contains(&minutes) && start.len() == 5).then_some(hours * 60 + minutes)
}

pub fn dashboard(db_path: &Path, actor: &SessionUser) -> Result<OtDashboard, AppError> {
    let date = today().format("%Y-%m-%d").to_string();
    let connection = db::open(db_path)?;
    let required = load_settings(&connection)?.safety_checklist_required;
    drop(connection);
    let mut surgeries = list_surgeries(
        db_path,
        actor,
        SurgeryFilter { from: Some(date.clone()), to: Some(date.clone()), ..SurgeryFilter::default() },
    )?;
    surgeries.sort_by(|a, b| (a.ot_room_name.as_str(), a.scheduled_start.as_deref()).cmp(&(b.ot_room_name.as_str(), b.scheduled_start.as_deref())));
    let now = Local::now();
    let now_minutes = i64::from(chrono::Timelike::hour(&now)) * 60 + i64::from(chrono::Timelike::minute(&now));
    let mut alerts = Vec::new();
    for surgery in &surgeries {
        let waiting = matches!(surgery.status.as_str(), "scheduled" | "pre_op" | "postponed");
        let label = format!("{} · {} ({})", surgery.patient_name, surgery.procedure_name, surgery.ot_room_name);
        if waiting && required && !(surgery.signin_done && surgery.timeout_done) {
            alerts.push(OtAlert { kind: "checklist_incomplete".into(), surgery_id: surgery.id, message: format!("{label}: safety checklist incomplete") });
        }
        let soon = surgery.scheduled_start.as_deref().and_then(minutes_of).is_some_and(|start| start - now_minutes < 30);
        if matches!(surgery.status.as_str(), "scheduled" | "postponed") && soon {
            alerts.push(OtAlert {
                kind: "not_pre_op".into(),
                surgery_id: surgery.id,
                message: format!("{label}: starts at {} and is not yet pre-op", surgery.scheduled_start.as_deref().unwrap_or("—")),
            });
        }
        if waiting && surgery.pending_blood_requests > 0 {
            alerts.push(OtAlert {
                kind: "blood_pending".into(),
                surgery_id: surgery.id,
                message: format!("{label}: {} blood request(s) still pending in the blood bank", surgery.pending_blood_requests),
            });
        }
    }
    Ok(OtDashboard { date, surgeries, alerts })
}

#[cfg(test)]
#[path = "ot_service/tests.rs"]
mod tests;
