//! Surgery / OT commands: parse args → auth → the same service the HTTP door calls.

use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::bloodbank::BloodRequest;
use crate::models::ot::{
    ChecklistPhaseInput, ConsentScan, ConsumableInput, OperativeNotesInput, OtDashboard, OtNurse, OtRoom, OtRoomInput,
    OtSettings, PostOpRoundInput, ScheduleSurgeryInput, Surgery, SurgeryChargesInput, SurgeryDetail, SurgeryFilter,
    SurgeryPlan,
};
use crate::services::ot_service as ot;

fn path(result: Result<std::path::PathBuf, AppError>) -> Result<String, AppError> {
    Ok(result?.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn get_ot_settings(state: State<'_, AppState>) -> Result<OtSettings, AppError> {
    auth::require_any(&state, &auth::ALL_ROLES)?;
    ot::get_settings(&state.db_path)
}

#[tauri::command]
pub fn list_ot_rooms(include_inactive: Option<bool>, state: State<'_, AppState>) -> Result<Vec<OtRoom>, AppError> {
    auth::require_any(&state, &auth::OT_READ_ROLES)?;
    ot::list_rooms(&state.db_path, include_inactive.unwrap_or(false))
}

#[tauri::command]
pub fn list_ot_nurses(state: State<'_, AppState>) -> Result<Vec<OtNurse>, AppError> {
    auth::require_any(&state, &auth::OT_READ_ROLES)?;
    ot::list_nurses(&state.db_path)
}

#[tauri::command]
pub fn create_ot_room(input: OtRoomInput, state: State<'_, AppState>) -> Result<OtRoom, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    ot::create_room(&state.db_path, &actor, input)
}

#[tauri::command]
pub fn update_ot_room(room_id: i64, input: OtRoomInput, active: bool, state: State<'_, AppState>) -> Result<OtRoom, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    ot::update_room(&state.db_path, &actor, room_id, input, active)
}

#[tauri::command]
pub fn list_surgeries(filter: Option<SurgeryFilter>, state: State<'_, AppState>) -> Result<Vec<Surgery>, AppError> {
    let actor = auth::require_any(&state, &auth::OT_READ_ROLES)?;
    ot::list_surgeries(&state.db_path, &actor, filter.unwrap_or_default())
}

#[tauri::command]
pub fn get_surgery(surgery_id: i64, state: State<'_, AppState>) -> Result<SurgeryDetail, AppError> {
    let actor = auth::require_any(&state, &auth::OT_READ_ROLES)?;
    ot::get_surgery(&state.db_path, &actor, surgery_id)
}

#[tauri::command]
pub fn get_ot_dashboard(state: State<'_, AppState>) -> Result<OtDashboard, AppError> {
    let actor = auth::require_any(&state, &auth::OT_READ_ROLES)?;
    ot::dashboard(&state.db_path, &actor)
}

#[tauri::command]
pub fn ot_room_schedule(room_id: i64, date: String, state: State<'_, AppState>) -> Result<Vec<Surgery>, AppError> {
    let actor = auth::require_any(&state, &auth::OT_READ_ROLES)?;
    ot::ot_room_schedule(&state.db_path, &actor, room_id, &date)
}

#[tauri::command]
pub fn list_surgery_blood_requests(surgery_id: i64, state: State<'_, AppState>) -> Result<Vec<BloodRequest>, AppError> {
    let actor = auth::require_any(&state, &auth::OT_READ_ROLES)?;
    ot::surgery_blood_requests(&state.db_path, &actor, surgery_id)
}

#[tauri::command]
pub fn list_admission_surgeries(admission_id: i64, state: State<'_, AppState>) -> Result<Vec<Surgery>, AppError> {
    let actor = auth::require_any(&state, &auth::OT_ROUND_ROLES)?;
    ot::admission_surgeries(&state.db_path, &actor, admission_id)
}

#[tauri::command]
pub fn schedule_surgery(input: ScheduleSurgeryInput, state: State<'_, AppState>) -> Result<SurgeryDetail, AppError> {
    let actor = auth::require_any(&state, &auth::OT_SCHEDULE_ROLES)?;
    ot::schedule_surgery(&state.db_path, &state.events, &actor, input)
}

#[tauri::command]
pub fn update_surgery(surgery_id: i64, plan: SurgeryPlan, state: State<'_, AppState>) -> Result<SurgeryDetail, AppError> {
    let actor = auth::require_any(&state, &auth::OT_SCHEDULE_ROLES)?;
    ot::update_surgery(&state.db_path, &actor, surgery_id, plan)
}

#[tauri::command]
pub fn reschedule_surgery(
    surgery_id: i64,
    date: String,
    start: String,
    room_id: Option<i64>,
    state: State<'_, AppState>,
) -> Result<SurgeryDetail, AppError> {
    let actor = auth::require_any(&state, &auth::OT_SCHEDULE_ROLES)?;
    ot::reschedule_surgery(&state.db_path, &actor, surgery_id, &date, &start, room_id)
}

#[tauri::command]
pub fn postpone_surgery(
    surgery_id: i64,
    date: String,
    start: Option<String>,
    reason: String,
    state: State<'_, AppState>,
) -> Result<SurgeryDetail, AppError> {
    let actor = auth::require_any(&state, &auth::OT_SCHEDULE_ROLES)?;
    ot::postpone_surgery(&state.db_path, &actor, surgery_id, &date, start.as_deref(), &reason)
}

#[tauri::command]
pub fn cancel_surgery(surgery_id: i64, reason: String, state: State<'_, AppState>) -> Result<SurgeryDetail, AppError> {
    let actor = auth::require_any(&state, &auth::OT_SCHEDULE_ROLES)?;
    ot::cancel_surgery(&state.db_path, &actor, surgery_id, &reason)
}

#[tauri::command]
pub fn set_surgery_charges(surgery_id: i64, input: SurgeryChargesInput, state: State<'_, AppState>) -> Result<SurgeryDetail, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    ot::set_charges(&state.db_path, &actor, surgery_id, input)
}

#[tauri::command]
pub fn add_surgery_consumable(surgery_id: i64, input: ConsumableInput, state: State<'_, AppState>) -> Result<SurgeryDetail, AppError> {
    let actor = auth::require_any(&state, &auth::OT_SCHEDULE_ROLES)?;
    ot::add_consumable(&state.db_path, &actor, surgery_id, input)
}

#[tauri::command]
pub fn price_surgery_consumable(consumable_id: i64, unit_price_paise: i64, state: State<'_, AppState>) -> Result<SurgeryDetail, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    ot::price_consumable(&state.db_path, &actor, consumable_id, unit_price_paise)
}

#[tauri::command]
pub fn remove_surgery_consumable(consumable_id: i64, state: State<'_, AppState>) -> Result<SurgeryDetail, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    ot::remove_consumable(&state.db_path, &actor, consumable_id)
}

#[tauri::command]
pub fn update_surgical_checklist(
    surgery_id: i64,
    phase: String,
    input: ChecklistPhaseInput,
    state: State<'_, AppState>,
) -> Result<SurgeryDetail, AppError> {
    let actor = auth::require_any(&state, &auth::OT_CHECKLIST_ROLES)?;
    ot::update_checklist(&state.db_path, &actor, surgery_id, &phase, input)
}

#[tauri::command]
pub fn start_surgery(surgery_id: i64, state: State<'_, AppState>) -> Result<SurgeryDetail, AppError> {
    let actor = auth::require_any(&state, &auth::OT_SURGEON_ROLES)?;
    ot::start_surgery(&state.db_path, &actor, surgery_id)
}

#[tauri::command]
pub fn save_operative_notes(surgery_id: i64, input: OperativeNotesInput, state: State<'_, AppState>) -> Result<SurgeryDetail, AppError> {
    let actor = auth::require_any(&state, &auth::OT_SURGEON_ROLES)?;
    ot::save_operative_notes(&state.db_path, &actor, surgery_id, input)
}

#[tauri::command]
pub fn complete_surgery(surgery_id: i64, input: OperativeNotesInput, state: State<'_, AppState>) -> Result<SurgeryDetail, AppError> {
    let actor = auth::require_any(&state, &auth::OT_SURGEON_ROLES)?;
    ot::complete_surgery(&state.db_path, &state.events, &actor, surgery_id, input)
}

#[tauri::command]
pub fn sign_surgery(surgery_id: i64, state: State<'_, AppState>) -> Result<SurgeryDetail, AppError> {
    let actor = auth::require_any(&state, &auth::OT_SURGEON_ROLES)?;
    ot::sign_surgery(&state.db_path, &actor, surgery_id)
}

#[tauri::command]
pub fn reopen_surgery(surgery_id: i64, reason: String, state: State<'_, AppState>) -> Result<SurgeryDetail, AppError> {
    let actor = auth::require_any(&state, &auth::OT_SURGEON_ROLES)?;
    ot::reopen_surgery(&state.db_path, &actor, surgery_id, &reason)
}

#[tauri::command]
pub fn add_post_op_round(surgery_id: i64, input: PostOpRoundInput, state: State<'_, AppState>) -> Result<SurgeryDetail, AppError> {
    let actor = auth::require_any(&state, &auth::OT_ROUND_ROLES)?;
    ot::add_post_op_round(&state.db_path, &actor, surgery_id, input)
}

#[tauri::command]
pub fn upload_consent_scan(surgery_id: i64, mime: String, data: String, state: State<'_, AppState>) -> Result<SurgeryDetail, AppError> {
    let actor = auth::require_any(&state, &auth::OT_SCHEDULE_ROLES)?;
    ot::upload_consent_scan(&state.db_path, &actor, surgery_id, &mime, &data)
}

#[tauri::command]
pub fn get_consent_scan(surgery_id: i64, state: State<'_, AppState>) -> Result<Option<ConsentScan>, AppError> {
    let actor = auth::require_any(&state, &auth::OT_READ_ROLES)?;
    ot::consent_scan(&state.db_path, &actor, surgery_id)
}

#[tauri::command]
pub fn generate_operative_notes(surgery_id: i64, state: State<'_, AppState>) -> Result<String, AppError> {
    let actor = auth::require_any(&state, &auth::OT_READ_ROLES)?;
    ot::get_surgery(&state.db_path, &actor, surgery_id)?;
    path(ot::operative_notes_pdf(&state.db_path, surgery_id))
}

#[tauri::command]
pub fn generate_surgical_checklist(surgery_id: i64, state: State<'_, AppState>) -> Result<String, AppError> {
    let actor = auth::require_any(&state, &auth::OT_READ_ROLES)?;
    ot::get_surgery(&state.db_path, &actor, surgery_id)?;
    path(ot::checklist_pdf(&state.db_path, surgery_id))
}

#[tauri::command]
pub fn generate_ot_booking_slip(surgery_id: i64, state: State<'_, AppState>) -> Result<String, AppError> {
    let actor = auth::require_any(&state, &auth::OT_READ_ROLES)?;
    ot::get_surgery(&state.db_path, &actor, surgery_id)?;
    path(ot::booking_slip_pdf(&state.db_path, surgery_id))
}

#[tauri::command]
pub fn print_ot_booking_slip(surgery_id: i64, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::DESK_ROLES)?;
    ot::print_booking_slip(&state.db_path, surgery_id, &actor)?;
    Ok(true)
}
