//! Task notifications. All go through `enqueue_and_broadcast`; failures are
//! logged, never returned (the task write is already committed).

use std::path::Path;

use crate::db::{self, repositories::task_repo};
use crate::models::notification::NewNotification;
use crate::models::task::StaffTask;
use crate::models::user::SessionUser;
use crate::services::events::EventBus;
use crate::services::notification_worker::enqueue_and_broadcast;

pub const TASK_BROADCAST_KIND: &str = "task_broadcast";
/// Rings full screen on phones and fires push wake, like `staff_call_urgent`.
pub const TASK_URGENT_KIND: &str = "task_urgent";
pub const TASK_TAKEN_KIND: &str = "task_taken";
pub const TASK_UPDATE_KIND: &str = "task_update";

fn priority_label(priority: &str) -> &'static str {
    match priority {
        "urgent" => "Urgent",
        "low" => "Low",
        _ => "Normal",
    }
}

/// "Bed 12 · Ward A", "Patient: Fatima" — where the task happens.
pub fn context(task: &StaffTask) -> Option<String> {
    let bed = match (&task.ward_name, &task.bed_number) {
        (Some(ward), Some(bed)) => Some(format!("Bed {bed} · {ward}")),
        _ => None,
    };
    let patient = task.patient_name.as_ref().map(|name| format!("Patient: {name}"));
    match (bed, patient) {
        (Some(bed), Some(patient)) => Some(format!("{bed} · {patient}")),
        (one, other) => one.or(other),
    }
}

fn payload(task: &StaffTask) -> serde_json::Value {
    serde_json::json!({
        "taskId": task.id,
        "priority": task.priority,
        "bedId": task.target_bed_id,
        "wardId": task.ward_id,
        "visitId": task.target_visit_id,
    })
}

#[allow(clippy::too_many_arguments)]
fn send(db_path: &Path, events: &EventBus, sender: i64, user_id: i64, kind: &str, title: String, body: String, task: &StaffTask) {
    let result = enqueue_and_broadcast(
        db_path,
        events,
        NewNotification {
            user_id,
            sender_user_id: Some(sender),
            kind: kind.into(),
            title,
            body,
            payload: payload(task),
            scheduled_for: None,
        },
    );
    if let Err(error) = result {
        eprintln!("task {}: notification to user {user_id} failed: {error}", task.id);
    }
}

fn offer_kind(task: &StaffTask) -> &'static str {
    if task.priority == "urgent" { TASK_URGENT_KIND } else { TASK_BROADCAST_KIND }
}

fn offer_body(task: &StaffTask) -> String {
    let parts: Vec<String> = [task.description.clone(), context(task)].into_iter().flatten().collect();
    if parts.is_empty() { format!("From {}", task.created_by_name) } else { parts.join(" — ") }
}

pub fn offered(db_path: &Path, events: &EventBus, task: &StaffTask, actor: &SessionUser, recipients: &[i64]) {
    let title = format!("[{}] {}", priority_label(&task.priority), task.title);
    for user in recipients {
        send(db_path, events, actor.id, *user, offer_kind(task), title.clone(), offer_body(task), task);
    }
}

/// Everyone else who was offered the task no longer needs to act.
pub fn taken(db_path: &Path, events: &EventBus, task: &StaffTask, winner: &SessionUser) {
    let recipients = match db::open(db_path).and_then(|c| task_repo::recipients(&c, task.id)) {
        Ok(ids) => ids,
        Err(error) => return eprintln!("task {}: recipients unreadable: {error}", task.id),
    };
    let title = format!("Task taken by {}", winner.full_name);
    for user in recipients.into_iter().filter(|user| *user != winner.id) {
        send(db_path, events, winner.id, user, TASK_TAKEN_KIND, title.clone(), task.title.clone(), task);
    }
    if task.created_by != winner.id {
        let title = format!("{} accepted your task", winner.full_name);
        send(db_path, events, winner.id, task.created_by, TASK_UPDATE_KIND, title, task.title.clone(), task);
    }
}

pub fn completed(db_path: &Path, events: &EventBus, task: &StaffTask, actor: &SessionUser) {
    if task.created_by == actor.id {
        return;
    }
    let title = format!("Task completed by {}", actor.full_name);
    let body = match &task.completed_notes {
        Some(notes) => format!("{} — {notes}", task.title),
        None => task.title.clone(),
    };
    send(db_path, events, actor.id, task.created_by, TASK_UPDATE_KIND, title, body, task);
}

/// The assignee, or everyone offered an open task, hears it was cancelled.
pub fn cancelled(db_path: &Path, events: &EventBus, before: &StaffTask, actor: &SessionUser, reason: &str) {
    let users: Vec<i64> = match before.assigned_to_user_id {
        Some(user) => vec![user],
        None => db::open(db_path).and_then(|c| task_repo::recipients(&c, before.id)).unwrap_or_default(),
    };
    let title = format!("Task cancelled: {}", before.title);
    for user in users.into_iter().filter(|user| *user != actor.id) {
        send(db_path, events, actor.id, user, TASK_TAKEN_KIND, title.clone(), reason.to_owned(), before);
    }
}

pub fn reassigned(db_path: &Path, events: &EventBus, before: &StaffTask, after: &StaffTask, actor: &SessionUser) {
    if let Some(old) = before.assigned_to_user_id {
        let title = format!("You were unassigned: {}", before.title);
        let body = format!("Reassigned by {}", actor.full_name);
        send(db_path, events, actor.id, old, TASK_TAKEN_KIND, title, body, after);
    }
    if let Some(new) = after.assigned_to_user_id {
        let title = format!("[{}] Assigned to you: {}", priority_label(&after.priority), after.title);
        send(db_path, events, actor.id, new, offer_kind(after), title, offer_body(after), after);
    }
}

pub fn expired(db_path: &Path, events: &EventBus, task: &StaffTask) {
    let title = format!("Task expired: {}", task.title);
    let body = "Nobody accepted it before it expired".to_owned();
    send(db_path, events, task.created_by, task.created_by, TASK_UPDATE_KIND, title, body, task);
}
