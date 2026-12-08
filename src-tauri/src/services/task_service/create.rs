//! Creating a task: validate, store with its recipients, then notify them.

use std::path::Path;

use crate::db::{self, repositories::task_repo};
use crate::errors::AppError;
use crate::models::task::{CreateTaskInput, StaffTask};
use crate::models::user::SessionUser;
use crate::services::events::EventBus;

use super::{load, notify, targets};

const MAX_TITLE: usize = 120;
const MAX_DESCRIPTION: usize = 1000;
/// One week.
const MAX_EXPIRY_MINUTES: i64 = 7 * 24 * 60;

pub fn create_task(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    input: CreateTaskInput,
) -> Result<StaffTask, AppError> {
    let title = input.title.trim();
    if title.is_empty() || title.chars().count() > MAX_TITLE {
        return Err(AppError::Validation(format!("Title is required (at most {MAX_TITLE} characters)")));
    }
    let description = input.description.as_deref().map(str::trim).filter(|text| !text.is_empty());
    if description.is_some_and(|text| text.chars().count() > MAX_DESCRIPTION) {
        return Err(AppError::Validation(format!("Description must be at most {MAX_DESCRIPTION} characters")));
    }
    if !matches!(input.priority.as_str(), "low" | "normal" | "urgent") {
        return Err(AppError::Validation("Priority must be low, normal or urgent".into()));
    }
    if let Some(minutes) = input.expires_in_minutes {
        if !(1..=MAX_EXPIRY_MINUTES).contains(&minutes) {
            return Err(AppError::Validation("Expiry must be between 1 minute and 7 days".into()));
        }
    }
    let target_role = input.target_role.as_deref().map(str::trim);
    // Only the field that matches the target type is stored.
    let (user_id, role, group_id) = match input.target_type.as_str() {
        "user" => (input.target_user_id, None, None),
        "role" => (None, target_role, None),
        "group" => (None, None, input.target_group_id),
        _ => (None, None, None),
    };

    let mut connection = db::open(db_path)?;
    let recipients =
        targets::recipients(&connection, actor.id, &input.target_type, user_id, role, group_id)?;
    if let Some(visit) = input.target_visit_id {
        if !task_repo::exists(&connection, "visits", visit)? {
            return Err(AppError::NotFound("Visit not found".into()));
        }
    }
    if let Some(bed) = input.target_bed_id {
        if !task_repo::exists(&connection, "beds", bed)? {
            return Err(AppError::NotFound("Bed not found".into()));
        }
    }

    let transaction = connection.transaction()?;
    let id = task_repo::insert(
        &transaction,
        &task_repo::NewTask {
            title,
            description,
            priority: &input.priority,
            target_type: &input.target_type,
            target_user_id: user_id,
            target_role: role,
            target_group_id: group_id,
            target_visit_id: input.target_visit_id,
            target_bed_id: input.target_bed_id,
            created_by: actor.id,
            expires_in_minutes: input.expires_in_minutes,
        },
    )?;
    task_repo::log_event(&transaction, id, "created", actor.id, None)?;
    task_repo::add_recipients(&transaction, id, &recipients)?;
    let note = format!("sent to {} staff", recipients.len());
    task_repo::log_event(&transaction, id, "broadcast", actor.id, Some(&note))?;
    transaction.commit()?;

    let task = load(&connection, id)?;
    notify::offered(db_path, events, &task, actor, &recipients);
    Ok(task)
}
