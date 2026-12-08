//! Doctor "Call Staff": one colleague, or every user of a role. Urgent calls
//! use their own kind so phones ring them full screen; normal ones are plain
//! notifications. Everything goes through `enqueue_and_broadcast`.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::db::{
    self,
    repositories::{notification_queue_repo, token_repo, user_repo},
};
use crate::errors::AppError;
use crate::models::notification::{
    AppNotification, CallRoleInput, CallStaffInput, CallTarget, NewNotification, RoleCallSent,
};
use crate::models::user::{Role, SessionUser};
use crate::services::events::EventBus;
use crate::services::notification_worker::enqueue_and_broadcast;

pub const STAFF_CALL_KIND: &str = "staff_call";
pub const STAFF_CALL_URGENT_KIND: &str = "staff_call_urgent";
/// A doctor may call staff at most this many times per window; a role call
/// counts once.
const CALL_LIMIT: i64 = 3;
const CALL_WINDOW_SECONDS: i64 = 60;
const MAX_MESSAGE_LEN: usize = 200;

/// Active colleagues a doctor can page, excluding the caller.
pub fn call_targets(db_path: &Path, actor: &SessionUser) -> Result<Vec<CallTarget>, AppError> {
    let mut targets: Vec<CallTarget> = user_repo::list(&db::open(db_path)?)?
        .into_iter()
        .filter(|user| user.active && user.id != actor.id)
        .map(|user| CallTarget {
            id: user.id,
            full_name: user.full_name,
            role_label: user.role_label,
        })
        .collect();
    targets.sort_by_key(|target| target.full_name.to_lowercase());
    Ok(targets)
}

pub fn call_staff(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    input: CallStaffInput,
) -> Result<AppNotification, AppError> {
    let message = checked_message(&input.message)?;
    if input.target_user_id == actor.id {
        return Err(AppError::Validation("You cannot call yourself".into()));
    }
    let target = user_repo::find_by_id(&db::open(db_path)?, input.target_user_id)?
        .filter(|user| user.active)
        .ok_or_else(|| AppError::NotFound("Staff member not found or inactive".into()))?;
    let call = Call::prepare(db_path, actor, message, input.visit_id, input.urgent, None)?;
    call.send(db_path, events, target.id)
}

/// `reception`, `lab`, `nurse`, `cleaner` and `doctor` reach every active user of that role; `all` (the
/// Emergency preset) reaches everyone. The caller is never included.
pub fn call_role(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    input: CallRoleInput,
) -> Result<RoleCallSent, AppError> {
    let message = checked_message(&input.message)?;
    let role = input.role.trim();
    let wanted = match role {
        "reception" => Some(Role::Reception),
        "lab" => Some(Role::Lab),
        "nurse" => Some(Role::Nurse),
        "cleaner" => Some(Role::Cleaner),
        "doctor" => Some(Role::Doctor),
        "all" => None,
        other => {
            return Err(AppError::Validation(format!(
                "Cannot call '{other}': use reception, lab, nurse, cleaner, doctor or all"
            )))
        }
    };
    let targets: Vec<i64> = user_repo::list(&db::open(db_path)?)?
        .into_iter()
        .filter(|user| user.active && user.id != actor.id)
        .filter(|user| wanted.is_none_or(|wanted| user.role == wanted))
        .map(|user| user.id)
        .collect();
    if targets.is_empty() {
        return Err(AppError::NotFound("No active staff in that group".into()));
    }
    let call = Call::prepare(
        db_path,
        actor,
        message,
        input.visit_id,
        input.urgent,
        Some(role),
    )?;
    for target in &targets {
        call.send(db_path, events, *target)?;
    }
    Ok(RoleCallSent {
        sent: targets.len() as i64,
    })
}

fn checked_message(message: &str) -> Result<&str, AppError> {
    let message = message.trim();
    if message.is_empty() {
        return Err(AppError::Validation("Message is required".into()));
    }
    if message.chars().count() > MAX_MESSAGE_LEN {
        return Err(AppError::Validation(format!(
            "Message must be at most {MAX_MESSAGE_LEN} characters"
        )));
    }
    Ok(message)
}

/// One call, rate-checked once, sent to one or more users.
struct Call {
    actor_id: i64,
    kind: &'static str,
    title: String,
    body: String,
    payload: serde_json::Value,
}

impl Call {
    fn prepare(
        db_path: &Path,
        actor: &SessionUser,
        message: &str,
        visit_id: Option<i64>,
        urgent: bool,
        role: Option<&str>,
    ) -> Result<Self, AppError> {
        let connection = db::open(db_path)?;
        let recent =
            notification_queue_repo::recent_calls(&connection, actor.id, CALL_WINDOW_SECONDS)?;
        if recent >= CALL_LIMIT {
            return Err(AppError::Domain {
                code: "RATE_LIMITED",
                message: "You can call staff 3 times per minute. Please wait a moment.".into(),
            });
        }
        let visit_token = match visit_id {
            Some(id) => token_repo::find_by_visit(&connection, id)?.map(|token| token.token_label),
            None => None,
        };
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or_default();
        Ok(Self {
            actor_id: actor.id,
            kind: if urgent {
                STAFF_CALL_URGENT_KIND
            } else {
                STAFF_CALL_KIND
            },
            title: if urgent {
                format!("URGENT: {} needs help", actor.full_name)
            } else {
                format!("{} is calling you", actor.full_name)
            },
            body: match &visit_token {
                Some(token) => format!("{message} (token {token})"),
                None => message.to_owned(),
            },
            payload: serde_json::json!({
                "fromUserName": actor.full_name,
                "visitToken": visit_token,
                "message": message,
                "urgent": urgent,
                "role": role,
                "callId": format!("{}-{nanos}", actor.id),
            }),
        })
    }

    fn send(
        &self,
        db_path: &Path,
        events: &EventBus,
        user_id: i64,
    ) -> Result<AppNotification, AppError> {
        enqueue_and_broadcast(
            db_path,
            events,
            NewNotification {
                user_id,
                sender_user_id: Some(self.actor_id),
                kind: self.kind.into(),
                title: self.title.clone(),
                body: self.body.clone(),
                payload: self.payload.clone(),
                scheduled_for: None,
            },
        )
    }
}

#[cfg(test)]
#[path = "calls_tests.rs"]
mod tests;
