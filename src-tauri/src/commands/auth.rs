use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::session::LoginResponse;
use crate::models::user::{AuthStatus, ChangePassword, LoginInput, SessionUser, SetupAdmin};
use crate::services::{auth_service, lan_guard, session_service, shift_service};

#[tauri::command]
pub fn get_auth_status(state: State<'_, AppState>) -> Result<AuthStatus, AppError> {
    let current_user = auth::current_session(&state)?;
    let must_change_password = match &current_user {
        Some(user) => auth_service::must_change_password(&state.db_path, user.id)?,
        None => false,
    };
    Ok(AuthStatus {
        has_users: auth_service::has_users(&state.db_path)?,
        current_user,
        must_change_password,
    })
}

#[tauri::command]
pub fn restore_session(
    token: String,
    state: State<'_, AppState>,
) -> Result<Option<SessionUser>, AppError> {
    session_service::restore(&state, &token)
}

#[tauri::command]
pub fn setup_admin(
    input: SetupAdmin,
    state: State<'_, AppState>,
) -> Result<LoginResponse, AppError> {
    let response = auth_service::setup_admin(&state.db_path, input, lan_guard::loopback())?;
    session_service::adopt(&state, &response.token)?;
    Ok(response)
}

#[tauri::command]
pub fn login(input: LoginInput, state: State<'_, AppState>) -> Result<LoginResponse, AppError> {
    let response = auth_service::login(&state.db_path, input, lan_guard::loopback())?;
    session_service::adopt(&state, &response.token)?;
    Ok(response)
}

#[tauri::command]
pub fn logout(state: State<'_, AppState>) -> Result<bool, AppError> {
    let user = auth::current_session(&state)?;
    auth::clear_session(&state)?;
    if let Some(user) = user {
        shift_service::pause_after_logout(&state.db_path, &user);
    }
    Ok(true)
}

#[tauri::command]
pub fn change_password(
    input: ChangePassword,
    state: State<'_, AppState>,
) -> Result<bool, AppError> {
    let actor = auth::require_authenticated(&state)?;
    auth_service::change_password(&state.db_path, actor.id, input)?;
    auth::clear_session(&state)?;
    Ok(true)
}
