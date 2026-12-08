//! Staff tasks: sent to one user, every active user of a role, a group, or
//! everyone; the first eligible person to accept wins. `accept_task` is one
//! conditional UPDATE (`task_repo::accept`) — never SELECT-then-UPDATE.
//! Notifications go through `enqueue_and_broadcast` after the commit and only
//! log failures, so a client never retries a write that already happened.

use std::path::Path;

use crate::db::{self, repositories::task_repo};
use crate::errors::AppError;
use crate::models::task::{MyTasks, StaffTask, TaskDetail, TaskFilter};
use crate::models::user::{Role, SessionUser};
use crate::services::events::EventBus;

mod create;
mod notify;
mod targets;
pub mod worker;

pub use create::create_task;
pub use targets::target_options;

/// Roles a task may target by `target_type = 'role'` (and role groups).
pub const TASK_TARGET_ROLES: [&str; 4] = ["nurse", "cleaner", "lab", "reception"];

fn domain(code: &'static str, message: impl Into<String>) -> AppError {
    AppError::Domain { code, message: message.into() }
}

fn is_admin(actor: &SessionUser) -> bool {
    actor.role == Role::Admin
}

fn eligibility(actor: &SessionUser) -> task_repo::Eligibility<'_> {
    task_repo::Eligibility { user_id: actor.id, role: actor.role.as_str(), is_admin: is_admin(actor) }
}

fn load(connection: &rusqlite::Connection, task_id: i64) -> Result<StaffTask, AppError> {
    task_repo::find(connection, task_id)?.ok_or_else(|| AppError::NotFound("Task not found".into()))
}

pub fn accept_task(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    task_id: i64,
) -> Result<StaffTask, AppError> {
    let connection = db::open(db_path)?;
    if !task_repo::accept(&connection, task_id, &eligibility(actor))? {
        // Lost (or never eligible): explain from the row as it is now.
        let task = load(&connection, task_id)?;
        return Err(match task.status.as_str() {
            "assigned" | "in_progress" | "completed" => domain(
                "TASK_ALREADY_TAKEN",
                format!(
                    "Task already taken by {}",
                    task.assigned_to_name.as_deref().unwrap_or("someone else")
                ),
            ),
            "open" if task.expires_at.is_none() || !worker::is_past(task.expires_at.as_deref()) => {
                domain("TASK_NOT_YOURS", "This task was not sent to you")
            }
            _ => domain("TASK_NOT_ACTIVE", "This task is no longer open"),
        });
    }
    task_repo::log_event(&connection, task_id, "accepted", actor.id, None)?;
    let task = load(&connection, task_id)?;
    notify::taken(db_path, events, &task, actor);
    Ok(task)
}

pub fn start_task(db_path: &Path, actor: &SessionUser, task_id: i64) -> Result<StaffTask, AppError> {
    let connection = db::open(db_path)?;
    if !task_repo::start(&connection, task_id, actor.id)? {
        return Err(refusal(&load(&connection, task_id)?, actor, "assigned"));
    }
    task_repo::log_event(&connection, task_id, "started", actor.id, None)?;
    load(&connection, task_id)
}

pub fn complete_task(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    task_id: i64,
    notes: Option<String>,
) -> Result<StaffTask, AppError> {
    let notes = notes.map(|text| text.trim().to_owned()).filter(|text| !text.is_empty());
    if notes.as_ref().is_some_and(|text| text.chars().count() > 1000) {
        return Err(AppError::Validation("Notes must be at most 1000 characters".into()));
    }
    let connection = db::open(db_path)?;
    if !task_repo::complete(&connection, task_id, actor.id, notes.as_deref())? {
        return Err(refusal(&load(&connection, task_id)?, actor, "assigned or in progress"));
    }
    task_repo::log_event(&connection, task_id, "completed", actor.id, notes.as_deref())?;
    let task = load(&connection, task_id)?;
    notify::completed(db_path, events, &task, actor);
    Ok(task)
}

