//! Staff task SQL. `accept` is the only way a task leaves `open` for a person,
//! and it is one conditional UPDATE: whoever's statement runs first wins.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::task::{StaffTask, TaskEvent};

#[path = "task_repo/lists.rs"]
mod lists;
#[path = "task_repo/targets.rs"]
mod targets;
pub use lists::{all, assigned_to, bed_options, created_by, eligible_open, groups, visit_options, Eligibility};
pub use targets::{add_recipients, exists, group_kind, group_members, recipients};

pub struct NewTask<'a> {
    pub title: &'a str,
    pub description: Option<&'a str>,
    pub priority: &'a str,
    pub target_type: &'a str,
    pub target_user_id: Option<i64>,
    pub target_role: Option<&'a str>,
    pub target_group_id: Option<i64>,
    pub target_visit_id: Option<i64>,
    pub target_bed_id: Option<i64>,
    pub created_by: i64,
    pub expires_in_minutes: Option<i64>,
}

pub(super) const SELECT: &str = "SELECT t.id, t.title, t.description, t.priority, t.target_type,
       t.target_user_id, tu.display_name, t.target_role, t.target_group_id, g.name,
       t.target_visit_id, v.patient_name, t.target_bed_id, b.bed_number, w.id, w.name,
       t.status, t.assigned_to_user_id, au.display_name, t.accepted_at, t.started_at,
       t.completed_at, t.completed_notes, t.created_by, cu.display_name, t.expires_at, t.created_at
  FROM staff_tasks t
  JOIN users cu ON cu.id = t.created_by
  LEFT JOIN users tu ON tu.id = t.target_user_id
  LEFT JOIN users au ON au.id = t.assigned_to_user_id
  LEFT JOIN staff_groups g ON g.id = t.target_group_id
  LEFT JOIN visits v ON v.id = t.target_visit_id
  LEFT JOIN beds b ON b.id = t.target_bed_id
  LEFT JOIN wards w ON w.id = b.ward_id";

pub(super) fn map(row: &Row<'_>) -> rusqlite::Result<StaffTask> {
    Ok(StaffTask {
        id: row.get(0)?,
        title: row.get(1)?,
        description: row.get(2)?,
        priority: row.get(3)?,
        target_type: row.get(4)?,
        target_user_id: row.get(5)?,
        target_user_name: row.get(6)?,
        target_role: row.get(7)?,
        target_group_id: row.get(8)?,
        target_group_name: row.get(9)?,
        target_visit_id: row.get(10)?,
        patient_name: row.get(11)?,
        target_bed_id: row.get(12)?,
        bed_number: row.get(13)?,
        ward_id: row.get(14)?,
        ward_name: row.get(15)?,
        status: row.get(16)?,
        assigned_to_user_id: row.get(17)?,
        assigned_to_name: row.get(18)?,
        accepted_at: row.get(19)?,
        started_at: row.get(20)?,
        completed_at: row.get(21)?,
        completed_notes: row.get(22)?,
        created_by: row.get(23)?,
        created_by_name: row.get(24)?,
        expires_at: row.get(25)?,
        created_at: row.get(26)?,
    })
}

