//! Chat groups: my groups, members, creating groups, adding and removing
//! members. Anyone may create a custom group (and manages it); only admins
//! create role or ward groups. Role groups have no member rows to edit.

use std::path::Path;

use rusqlite::Connection;

use crate::db::{self, repositories::{chat_repo::groups, user_repo}};
use crate::errors::AppError;
use crate::models::chat::{ChatGroup, ChatMember, ChatUserOption, CreateChatGroupInput};
use crate::models::user::{Role, SessionUser};

use super::{domain, require_member};

const ROLE_PROFILES: [&str; 8] = ["admin", "reception", "doctor", "lab", "pharmacy", "accountant", "nurse", "cleaner"];

fn is_admin(actor: &SessionUser) -> bool {
    actor.role == Role::Admin
}

fn can_manage(actor: &SessionUser, group_type: &str, created_by: Option<i64>) -> bool {
    group_type != "role" && (is_admin(actor) || created_by == Some(actor.id))
}

pub fn list_my_groups(db_path: &Path, actor: &SessionUser) -> Result<Vec<ChatGroup>, AppError> {
    let mut list = groups::for_user(&db::open(db_path)?, actor.id)?;
    for group in &mut list {
        group.can_manage = can_manage(actor, &group.group_type, group.created_by);
    }
    Ok(list)
}

pub fn list_members(db_path: &Path, actor: &SessionUser, group_id: i64) -> Result<Vec<ChatMember>, AppError> {
    let connection = db::open(db_path)?;
    if !is_admin(actor) {
        require_member(&connection, group_id, actor)?;
    }
    groups::members(&connection, group_id)
}

pub fn user_options(db_path: &Path) -> Result<Vec<ChatUserOption>, AppError> {
    groups::user_options(&db::open(db_path)?)
}

fn active_user(connection: &Connection, user_id: i64) -> Result<(), AppError> {
    user_repo::find_by_id(connection, user_id)?
        .filter(|user| user.active)
        .map(|_| ())
        .ok_or_else(|| AppError::NotFound(format!("Staff login #{user_id} not found or inactive")))
}

pub fn create_custom_group(
    db_path: &Path,
    actor: &SessionUser,
    input: CreateChatGroupInput,
) -> Result<ChatGroup, AppError> {
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > 60 {
        return Err(AppError::Validation("Group name must be 1–60 characters".into()));
    }
    let group_type = input.group_type.as_deref().unwrap_or("custom");
    if group_type != "custom" && !is_admin(actor) {
        return Err(domain("FORBIDDEN", "Only admins create role or ward groups"));
    }
    let mut connection = db::open(db_path)?;
    let (role, ward_id) = match group_type {
        "custom" => (None, None),
        "role" => {
            let role = input.role.as_deref().unwrap_or_default();
            if !ROLE_PROFILES.contains(&role) {
                return Err(AppError::Validation("Pick the role this group follows".into()));
            }
            (Some(role), None)
        }
        "ward" => {
            let ward = input.ward_id.ok_or_else(|| AppError::Validation("Pick a ward".into()))?;
            let known: bool = connection.query_row("SELECT EXISTS(SELECT 1 FROM wards WHERE id = ?1)", [ward], |r| r.get(0))?;
            if !known {
                return Err(AppError::NotFound("Ward not found".into()));
            }
            (None, Some(ward))
        }
        other => return Err(AppError::Validation(format!("Unknown group type '{other}': use custom, role or ward"))),
    };
    if groups::name_taken(&connection, name)? {
        return Err(domain("CHAT_GROUP_NAME_TAKEN", format!("A group named '{name}' already exists")));
    }
    let description = input.description.as_deref().map(str::trim).filter(|text| !text.is_empty());
    let transaction = connection.transaction()?;
    let id = groups::insert(&transaction, name, description, group_type, role, ward_id, actor.id)?;
    if group_type != "role" {
        let mut members = input.member_ids.clone();
        members.push(actor.id);
        members.sort_unstable();
        members.dedup();
        for user_id in members {
            active_user(&transaction, user_id)?;
            groups::add_member(&transaction, id, user_id)?;
        }
    }
    transaction.commit()?;
    let mine = list_my_groups(db_path, actor)?;
    mine.into_iter().find(|group| group.id == id).ok_or_else(|| AppError::NotFound("Group not found".into()))
}

fn managed(connection: &Connection, group_id: i64) -> Result<groups::GroupRow, AppError> {
    let group = groups::find(connection, group_id)?.ok_or_else(|| AppError::NotFound("Chat group not found".into()))?;
    if group.group_type == "role" {
        return Err(domain("CHAT_ROLE_GROUP", "Role group members follow the role; change the login's role instead"));
    }
    Ok(group)
}

pub fn add_member(db_path: &Path, actor: &SessionUser, group_id: i64, user_id: i64) -> Result<Vec<ChatMember>, AppError> {
    let connection = db::open(db_path)?;
    let group = managed(&connection, group_id)?;
    if !can_manage(actor, &group.group_type, group.created_by) {
        return Err(domain("FORBIDDEN", "Only an admin or the group's creator adds members"));
    }
    active_user(&connection, user_id)?;
    groups::add_member(&connection, group.id, user_id)?;
    groups::members(&connection, group.id)
}

/// The creator or an admin removes anyone; any member may leave.
pub fn remove_member(db_path: &Path, actor: &SessionUser, group_id: i64, user_id: i64) -> Result<Vec<ChatMember>, AppError> {
    let connection = db::open(db_path)?;
    let group = managed(&connection, group_id)?;
    if user_id != actor.id && !can_manage(actor, &group.group_type, group.created_by) {
        return Err(domain("FORBIDDEN", "Only an admin or the group's creator removes members"));
    }
    if !groups::remove_member(&connection, group.id, user_id)? {
        return Err(AppError::NotFound("That person is not in this group".into()));
    }
    groups::members(&connection, group.id)
}
