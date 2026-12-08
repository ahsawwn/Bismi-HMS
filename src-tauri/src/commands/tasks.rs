use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::task::{
    CreateTaskInput, MyTasks, StaffTask, TaskDetail, TaskFilter, TaskTargetOptions,
};
use crate::services::task_service;

#[tauri::command]
pub fn create_task(input: CreateTaskInput, state: State<'_, AppState>) -> Result<StaffTask, AppError> {
    let actor = auth::require_any(&state, &auth::TASK_CREATE_ROLES)?;
    task_service::create_task(&state.db_path, &state.events, &actor, input)
}

#[tauri::command]
pub fn list_task_targets(state: State<'_, AppState>) -> Result<TaskTargetOptions, AppError> {
    let actor = auth::require_any(&state, &auth::TASK_CREATE_ROLES)?;
    task_service::target_options(&state.db_path, &actor)
}

#[tauri::command]
pub fn accept_task(task_id: i64, state: State<'_, AppState>) -> Result<StaffTask, AppError> {
    let actor = auth::require_authenticated(&state)?;
    task_service::accept_task(&state.db_path, &state.events, &actor, task_id)
}

#[tauri::command]
pub fn start_task(task_id: i64, state: State<'_, AppState>) -> Result<StaffTask, AppError> {
    let actor = auth::require_authenticated(&state)?;
    task_service::start_task(&state.db_path, &actor, task_id)
}

#[tauri::command]
pub fn complete_task(
    task_id: i64,
    notes: Option<String>,
    state: State<'_, AppState>,
) -> Result<StaffTask, AppError> {
    let actor = auth::require_authenticated(&state)?;
    task_service::complete_task(&state.db_path, &state.events, &actor, task_id, notes)
}

#[tauri::command]
pub fn cancel_task(task_id: i64, reason: String, state: State<'_, AppState>) -> Result<StaffTask, AppError> {
    let actor = auth::require_authenticated(&state)?;
    task_service::cancel_task(&state.db_path, &state.events, &actor, task_id, &reason)
}

#[tauri::command]
pub fn reassign_task(
    task_id: i64,
    new_user_id: i64,
    state: State<'_, AppState>,
) -> Result<StaffTask, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    task_service::reassign_task(&state.db_path, &state.events, &actor, task_id, new_user_id)
}

#[tauri::command]
pub fn get_task(task_id: i64, state: State<'_, AppState>) -> Result<TaskDetail, AppError> {
    let actor = auth::require_authenticated(&state)?;
    task_service::get_task(&state.db_path, &actor, task_id)
}

#[tauri::command]
pub fn list_my_tasks(state: State<'_, AppState>) -> Result<MyTasks, AppError> {
    let actor = auth::require_authenticated(&state)?;
    task_service::list_my_tasks(&state.db_path, &actor)
}

#[tauri::command]
pub fn list_created_tasks(state: State<'_, AppState>) -> Result<Vec<StaffTask>, AppError> {
    let actor = auth::require_authenticated(&state)?;
    task_service::list_created_tasks(&state.db_path, &actor)
}

#[tauri::command]
pub fn list_all_tasks(
    filter: Option<TaskFilter>,
    state: State<'_, AppState>,
) -> Result<Vec<StaffTask>, AppError> {
    let actor = auth::require_any(&state, &auth::ADMIN_ONLY)?;
    task_service::list_all_tasks(&state.db_path, &actor, filter.unwrap_or_default())
}
