//! Blood bank commands: parse args → auth → the same service the HTTP door calls.

use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::bloodbank::{
    AdmissionBlood, BloodBankSettings, BloodDashboard, BloodRequest, BloodUnit, CreateRequestInput,
    CrossMatch, DonorScreening, EndTransfusionInput, InventoryCell, LowStock, MatchCandidates,
    MatchUnitsInput, ReceiveUnitsInput, SaveDonorScreeningInput, SetPatientHbInput, Transfusion,
    TransfusionFilter, TransfusionVitals, UnitFilter, VisitBlood,
};
use crate::services::bloodbank_service as blood;

fn path(result: Result<std::path::PathBuf, AppError>) -> Result<String, AppError> {
    Ok(result?.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn get_bloodbank_dashboard(state: State<'_, AppState>) -> Result<BloodDashboard, AppError> {
    let actor = auth::require_any(&state, &auth::BLOODBANK_ROLES)?;
    blood::dashboard(&state.db_path, &actor)
}

#[tauri::command]
pub fn get_bloodbank_settings(state: State<'_, AppState>) -> Result<BloodBankSettings, AppError> {
    auth::require_any(&state, &auth::ALL_ROLES)?;
    blood::get_settings(&state.db_path)
}

#[tauri::command]
pub fn list_blood_units(filter: Option<UnitFilter>, state: State<'_, AppState>) -> Result<Vec<BloodUnit>, AppError> {
    let actor = auth::require_any(&state, &auth::BLOODBANK_ROLES)?;
    blood::list_units(&state.db_path, &actor, filter.unwrap_or_default())
}

#[tauri::command]
pub fn blood_inventory_summary(state: State<'_, AppState>) -> Result<Vec<InventoryCell>, AppError> {
    auth::require_any(&state, &auth::BLOODBANK_ROLES)?;
    blood::inventory_summary(&state.db_path)
}

#[tauri::command]
pub fn blood_low_stock(state: State<'_, AppState>) -> Result<Vec<LowStock>, AppError> {
    auth::require_any(&state, &auth::BLOODBANK_ROLES)?;
    blood::low_stock_alerts(&state.db_path)
}

#[tauri::command]
pub fn blood_expiring_soon(state: State<'_, AppState>) -> Result<Vec<BloodUnit>, AppError> {
    let actor = auth::require_any(&state, &auth::BLOODBANK_ROLES)?;
    blood::expiring_soon(&state.db_path, &actor)
}

#[tauri::command]
pub fn receive_blood_units(input: ReceiveUnitsInput, state: State<'_, AppState>) -> Result<Vec<BloodUnit>, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    blood::receive_units(&state.db_path, &actor, input)
}

#[tauri::command]
pub fn discard_blood_unit(unit_id: i64, reason: String, state: State<'_, AppState>) -> Result<BloodUnit, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    blood::discard_unit(&state.db_path, &actor, unit_id, &reason)
}

#[tauri::command]
pub fn return_blood_unit(unit_id: i64, reason: String, state: State<'_, AppState>) -> Result<BloodUnit, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    blood::return_unit(&state.db_path, &actor, unit_id, &reason)
}

#[tauri::command]
pub fn list_blood_requests(status: Option<String>, state: State<'_, AppState>) -> Result<Vec<BloodRequest>, AppError> {
    auth::require_any(&state, &auth::BLOODBANK_ROLES)?;
    blood::list_requests(&state.db_path, status.as_deref())
}

#[tauri::command]
pub fn list_request_cross_matches(request_id: i64, state: State<'_, AppState>) -> Result<Vec<CrossMatch>, AppError> {
    auth::require_any(&state, &auth::BLOODBANK_ROLES)?;
    blood::request_cross_matches(&state.db_path, request_id)
}

#[tauri::command]
pub fn create_blood_request(input: CreateRequestInput, state: State<'_, AppState>) -> Result<BloodRequest, AppError> {
    let actor = auth::require_any(&state, &auth::BLOOD_REQUEST_ROLES)?;
    blood::create_request(&state.db_path, &state.events, &actor, input)
}

#[tauri::command]
pub fn cancel_blood_request(request_id: i64, reason: String, state: State<'_, AppState>) -> Result<BloodRequest, AppError> {
    let actor = auth::require_any(&state, &auth::BLOOD_CANCEL_ROLES)?;
    blood::cancel_request(&state.db_path, &actor, request_id, &reason)
}

#[tauri::command]
pub fn get_match_candidates(
    request_id: i64,
    patient_blood_group: Option<String>,
    state: State<'_, AppState>,
) -> Result<MatchCandidates, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    blood::match_candidates(&state.db_path, &actor, request_id, patient_blood_group.as_deref())
}

#[tauri::command]
pub fn match_blood_units(input: MatchUnitsInput, state: State<'_, AppState>) -> Result<Vec<CrossMatch>, AppError> {
    let actor = auth::require_with(&state, &auth::LAB_ROLES, "cross_match")?;
    blood::match_units(&state.db_path, &actor, input)
}

#[tauri::command]
pub fn verify_crossmatch(cross_match_id: i64, state: State<'_, AppState>) -> Result<CrossMatch, AppError> {
    let actor = auth::require_with(&state, &auth::LAB_ROLES, "verify_crossmatch")?;
    blood::verify_crossmatch(&state.db_path, &actor, cross_match_id)
}

#[tauri::command]
pub fn issue_blood_units(request_id: i64, unit_ids: Vec<i64>, state: State<'_, AppState>) -> Result<Vec<CrossMatch>, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    blood::issue_units(&state.db_path, &actor, request_id, &unit_ids)
}

#[tauri::command]
pub fn get_visit_blood(visit_id: i64, state: State<'_, AppState>) -> Result<VisitBlood, AppError> {
    let actor = auth::require_any(&state, &auth::BLOOD_VISIT_READ_ROLES)?;
    blood::visit_blood(&state.db_path, &actor, visit_id)
}

#[tauri::command]
pub fn get_patient_blood(patient_id: i64, state: State<'_, AppState>) -> Result<VisitBlood, AppError> {
    let actor = auth::require_any(&state, &auth::BLOOD_VISIT_READ_ROLES)?;
    blood::patient_blood(&state.db_path, &actor, patient_id)
}

#[tauri::command]
pub fn get_admission_blood(admission_id: i64, state: State<'_, AppState>) -> Result<AdmissionBlood, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    blood::admission_blood(&state.db_path, &actor, admission_id)
}

#[tauri::command]
pub fn start_transfusion(
    cross_match_id: i64,
    pre_vitals: TransfusionVitals,
    state: State<'_, AppState>,
) -> Result<Transfusion, AppError> {
    let actor = auth::require_any(&state, &auth::TRANSFUSION_ROLES)?;
    blood::start_transfusion(&state.db_path, &actor, cross_match_id, pre_vitals)
}

#[tauri::command]
pub fn end_transfusion(
    transfusion_id: i64,
    input: EndTransfusionInput,
    state: State<'_, AppState>,
) -> Result<Transfusion, AppError> {
    let actor = auth::require_any(&state, &auth::TRANSFUSION_ROLES)?;
    blood::end_transfusion(&state.db_path, &state.events, &actor, transfusion_id, input)
}

#[tauri::command]
pub fn list_transfusions(filter: Option<TransfusionFilter>, state: State<'_, AppState>) -> Result<Vec<Transfusion>, AppError> {
    auth::require_any(&state, &auth::BLOODBANK_ROLES)?;
    blood::list_transfusions(&state.db_path, filter.unwrap_or_default())
}

#[tauri::command]
pub fn review_transfusion_reaction(
    transfusion_id: i64,
    notes: Option<String>,
    state: State<'_, AppState>,
) -> Result<Transfusion, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    blood::review_reaction(&state.db_path, &actor, transfusion_id, notes.as_deref())
}

