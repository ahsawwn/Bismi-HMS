//! Reception asks to print; the lab approves lab reports/packets before release.
//! Prescriptions and invoices are released immediately.

use std::path::Path;

use crate::db;
use crate::db::repositories::{lab_repo, print_request_repo as repo};
use crate::errors::AppError;
use crate::models::print_request::{PrintRequest, RejectPrintRequest, RequestPrint, PRINT_KINDS};
use crate::models::user::{Role, SessionUser};
use crate::services::events::EventBus;
use crate::services::{audit_service, doctor_scope, lab_notifications};

mod ready;

pub use ready::list_ready_prescriptions;

const ENTITY: &str = "print_request";

fn needs_approval(kind: &str) -> bool {
    matches!(kind, "lab_report" | "packet")
}

fn load(conn: &rusqlite::Connection, id: i64) -> Result<PrintRequest, AppError> {
    repo::get(conn, id)?.ok_or_else(|| AppError::NotFound(format!("Print request {id}")))
}

fn audit(
    conn: &rusqlite::Connection,
    event: &str,
    request: &PrintRequest,
    actor: &SessionUser,
) -> Result<(), AppError> {
    let summary = format!(
        "{} for visit {} ({})",
        request.kind, request.visit_id, request.status
    );
    audit_service::record_in(
        conn,
        event,
        ENTITY,
        Some(&request.id.to_string()),
        &summary,
        Some(&actor.username),
    )
}

fn kind_allowed(actor: &SessionUser, kind: &str) -> bool {
    match actor.role {
        Role::Doctor => kind == "prescription",
        Role::Lab => kind == "lab_report",
        _ => true,
    }
}

pub fn request(
    db_path: &Path,
    events: &EventBus,
    input: RequestPrint,
    actor: &SessionUser,
) -> Result<PrintRequest, AppError> {
    if !PRINT_KINDS.contains(&input.kind.as_str()) {
        return Err(AppError::Validation(format!(
            "Unknown print kind: {}",
            input.kind
        )));
    }
    if !kind_allowed(actor, &input.kind) {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: format!("Your role cannot request a {} print", input.kind),
        });
    }
    let mut conn = db::open(db_path)?;
    let tx = conn.transaction()?;
    if !repo::visit_exists(&tx, input.visit_id)? {
        return Err(AppError::NotFound(format!("Visit {}", input.visit_id)));
    }
    if let Some(order_id) = input.lab_order_id {
        let order_visit = lab_repo::visit_id_for(&tx, order_id)?
            .ok_or_else(|| AppError::NotFound(format!("Lab order {order_id}")))?;
        if order_visit != input.visit_id {
            return Err(AppError::Validation(
                "lab order belongs to another visit".into(),
            ));
        }
    }
    doctor_scope::ensure_visit_access(&tx, actor, input.visit_id)?;
    let approval = needs_approval(&input.kind);
    if approval {
        if let Some(id) =
            repo::find_recent_pending(&tx, input.visit_id, &input.kind, input.lab_order_id)?
        {
            return load(&tx, id);
        }
    }
    let status = if approval { "pending" } else { "approved" };
    let id = repo::insert(
        &tx,
        input.visit_id,
        input.lab_order_id,
        &input.kind,
        &actor.username,
        status,
    )?;
    let created = load(&tx, id)?;
    audit(&tx, "print_request.created", &created, actor)?;
    tx.commit()?;
    if approval {
        lab_notifications::print_requested(db_path, events, &created, actor);
    }
    Ok(created)
}

pub fn list_pending(db_path: &Path) -> Result<Vec<PrintRequest>, AppError> {
    repo::list_pending(&db::open(db_path)?)
}

pub fn list_inbox(db_path: &Path) -> Result<Vec<PrintRequest>, AppError> {
    repo::list_for_inbox(&db::open(db_path)?)
}

/// Shared guard for PDF generation: only released work may be printed.
pub fn ensure_printable(request: &PrintRequest) -> Result<(), AppError> {
    if matches!(request.status.as_str(), "approved" | "printed") {
        Ok(())
    } else {
        Err(AppError::Domain {
            code: "PRINT_REQUEST_NOT_APPROVED",
            message: "This print request is not ready for reception".into(),
        })
    }
}

pub fn get(db_path: &Path, id: i64) -> Result<PrintRequest, AppError> {
    load(&db::open(db_path)?, id)
}

fn resolve(
    db_path: &Path,
    events: &EventBus,
    id: i64,
    status: &str,
    reason: Option<&str>,
    actor: &SessionUser,
) -> Result<PrintRequest, AppError> {
    let mut conn = db::open(db_path)?;
    let tx = conn.transaction()?;
    let current = load(&tx, id)?;
    if current.status != "pending" {
        return Err(AppError::Domain {
            code: "PRINT_REQUEST_NOT_PENDING",
            message: format!("Print request is already {}", current.status),
        });
    }
    repo::resolve(&tx, id, status, &actor.username, reason)?;
    let updated = load(&tx, id)?;
    audit(&tx, &format!("print_request.{status}"), &updated, actor)?;
    tx.commit()?;
    lab_notifications::print_resolved(db_path, events, &updated, actor);
    Ok(updated)
}

pub fn approve(
    db_path: &Path,
    events: &EventBus,
    id: i64,
    actor: &SessionUser,
) -> Result<PrintRequest, AppError> {
    resolve(db_path, events, id, "approved", None, actor)
}

pub fn reject(
    db_path: &Path,
    events: &EventBus,
    id: i64,
    input: RejectPrintRequest,
    actor: &SessionUser,
) -> Result<PrintRequest, AppError> {
    let reason = input.reason.trim();
    let len = reason.chars().count();
    if !(5..=500).contains(&len) {
        return Err(AppError::Validation(
            "Rejection reason must be 5 to 500 characters".into(),
        ));
    }
    resolve(db_path, events, id, "rejected", Some(reason), actor)
}

pub fn mark_printed(
    db_path: &Path,
    id: i64,
    actor: &SessionUser,
) -> Result<PrintRequest, AppError> {
    let mut conn = db::open(db_path)?;
    let tx = conn.transaction()?;
    let current = load(&tx, id)?;
    if current.status != "approved" {
        return Err(AppError::Domain {
            code: "PRINT_REQUEST_NOT_APPROVED",
            message: format!("Print request is {}", current.status),
        });
    }
    repo::mark_printed(&tx, id)?;
    let updated = load(&tx, id)?;
    audit(&tx, "print_request.printed", &updated, actor)?;
    tx.commit()?;
    lab_notifications::report_printed(db_path, &updated);
    Ok(updated)
}

#[cfg(test)]
#[path = "print_request_service_tests.rs"]
mod tests;
