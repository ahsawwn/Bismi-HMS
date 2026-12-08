use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::payment::{
    ChargeState, Payment, PaymentFilter, PaymentPreferences, PaymentRow, PaymentsSummary, RaastQr,
    RaastQrInput, RecordPayment, ReversePayment, ShiftCloseSummary, VoidCharge,
};
use crate::services::{payment_service, raast_qr};

#[tauri::command]
pub fn record_payment(
    input: RecordPayment,
    state: State<'_, AppState>,
) -> Result<ChargeState, AppError> {
    let actor = auth::require_with(&state, &auth::DESK_ROLES, "record_payment")?;
    payment_service::record_payment(&state.db_path, input, &actor.username)
}

#[tauri::command]
pub fn reverse_payment(
    id: i64,
    input: ReversePayment,
    state: State<'_, AppState>,
) -> Result<ChargeState, AppError> {
    let actor = auth::require_with(&state, &auth::DESK_ROLES, "reverse_payment")?;
    payment_service::reverse_payment(&state.db_path, id, &input.reason, &actor.username)
}

#[tauri::command]
pub fn void_visit_charge(
    id: i64,
    input: VoidCharge,
    state: State<'_, AppState>,
) -> Result<ChargeState, AppError> {
    let actor = auth::require_with(&state, &auth::DESK_ROLES, "void_charge")?;
    payment_service::void_charge(&state.db_path, id, input, &actor.username)
}

#[tauri::command]
pub fn get_charge_state(id: i64, state: State<'_, AppState>) -> Result<ChargeState, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    payment_service::get_charge_state(&state.db_path, id)
}

#[tauri::command]
pub fn list_charge_payments(id: i64, state: State<'_, AppState>) -> Result<Vec<Payment>, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    payment_service::payments_for_charge_history(&state.db_path, id)
}

#[tauri::command]
pub fn list_visit_payments(id: i64, state: State<'_, AppState>) -> Result<Vec<Payment>, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    payment_service::list_payments_for_visit(&state.db_path, id)
}

#[tauri::command]
pub fn list_payments(
    input: PaymentFilter,
    state: State<'_, AppState>,
) -> Result<Vec<PaymentRow>, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    payment_service::list_payments(&state.db_path, input)
}

#[tauri::command]
pub fn get_payments_summary(
    date: String,
    state: State<'_, AppState>,
) -> Result<PaymentsSummary, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    payment_service::payments_summary_for_date(&state.db_path, &date)
}

#[tauri::command]
pub fn get_shift_close_summary(
    shift_id: i64,
    state: State<'_, AppState>,
) -> Result<ShiftCloseSummary, AppError> {
    auth::require_any(&state, &auth::FINANCE_ROLES)?;
    payment_service::shift_close_summary(&state.db_path, shift_id)
}

#[tauri::command]
pub fn get_payment_preferences(
    state: State<'_, AppState>,
) -> Result<PaymentPreferences, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    payment_service::preferences(&state.db_path)
}

#[tauri::command]
pub fn generate_raast_qr(
    input: RaastQrInput,
    state: State<'_, AppState>,
) -> Result<RaastQr, AppError> {
    auth::require_any(&state, &auth::DESK_ROLES)?;
    raast_qr::generate(&state.db_path, input)
}