#[tauri::command]
pub fn generate_crossmatch_report(request_id: i64, state: State<'_, AppState>) -> Result<String, AppError> {
    auth::require_any(&state, &auth::BLOODBANK_ROLES)?;
    path(blood::crossmatch_report(&state.db_path, request_id))
}

#[tauri::command]
pub fn generate_transfusion_record(transfusion_id: i64, state: State<'_, AppState>) -> Result<String, AppError> {
    auth::require_any(&state, &auth::BLOODBANK_ROLES)?;
    path(blood::transfusion_record(&state.db_path, transfusion_id))
}

#[tauri::command]
pub fn generate_blood_issue_slip_pdf(request_id: i64, state: State<'_, AppState>) -> Result<String, AppError> {
    auth::require_any(&state, &auth::BLOODBANK_ROLES)?;
    path(blood::issue_slip_pdf(&state.db_path, request_id))
}

#[tauri::command]
pub fn print_blood_issue_slip(request_id: i64, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::BLOODBANK_ROLES)?;
    blood::print_issue_slip(&state.db_path, request_id, &actor)?;
    Ok(true)
}

#[tauri::command]
pub fn save_donor_screening(input: SaveDonorScreeningInput, state: State<'_, AppState>) -> Result<DonorScreening, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    blood::save_donor_screening(&state.db_path, &actor, input)
}

#[tauri::command]
pub fn get_donor_screening(unit_id: i64, state: State<'_, AppState>) -> Result<Option<DonorScreening>, AppError> {
    auth::require_any(&state, &auth::BLOODBANK_ROLES)?;
    blood::get_donor_screening(&state.db_path, unit_id)
}

#[tauri::command]
pub fn set_patient_hb(input: SetPatientHbInput, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    blood::set_patient_hb(&state.db_path, &actor, input.request_id, input.hb)?;
    Ok(true)
}