pub fn insert(connection: &Connection, task: &NewTask<'_>) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO staff_tasks (title, description, priority, target_type, target_user_id,
            target_role, target_group_id, target_visit_id, target_bed_id, created_by, expires_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10,
            CASE WHEN ?11 IS NULL THEN NULL ELSE datetime('now', '+' || ?11 || ' minutes') END)",
        params![
            task.title,
            task.description,
            task.priority,
            task.target_type,
            task.target_user_id,
            task.target_role,
            task.target_group_id,
            task.target_visit_id,
            task.target_bed_id,
            task.created_by,
            task.expires_in_minutes,
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

pub fn find(connection: &Connection, id: i64) -> Result<Option<StaffTask>, AppError> {
    Ok(connection
        .query_row(&format!("{SELECT} WHERE t.id = ?1"), params![id], map)
        .optional()?)
}

/// THE race-safe accept: one UPDATE guarded by `status = 'open'`, unexpired,
/// and the eligibility rule, all in the same statement. Returns whether this
/// caller won. Never SELECT-then-UPDATE.
pub fn accept(connection: &Connection, task_id: i64, who: &Eligibility<'_>) -> Result<bool, AppError> {
    let affected = connection.execute(
        &format!(
            "UPDATE staff_tasks
                SET status = 'assigned', assigned_to_user_id = ?1, accepted_at = datetime('now')
              WHERE id = ?4 AND status = 'open'
                AND id IN (SELECT t.id FROM staff_tasks t WHERE t.id = ?4 AND {})",
            lists::ELIGIBLE
        ),
        params![who.user_id, who.role, who.is_admin as i64, task_id],
    )?;
    Ok(affected == 1)
}

/// assigned → in_progress, only by the assignee (compare-and-set).
pub fn start(connection: &Connection, task_id: i64, user_id: i64) -> Result<bool, AppError> {
    let affected = connection.execute(
        "UPDATE staff_tasks SET status = 'in_progress', started_at = datetime('now')
          WHERE id = ?1 AND status = 'assigned' AND assigned_to_user_id = ?2",
        params![task_id, user_id],
    )?;
    Ok(affected == 1)
}

/// assigned/in_progress → completed, only by the assignee.
pub fn complete(
    connection: &Connection,
    task_id: i64,
    user_id: i64,
    notes: Option<&str>,
) -> Result<bool, AppError> {
    let affected = connection.execute(
        "UPDATE staff_tasks
            SET status = 'completed', completed_at = datetime('now'), completed_notes = ?3,
                started_at = COALESCE(started_at, datetime('now'))
          WHERE id = ?1 AND status IN ('assigned', 'in_progress') AND assigned_to_user_id = ?2",
        params![task_id, user_id, notes],
    )?;
    Ok(affected == 1)
}

pub fn cancel(connection: &Connection, task_id: i64) -> Result<bool, AppError> {
    let affected = connection.execute(
        "UPDATE staff_tasks SET status = 'cancelled'
          WHERE id = ?1 AND status IN ('open', 'assigned', 'in_progress')",
        params![task_id],
    )?;
    Ok(affected == 1)
}

/// Admin hands an unfinished task to someone else; it restarts as assigned.
pub fn reassign(connection: &Connection, task_id: i64, user_id: i64) -> Result<bool, AppError> {
    let affected = connection.execute(
        "UPDATE staff_tasks
            SET status = 'assigned', assigned_to_user_id = ?2, accepted_at = datetime('now'),
                started_at = NULL
          WHERE id = ?1 AND status IN ('open', 'assigned', 'in_progress')",
        params![task_id, user_id],
    )?;
    Ok(affected == 1)
}

/// Open tasks past their expiry become `expired`; returns their ids.
pub fn expire_overdue(connection: &Connection) -> Result<Vec<i64>, AppError> {
    let mut statement = connection.prepare(
        "UPDATE staff_tasks SET status = 'expired'
          WHERE status = 'open' AND expires_at IS NOT NULL AND expires_at <= datetime('now')
          RETURNING id",
    )?;
    let ids = statement.query_map([], |row| row.get(0))?;
    Ok(ids.collect::<Result<Vec<i64>, _>>()?)
}

pub fn log_event(
    connection: &Connection,
    task_id: i64,
    event_type: &str,
    actor_user_id: i64,
    notes: Option<&str>,
) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO staff_task_events (task_id, event_type, actor_user_id, notes)
         VALUES (?1, ?2, ?3, ?4)",
        params![task_id, event_type, actor_user_id, notes],
    )?;
    Ok(())
}

pub fn events(connection: &Connection, task_id: i64) -> Result<Vec<TaskEvent>, AppError> {
    let mut statement = connection.prepare(
        "SELECT e.id, e.task_id, e.event_type, e.actor_user_id, u.display_name, e.notes, e.created_at
           FROM staff_task_events e JOIN users u ON u.id = e.actor_user_id
          WHERE e.task_id = ?1 ORDER BY e.id",
    )?;
    let rows = statement.query_map(params![task_id], |row| {
        Ok(TaskEvent {
            id: row.get(0)?,
            task_id: row.get(1)?,
            event_type: row.get(2)?,
            actor_user_id: row.get(3)?,
            actor_name: row.get(4)?,
            notes: row.get(5)?,
            created_at: row.get(6)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
