//! Gynec / OB commands: parse args → auth → the same service the HTTP door calls.
//! The specialty gate is in gynec_service::access, not here.

use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::gynec::{
    AncInput, AncVisit, ClosePregnancyInput, DeliveryInput, DrugSafety, GynecContext, ObstetricRecord,
    Pregnancy, PregnancyInput, UltrasoundImage, UltrasoundImageInput, UltrasoundInput, UltrasoundReport,
    UpdatePregnancyInput,
};
use crate::services::gynec_service as gynec;

#[tauri::command]
pub fn get_gynec_context(visit_id: i64, state: State<'_, AppState>) -> Result<GynecContext, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_READ_ROLES)?;
    gynec::consult_context(&state.db_path, &actor, visit_id)
}

#[tauri::command]
pub fn create_pregnancy(input: PregnancyInput, state: State<'_, AppState>) -> Result<Pregnancy, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_WRITE_ROLES)?;
    gynec::create_pregnancy(&state.db_path, &actor, input)
}

#[tauri::command]
pub fn update_pregnancy(pregnancy_id: i64, input: UpdatePregnancyInput, state: State<'_, AppState>) -> Result<Pregnancy, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_WRITE_ROLES)?;
    gynec::update_pregnancy(&state.db_path, &actor, pregnancy_id, input)
}

#[tauri::command]
pub fn close_pregnancy(pregnancy_id: i64, input: ClosePregnancyInput, state: State<'_, AppState>) -> Result<Pregnancy, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_WRITE_ROLES)?;
    gynec::close_pregnancy(&state.db_path, &actor, pregnancy_id, input)
}

#[tauri::command]
pub fn record_delivery(pregnancy_id: i64, input: DeliveryInput, state: State<'_, AppState>) -> Result<Pregnancy, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_WRITE_ROLES)?;
    gynec::record_delivery(&state.db_path, &actor, pregnancy_id, input)
}

#[tauri::command]
pub fn get_active_pregnancy(patient_id: i64, state: State<'_, AppState>) -> Result<Option<Pregnancy>, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_READ_ROLES)?;
    gynec::get_active_pregnancy(&state.db_path, &actor, patient_id)
}

#[tauri::command]
pub fn list_pregnancies(patient_id: i64, state: State<'_, AppState>) -> Result<Vec<Pregnancy>, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_READ_ROLES)?;
    gynec::list_pregnancies(&state.db_path, &actor, patient_id)
}

#[tauri::command]
pub fn get_obstetric_record(patient_id: i64, state: State<'_, AppState>) -> Result<ObstetricRecord, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_READ_ROLES)?;
    gynec::obstetric_record(&state.db_path, &actor, patient_id)
}

#[tauri::command]
pub fn get_admission_pregnancy(admission_id: i64, state: State<'_, AppState>) -> Result<Option<Pregnancy>, AppError> {
    let actor = auth::require_any(&state, &auth::NURSING_ROLES)?;
    gynec::admission_pregnancy(&state.db_path, &actor, admission_id)
}

#[tauri::command]
pub fn record_anc_visit(pregnancy_id: i64, visit_id: i64, input: AncInput, state: State<'_, AppState>) -> Result<AncVisit, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_WRITE_ROLES)?;
    gynec::record_anc_visit(&state.db_path, &actor, pregnancy_id, visit_id, input)
}

#[tauri::command]
pub fn create_ultrasound_report(input: UltrasoundInput, state: State<'_, AppState>) -> Result<UltrasoundReport, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_WRITE_ROLES)?;
    gynec::create_ultrasound_report(&state.db_path, &actor, input)
}

#[tauri::command]
pub fn update_ultrasound_report(report_id: i64, input: UltrasoundInput, state: State<'_, AppState>) -> Result<UltrasoundReport, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_WRITE_ROLES)?;
    gynec::update_ultrasound_report(&state.db_path, &actor, report_id, input)
}

#[tauri::command]
pub fn sign_ultrasound_report(report_id: i64, state: State<'_, AppState>) -> Result<UltrasoundReport, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_WRITE_ROLES)?;
    gynec::sign_ultrasound_report(&state.db_path, &actor, report_id)
}

#[tauri::command]
pub fn reopen_ultrasound_report(report_id: i64, reason: String, state: State<'_, AppState>) -> Result<UltrasoundReport, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_WRITE_ROLES)?;
    gynec::reopen_ultrasound_report(&state.db_path, &actor, report_id, &reason)
}

#[tauri::command]
pub fn add_ultrasound_images(report_id: i64, images: Vec<UltrasoundImageInput>, state: State<'_, AppState>) -> Result<UltrasoundReport, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_WRITE_ROLES)?;
    gynec::add_ultrasound_images(&state.db_path, &actor, report_id, images)
}

#[tauri::command]
pub fn remove_ultrasound_image(report_id: i64, index: usize, state: State<'_, AppState>) -> Result<UltrasoundReport, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_WRITE_ROLES)?;
    gynec::remove_ultrasound_image(&state.db_path, &actor, report_id, index)
}

#[tauri::command]
pub fn get_ultrasound_report(report_id: i64, state: State<'_, AppState>) -> Result<UltrasoundReport, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_READ_ROLES)?;
    gynec::get_ultrasound_report(&state.db_path, &actor, report_id)
}

#[tauri::command]
pub fn list_ultrasounds(patient_id: i64, state: State<'_, AppState>) -> Result<Vec<UltrasoundReport>, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_READ_ROLES)?;
    gynec::list_ultrasounds(&state.db_path, &actor, patient_id)
}

#[tauri::command]
pub fn get_ultrasound_image(report_id: i64, index: usize, state: State<'_, AppState>) -> Result<UltrasoundImage, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_READ_ROLES)?;
    gynec::ultrasound_image(&state.db_path, &actor, report_id, index)
}

#[tauri::command]
pub fn generate_ultrasound_report(report_id: i64, state: State<'_, AppState>) -> Result<String, AppError> {
    let actor = auth::require_any(&state, &auth::GYNEC_READ_ROLES)?;
    gynec::get_ultrasound_report(&state.db_path, &actor, report_id)?;
    Ok(gynec::ultrasound_report_pdf(&state.db_path, report_id)?.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn check_drug_pregnancy_safety(drug_name: String, pregnancy_weeks: Option<i64>, state: State<'_, AppState>) -> Result<DrugSafety, AppError> {
    auth::require_any(&state, &auth::GYNEC_DRUG_ROLES)?;
    gynec::check_drug_pregnancy_safety(&state.db_path, &drug_name, pregnancy_weeks)
}

#[tauri::command]
pub fn check_drugs_pregnancy_safety(drug_names: Vec<String>, pregnancy_weeks: Option<i64>, state: State<'_, AppState>) -> Result<Vec<DrugSafety>, AppError> {
    auth::require_any(&state, &auth::GYNEC_DRUG_ROLES)?;
    gynec::check_drugs_pregnancy_safety(&state.db_path, &drug_names, pregnancy_weeks)
}
