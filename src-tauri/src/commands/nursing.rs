use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::iv::{IvNote, IvRecording, WardIvOrder};
use crate::models::nurse_duty::{HomeVisitDetail, NurseDutyStatus, NurseHomeVisit, NurseOption};
use crate::models::nursing::{
    AdmissionDetail, AdmissionNote, AdmissionOrders, NurseWard, Vitals, VitalsInput,
    WardAdmission, WardBed,
};
use crate::services::{nurse_duty_service, nursing_service};

#[tauri::command]
pub fn list_nurse_wards(state: State<'_, AppState>) -> Result<Vec<NurseWard>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nursing_service::list_wards(&state.db_path, &actor)
}

#[tauri::command]
pub fn list_ward_beds(ward_id: i64, state: State<'_, AppState>) -> Result<Vec<WardBed>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nursing_service::list_ward_beds(&state.db_path, &actor, ward_id)
}

#[tauri::command]
pub fn list_ward_admissions(
    ward_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<WardAdmission>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nursing_service::list_ward_admissions(&state.db_path, &actor, ward_id)
}

#[tauri::command]
pub fn get_admission_detail(
    admission_id: i64,
    state: State<'_, AppState>,
) -> Result<AdmissionDetail, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_READ_ROLES)?;
    nursing_service::get_admission_detail(&state.db_path, &actor, admission_id)
}

#[tauri::command]
pub fn record_vitals(
    admission_id: i64,
    vitals: VitalsInput,
    state: State<'_, AppState>,
) -> Result<Vitals, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nursing_service::record_vitals(&state.db_path, &actor, admission_id, vitals)
}

#[tauri::command]
pub fn list_vitals(
    admission_id: i64,
    limit: Option<i64>,
    state: State<'_, AppState>,
) -> Result<Vec<Vitals>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_READ_ROLES)?;
    nursing_service::list_vitals(&state.db_path, &actor, admission_id, limit)
}

#[tauri::command]
pub fn list_active_iv_orders(
    admission_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<IvRecording>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nursing_service::list_active_iv_orders(&state.db_path, &actor, admission_id)
}

#[tauri::command]
pub fn get_admission_orders(
    admission_id: i64,
    state: State<'_, AppState>,
) -> Result<AdmissionOrders, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nursing_service::admission_orders(&state.db_path, &actor, admission_id)
}

#[tauri::command]
pub fn update_iv_status(
    iv_order_id: i64,
    status: String,
    state: State<'_, AppState>,
) -> Result<IvRecording, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nursing_service::update_iv_status(&state.db_path, &actor, iv_order_id, &status)
}

#[tauri::command]
pub fn list_ward_iv_orders(
    ward_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<WardIvOrder>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nursing_service::list_ward_iv_orders(&state.db_path, &actor, ward_id)
}

#[tauri::command]
pub fn pause_iv_order(
    iv_order_id: i64,
    reason: Option<String>,
    state: State<'_, AppState>,
) -> Result<IvRecording, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nursing_service::pause_iv(&state.db_path, &actor, iv_order_id, reason)
}

#[tauri::command]
pub fn resume_iv_order(
    iv_order_id: i64,
    state: State<'_, AppState>,
) -> Result<IvRecording, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nursing_service::resume_iv(&state.db_path, &actor, iv_order_id)
}

#[tauri::command]
pub fn add_iv_note(
    iv_order_id: i64,
    note: String,
    state: State<'_, AppState>,
) -> Result<IvNote, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_NOTE_ROLES)?;
    nursing_service::add_iv_note(&state.db_path, &actor, iv_order_id, &note)
}

#[tauri::command]
pub fn list_iv_notes(
    iv_order_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<IvNote>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_READ_ROLES)?;
    nursing_service::list_iv_notes(&state.db_path, &actor, iv_order_id)
}

#[tauri::command]
pub fn get_iv_vitals(
    iv_order_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<Vitals>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_READ_ROLES)?;
    nursing_service::iv_vitals(&state.db_path, &actor, iv_order_id)
}

#[tauri::command]
pub fn list_admission_notes(
    admission_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<AdmissionNote>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_READ_ROLES)?;
    nursing_service::list_admission_notes(&state.db_path, &actor, admission_id)
}

#[tauri::command]
pub fn add_admission_note(
    admission_id: i64,
    note: String,
    state: State<'_, AppState>,
) -> Result<AdmissionNote, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_NOTE_ROLES)?;
    nursing_service::add_admission_note(&state.db_path, &actor, admission_id, &note)
}

#[tauri::command]
pub fn get_nurse_duty_status(state: State<'_, AppState>) -> Result<NurseDutyStatus, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nurse_duty_service::get_my_duty_status(&state.db_path, &actor)
}

#[tauri::command]
pub fn set_nurse_duty_status(
    status: String,
    reason: Option<String>,
    state: State<'_, AppState>,
) -> Result<NurseDutyStatus, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nurse_duty_service::set_my_duty_status(&state.db_path, &actor, &status, reason)
}

#[tauri::command]
pub fn list_on_duty_nurses(state: State<'_, AppState>) -> Result<Vec<NurseOption>, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    nurse_duty_service::list_on_duty_nurses(&state.db_path)
}

#[tauri::command]
pub fn list_my_home_visits(state: State<'_, AppState>) -> Result<Vec<NurseHomeVisit>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    nurse_duty_service::list_my_home_visits(&state.db_path, &actor)
}

/// Despite the `_nurse` name (kept so the nurse app's existing call sites
/// need no change), the assigned doctor may call this too — widened to
/// `HOME_VISIT_ROLES`; `nurse_duty_service::require_assigned` decides which
/// of them this particular visit actually belongs to.
#[tauri::command]
pub fn start_home_visit_nurse(
    visit_id: i64,
    state: State<'_, AppState>,
) -> Result<NurseDutyStatus, AppError> {
    let actor = auth::require_any(&state, &auth::HOME_VISIT_ROLES)?;
    nurse_duty_service::start_home_visit(&state.db_path, &actor, visit_id)
}

#[tauri::command]
pub fn complete_home_visit_nurse(
    visit_id: i64,
    state: State<'_, AppState>,
) -> Result<NurseDutyStatus, AppError> {
    let actor = auth::require_any(&state, &auth::HOME_VISIT_ROLES)?;
    nurse_duty_service::complete_home_visit(&state.db_path, &actor, visit_id)
}

/// The doctor's or nurse's own home-visit detail screen, tapped from their
/// task. Name kept generic (not `_nurse`): both the doctor and nurse mobile
/// apps call this one.
#[tauri::command]
pub fn get_home_visit(visit_id: i64, state: State<'_, AppState>) -> Result<HomeVisitDetail, AppError> {
    let actor = auth::require_any(&state, &auth::HOME_VISIT_ROLES)?;
    nurse_duty_service::get_home_visit(&state.db_path, &actor, visit_id)
}
