//! Staff group chat over the LAN. Every read and write checks membership
//! (`chat_repo::MEMBER`); edits are the sender's within 15 minutes, deletes
//! the sender's within 1 minute (triggers enforce both again). A new message
//! is pushed as an SSE `chat_message` event to the other members only — never
//! a `notification_queue` row, so chat never touches the bell, push wake or
//! the call ringer.

use std::path::Path;

use crate::db::{self, repositories::chat_repo};
use crate::errors::AppError;
use crate::models::chat::{ChatMessage, ChatPage, ChatUnread};
use crate::models::user::SessionUser;
use crate::services::events::{AppEvent, EventBus};

mod groups;
#[cfg(test)]
mod tests;

pub use groups::{add_member, create_custom_group, list_members, list_my_groups, remove_member, user_options};

pub const MAX_BODY_CHARS: usize = 4000;
const PREVIEW_CHARS: usize = 80;
pub const DEFAULT_PAGE: i64 = 50;

fn domain(code: &'static str, message: impl Into<String>) -> AppError {
    AppError::Domain { code, message: message.into() }
}

pub(crate) fn require_member(
    connection: &rusqlite::Connection,
    group_id: i64,
    actor: &SessionUser,
) -> Result<chat_repo::groups::GroupRow, AppError> {
    let group = chat_repo::groups::find(connection, group_id)?
        .ok_or_else(|| AppError::NotFound("Chat group not found".into()))?;
    if !chat_repo::groups::is_member(connection, group_id, actor.id)? {
        return Err(domain("CHAT_NOT_MEMBER", "You are not a member of this group"));
    }
    Ok(group)
}

fn clean_body(body: &str) -> Result<String, AppError> {
    let body = body.trim();
    if body.is_empty() {
        return Err(AppError::Validation("Type a message first".into()));
    }
    if body.chars().count() > MAX_BODY_CHARS {
        return Err(AppError::Validation(format!("Messages are at most {MAX_BODY_CHARS} characters")));
    }
    Ok(body.to_owned())
}

pub fn preview(body: &str) -> String {
    let flat = body.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= PREVIEW_CHARS {
        return flat;
    }
    format!("{}…", flat.chars().take(PREVIEW_CHARS - 1).collect::<String>())
}

fn load(connection: &rusqlite::Connection, id: i64) -> Result<ChatMessage, AppError> {
    chat_repo::find(connection, id)?.ok_or_else(|| AppError::NotFound("Message not found".into()))
}

fn others(connection: &rusqlite::Connection, group_id: i64, actor: &SessionUser) -> Vec<i64> {
    match chat_repo::groups::members(connection, group_id) {
        Ok(members) => members.into_iter().map(|m| m.user_id).filter(|id| *id != actor.id).collect(),
        Err(error) => {
            eprintln!("chat group {group_id}: members unreadable: {error}");
            Vec::new()
        }
    }
}

pub fn send_message(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    group_id: i64,
    body: &str,
    reply_to_id: Option<i64>,
) -> Result<ChatMessage, AppError> {
    let body = clean_body(body)?;
    let connection = db::open(db_path)?;
    let group = require_member(&connection, group_id, actor)?;
    if let Some(reply) = reply_to_id {
        let quoted = chat_repo::find(&connection, reply)?;
        if quoted.is_none_or(|message| message.group_id != group_id) {
            return Err(AppError::Validation("You can only reply to a message in this group".into()));
        }
    }
    let id = chat_repo::insert(&connection, group_id, actor.id, &body, reply_to_id)?;
    // The sender has read their own message.
    chat_repo::mark_read(&connection, group_id, actor.id, id)?;
    let message = load(&connection, id)?;
    for user_id in others(&connection, group_id, actor) {
        events.publish(AppEvent::ChatMessage {
            user_id,
            group_id,
            group_name: group.name.clone(),
            message_id: id,
            sender_name: actor.full_name.clone(),
            body_preview: preview(&body),
        });
    }
    Ok(message)
}

fn own_message(connection: &rusqlite::Connection, actor: &SessionUser, id: i64) -> Result<ChatMessage, AppError> {
    let message = load(connection, id)?;
    require_member(connection, message.group_id, actor)?;
    if message.sender_id != actor.id {
        return Err(domain("CHAT_NOT_SENDER", "Only the sender can change this message"));
    }
    if message.deleted_at.is_some() {
        return Err(domain("CHAT_MESSAGE_DELETED", "This message was deleted"));
    }
    Ok(message)
}

fn announce_update(connection: &rusqlite::Connection, events: &EventBus, actor: &SessionUser, message: &ChatMessage) {
    for user_id in others(connection, message.group_id, actor) {
        events.publish(AppEvent::ChatUpdate { user_id, group_id: message.group_id, message_id: message.id });
    }
}

pub fn edit_message(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    message_id: i64,
    body: &str,
) -> Result<ChatMessage, AppError> {
    let body = clean_body(body)?;
    let connection = db::open(db_path)?;
    let before = own_message(&connection, actor, message_id)?;
    if before.body == body {
        return Ok(before);
    }
    if !chat_repo::edit(&connection, message_id, actor.id, &body)? {
        return Err(domain("CHAT_EDIT_WINDOW", "Messages can only be edited within 15 minutes of sending"));
    }
    let message = load(&connection, message_id)?;
    announce_update(&connection, events, actor, &message);
    Ok(message)
}

pub fn delete_message(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    message_id: i64,
) -> Result<ChatMessage, AppError> {
    let connection = db::open(db_path)?;
    own_message(&connection, actor, message_id)?;
    if !chat_repo::soft_delete(&connection, message_id, actor.id)? {
        return Err(domain("CHAT_DELETE_WINDOW", "Messages can only be deleted within 1 minute of sending"));
    }
    let message = load(&connection, message_id)?;
    announce_update(&connection, events, actor, &message);
    Ok(message)
}

pub fn list_messages(
    db_path: &Path,
    actor: &SessionUser,
    group_id: i64,
    before_id: Option<i64>,
    limit: Option<i64>,
) -> Result<ChatPage, AppError> {
    let connection = db::open(db_path)?;
    require_member(&connection, group_id, actor)?;
    let limit = limit.unwrap_or(DEFAULT_PAGE).clamp(1, 200);
    let (messages, has_more) = chat_repo::page(&connection, group_id, before_id, limit)?;
    Ok(ChatPage { messages, has_more })
}

pub fn mark_read(db_path: &Path, actor: &SessionUser, group_id: i64, message_id: i64) -> Result<(), AppError> {
    let connection = db::open(db_path)?;
    require_member(&connection, group_id, actor)?;
    let message = load(&connection, message_id)?;
    if message.group_id != group_id {
        return Err(AppError::Validation("That message is not in this group".into()));
    }
    chat_repo::mark_read(&connection, group_id, actor.id, message_id)
}

pub fn unread_counts(db_path: &Path, actor: &SessionUser) -> Result<Vec<ChatUnread>, AppError> {
    chat_repo::unread_counts(&db::open(db_path)?, actor.id)
}
