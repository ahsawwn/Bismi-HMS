use tauri::State;

use crate::auth;
use crate::db::AppState;
use crate::errors::AppError;
use crate::models::chat::{
    ChatGroup, ChatMember, ChatMessage, ChatPage, ChatUnread, ChatUserOption, CreateChatGroupInput,
};
use crate::services::chat_service;

// Chat is for every signed-in role; membership is checked in chat_service.

#[tauri::command]
pub fn list_chat_groups(state: State<'_, AppState>) -> Result<Vec<ChatGroup>, AppError> {
    let actor = auth::require_authenticated(&state)?;
    chat_service::list_my_groups(&state.db_path, &actor)
}

#[tauri::command]
pub fn list_chat_messages(
    group_id: i64,
    before_id: Option<i64>,
    limit: Option<i64>,
    state: State<'_, AppState>,
) -> Result<ChatPage, AppError> {
    let actor = auth::require_authenticated(&state)?;
    chat_service::list_messages(&state.db_path, &actor, group_id, before_id, limit)
}

#[tauri::command]
pub fn send_chat_message(
    group_id: i64,
    body: String,
    reply_to_id: Option<i64>,
    state: State<'_, AppState>,
) -> Result<ChatMessage, AppError> {
    let actor = auth::require_authenticated(&state)?;
    chat_service::send_message(&state.db_path, &state.events, &actor, group_id, &body, reply_to_id)
}

#[tauri::command]
pub fn edit_chat_message(message_id: i64, body: String, state: State<'_, AppState>) -> Result<ChatMessage, AppError> {
    let actor = auth::require_authenticated(&state)?;
    chat_service::edit_message(&state.db_path, &state.events, &actor, message_id, &body)
}

#[tauri::command]
pub fn delete_chat_message(message_id: i64, state: State<'_, AppState>) -> Result<ChatMessage, AppError> {
    let actor = auth::require_authenticated(&state)?;
    chat_service::delete_message(&state.db_path, &state.events, &actor, message_id)
}

#[tauri::command]
pub fn mark_chat_read(group_id: i64, message_id: i64, state: State<'_, AppState>) -> Result<(), AppError> {
    let actor = auth::require_authenticated(&state)?;
    chat_service::mark_read(&state.db_path, &actor, group_id, message_id)
}

#[tauri::command]
pub fn chat_unread_counts(state: State<'_, AppState>) -> Result<Vec<ChatUnread>, AppError> {
    let actor = auth::require_authenticated(&state)?;
    chat_service::unread_counts(&state.db_path, &actor)
}

#[tauri::command]
pub fn list_chat_members(group_id: i64, state: State<'_, AppState>) -> Result<Vec<ChatMember>, AppError> {
    let actor = auth::require_authenticated(&state)?;
    chat_service::list_members(&state.db_path, &actor, group_id)
}

#[tauri::command]
pub fn list_chat_users(state: State<'_, AppState>) -> Result<Vec<ChatUserOption>, AppError> {
    auth::require_authenticated(&state)?;
    chat_service::user_options(&state.db_path)
}

#[tauri::command]
pub fn create_chat_group(input: CreateChatGroupInput, state: State<'_, AppState>) -> Result<ChatGroup, AppError> {
    let actor = auth::require_authenticated(&state)?;
    chat_service::create_custom_group(&state.db_path, &actor, input)
}

#[tauri::command]
pub fn add_chat_member(group_id: i64, user_id: i64, state: State<'_, AppState>) -> Result<Vec<ChatMember>, AppError> {
    let actor = auth::require_authenticated(&state)?;
    chat_service::add_member(&state.db_path, &actor, group_id, user_id)
}

#[tauri::command]
pub fn remove_chat_member(group_id: i64, user_id: i64, state: State<'_, AppState>) -> Result<Vec<ChatMember>, AppError> {
    let actor = auth::require_authenticated(&state)?;
    chat_service::remove_member(&state.db_path, &actor, group_id, user_id)
}