fn refusal(task: &StaffTask, actor: &SessionUser, wanted: &str) -> AppError {
    if task.assigned_to_user_id != Some(actor.id) {
        domain("TASK_NOT_YOURS", "Only the person who accepted this task can do that")
    } else {
        domain("TASK_NOT_ACTIVE", format!("The task must be {wanted} (it is {})", task.status))
    }
}

pub fn cancel_task(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    task_id: i64,
    reason: &str,
) -> Result<StaffTask, AppError> {
    let reason = reason.trim();
    if reason.is_empty() {
        return Err(AppError::Validation("A reason is required to cancel a task".into()));
    }
    let connection = db::open(db_path)?;
    let before = load(&connection, task_id)?;
    if before.created_by != actor.id && !is_admin(actor) {
        return Err(domain("FORBIDDEN", "Only the creator or an admin can cancel this task"));
    }
    if !task_repo::cancel(&connection, task_id)? {
        return Err(domain("TASK_NOT_ACTIVE", "This task is already finished"));
    }
    task_repo::log_event(&connection, task_id, "cancelled", actor.id, Some(reason))?;
    let task = load(&connection, task_id)?;
    notify::cancelled(db_path, events, &before, actor, reason);
    Ok(task)
}

pub fn reassign_task(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    task_id: i64,
    new_user_id: i64,
) -> Result<StaffTask, AppError> {
    if !is_admin(actor) {
        return Err(domain("FORBIDDEN", "Only an admin can reassign a task"));
    }
    let connection = db::open(db_path)?;
    targets::active_user(&connection, new_user_id)?;
    let before = load(&connection, task_id)?;
    if before.assigned_to_user_id == Some(new_user_id) {
        return Err(AppError::Validation("The task is already assigned to that person".into()));
    }
    if !task_repo::reassign(&connection, task_id, new_user_id)? {
        return Err(domain("TASK_NOT_ACTIVE", "This task is already finished"));
    }
    let note = before.assigned_to_name.as_deref().map(|name| format!("from {name}"));
    task_repo::log_event(&connection, task_id, "reassigned", actor.id, note.as_deref())?;
    task_repo::add_recipients(&connection, task_id, &[new_user_id])?;
    let task = load(&connection, task_id)?;
    notify::reassigned(db_path, events, &before, &task, actor);
    Ok(task)
}

pub fn get_task(db_path: &Path, actor: &SessionUser, task_id: i64) -> Result<TaskDetail, AppError> {
    let connection = db::open(db_path)?;
    let task = load(&connection, task_id)?;
    let involved = is_admin(actor)
        || task.created_by == actor.id
        || task.assigned_to_user_id == Some(actor.id)
        || task_repo::recipients(&connection, task_id)?.contains(&actor.id);
    if !involved {
        return Err(domain("FORBIDDEN", "This task was not sent to you"));
    }
    let events = task_repo::events(&connection, task_id)?;
    Ok(TaskDetail { task, events })
}

pub fn list_my_tasks(db_path: &Path, actor: &SessionUser) -> Result<MyTasks, AppError> {
    let connection = db::open(db_path)?;
    Ok(MyTasks {
        open: task_repo::eligible_open(&connection, &eligibility(actor), None)?,
        mine: task_repo::assigned_to(&connection, actor.id)?,
        created: task_repo::created_by(&connection, actor.id, 100)?,
    })
}

pub fn list_created_tasks(db_path: &Path, actor: &SessionUser) -> Result<Vec<StaffTask>, AppError> {
    task_repo::created_by(&db::open(db_path)?, actor.id, 200)
}

pub fn list_all_tasks(db_path: &Path, actor: &SessionUser, filter: TaskFilter) -> Result<Vec<StaffTask>, AppError> {
    if !is_admin(actor) {
        return Err(domain("FORBIDDEN", "Only an admin can list every task"));
    }
    let status = filter.status.as_deref().filter(|value| !value.is_empty() && *value != "all");
    let role = filter.target_role.as_deref().filter(|value| !value.is_empty() && *value != "all");
    let limit = filter.limit.unwrap_or(300).clamp(1, 1000);
    task_repo::all(&db::open(db_path)?, status, role, limit)
}

#[cfg(test)]
#[path = "task_service/tests.rs"]
mod tests;
