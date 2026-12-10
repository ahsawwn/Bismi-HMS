//! External lab referrals and the WhatsApp share settings.

use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::referral::{CreateReferral, ReferralPatient, ReferralResult, ReferralShare, WhatsappSettings};
use crate::services::referral_service;

#[tauri::command]
pub fn create_referral_order(input: CreateReferral, state: State<'_, AppState>) -> Result<ReferralResult, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    referral_service::create(&state.db_path, &state.events, &actor, input)
}

#[tauri::command]
pub fn search_referral_patients(query: String, state: State<'_, AppState>) -> Result<Vec<ReferralPatient>, AppError> {
    let actor = auth::require_any(&state, &auth::LAB_ROLES)?;
    referral_service::search_patients(&state.db_path, &actor, &query)
}

#[tauri::command]
pub fn get_referral_share(lab_order_id: i64, state: State<'_, AppState>) -> Result<ReferralShare, AppError> {
    auth::require_any(&state, &auth::REFERRAL_SHARE_ROLES)?;
    referral_service::share_for(&state.db_path, lab_order_id)
}

#[tauri::command]
pub fn mark_referral_shared(lab_order_id: i64, state: State<'_, AppState>) -> Result<bool, AppError> {
    let actor = auth::require_any(&state, &auth::REFERRAL_SHARE_ROLES)?;
    referral_service::mark_shared(&state.db_path, &actor, lab_order_id)
}

#[tauri::command]
pub fn get_whatsapp_settings(state: State<'_, AppState>) -> Result<WhatsappSettings, AppError> {
    auth::require_any(&state, &auth::ADMIN_ONLY)?;
    referral_service::whatsapp_settings(&state.db_path)
}

#[tauri::command]
pub fn save_whatsapp_settings(input: WhatsappSettings, state: State<'_, AppState>) -> Result<WhatsappSettings, AppError> {
    let actor = auth::require_with(&state, &auth::ADMIN_ONLY, "manage_settings")?;
    referral_service::save_whatsapp_settings(&state.db_path, input, &actor.username)
}
