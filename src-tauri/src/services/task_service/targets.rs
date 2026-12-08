//! Resolving a task's target to the users who are offered it, and the create
//! dialog's pick lists.

use std::path::Path;

use rusqlite::Connection;

use crate::db::{self, repositories::{task_repo, user_repo}};
use crate::errors::AppError;
use crate::models::task::{TaskTargetOptions, TaskTargetUser};
use crate::models::user::{Role, SessionUser, User};

use super::TASK_TARGET_ROLES;

pub fn active_user(connection: &Connection, user_id: i64) -> Result<User, AppError> {
    user_repo::find_by_id(connection, user_id)?
        .filter(|user| user.active)
        .ok_or_else(|| AppError::NotFound("Staff member not found or inactive".into()))
}

pub fn valid_role(role: &str) -> Result<&str, AppError> {
    TASK_TARGET_ROLES.iter().copied().find(|known| *known == role).ok_or_else(|| {
        AppError::Validation(format!(
            "Cannot target '{role}': use {}",
            TASK_TARGET_ROLES.join(", ")
        ))
    })
}

/// Everyone a task with this target reaches now, never its creator.
pub fn recipients(
    connection: &Connection,
    creator_id: i64,
    target_type: &str,
    target_user_id: Option<i64>,
    target_role: Option<&str>,
    target_group_id: Option<i64>,
) -> Result<Vec<i64>, AppError> {
    let users = user_repo::list(connection)?;
    let active = users.iter().filter(|user| user.active && user.id != creator_id);
    let of_role = |role: &str| -> Vec<i64> {
        active.clone().filter(|user| user.role.as_str() == role).map(|user| user.id).collect()
    };
    let ids: Vec<i64> = match target_type {
        "user" => {
            let id = target_user_id.ok_or_else(|| AppError::Validation("Pick a person".into()))?;
            if id == creator_id {
                return Err(AppError::Validation("You cannot send a task to yourself".into()));
            }
            vec![active_user(connection, id)?.id]
        }
        "role" => of_role(valid_role(target_role.unwrap_or_default())?),
        "group" => {
            let id = target_group_id.ok_or_else(|| AppError::Validation("Pick a group".into()))?;
            match task_repo::group_kind(connection, id)? {
                None => return Err(AppError::NotFound("Group not found".into())),
                Some((kind, Some(role))) if kind == "role" => of_role(&role),
                Some(_) => {
                    let members = task_repo::group_members(connection, id)?;
                    active.clone().filter(|user| members.contains(&user.id)).map(|user| user.id).collect()
                }
            }
        }
        "broadcast" => active.clone().filter(|user| user.role != Role::Admin).map(|user| user.id).collect(),
        other => {
            return Err(AppError::Validation(format!(
                "Unknown target '{other}': use user, role, group or broadcast"
            )))
        }
    };
    if ids.is_empty() {
        return Err(AppError::Domain {
            code: "NO_TASK_RECIPIENTS",
            message: "No active staff would receive this task".into(),
        });
    }
    Ok(ids)
}

pub fn target_options(db_path: &Path, actor: &SessionUser) -> Result<TaskTargetOptions, AppError> {
    let connection = db::open(db_path)?;
    let mut users: Vec<TaskTargetUser> = user_repo::list(&connection)?
        .into_iter()
        .filter(|user| user.active && user.id != actor.id)
        .map(|user| TaskTargetUser {
            id: user.id,
            full_name: user.full_name,
            role: user.role.as_str().to_owned(),
            role_label: user.role_label,
        })
        .collect();
    users.sort_by_key(|user| user.full_name.to_lowercase());
    Ok(TaskTargetOptions {
        users,
        roles: TASK_TARGET_ROLES.to_vec(),
        groups: task_repo::groups(&connection)?,
        beds: task_repo::bed_options(&connection)?,
        visits: task_repo::visit_options(&connection)?,
    })
}
