use std::path::PathBuf;

use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::patient_billing::{
    BillingCharge, BulkCollect, BulkCollectResult, ChargeFilter, OutstandingPatient,
    PatientBillingSummary, StatementData, StatementRange,
};
use crate::models::payment::PaymentRow;
use crate::services::patient_billing_service;

#[tauri::command]
pub fn get_patient_billing_summary(
    patient_id: i64,
    state: State<'_, AppState>,
) -> Result<PatientBillingSummary, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    patient_billing_service::get_summary(&state.db_path, patient_id)
}

#[tauri::command]
pub fn list_patient_charges(
    patient_id: i64,
    input: ChargeFilter,
    state: State<'_, AppState>,
) -> Result<Vec<BillingCharge>, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    patient_billing_service::list_charges(&state.db_path, patient_id, input)
}

#[tauri::command]
pub fn list_patient_payments(
    patient_id: i64,
    state: State<'_, AppState>,
) -> Result<Vec<PaymentRow>, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    patient_billing_service::list_payments(&state.db_path, patient_id)
}

#[tauri::command]
pub fn list_outstanding_patients(
    since: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<OutstandingPatient>, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    patient_billing_service::list_outstanding_patients(&state.db_path, since)
}

#[tauri::command]
pub fn collect_bulk_payments(
    input: BulkCollect,
    state: State<'_, AppState>,
) -> Result<BulkCollectResult, AppError> {
    let actor = auth::require_with(&state, &auth::DESK_ROLES, "record_payment")?;
    patient_billing_service::collect_bulk_payments(&state.db_path, input, &actor.username)
}

#[tauri::command]
pub fn generate_patient_statement_pdf(
    input: StatementRange,
    state: State<'_, AppState>,
) -> Result<PathBuf, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    patient_billing_service::statement_pdf(&state.db_path, input)
}

#[tauri::command]
pub fn get_patient_statement_data(
    input: StatementRange,
    state: State<'_, AppState>,
) -> Result<StatementData, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    patient_billing_service::statement_data(&state.db_path, &input)
}
