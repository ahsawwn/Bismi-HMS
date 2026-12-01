//! Print request → lab; the decision → whoever asked.

use std::path::Path;

use serde_json::json;

use super::send::{clear, log, send, token_or_visit, Notice};
use super::{DESK, LAB, ORDER_KEY, REPORT_READY};
use crate::db::{self, repositories::user_repo};
use crate::models::print_request::PrintRequest;
use crate::models::user::{Role, SessionUser, User};
use crate::services::events::EventBus;

pub const PRINT_PENDING: &str = "print_request_pending";
pub const PRINT_APPROVED: &str = "print_request_approved";
pub const PRINT_REJECTED: &str = "print_request_rejected";

const PRINT_KEY: &str = "print_request_id";

/// Tells the lab that reception is waiting.
pub fn print_requested(
    db_path: &Path,
    events: &EventBus,
    request: &PrintRequest,
    actor: &SessionUser,
) {
    let notice = Notice {
        kind: PRINT_PENDING,
        key: PRINT_KEY,
        subject_id: request.id,
        title: format!("Print approval needed · {}", request.patient_name),
        body: format!(
            "{} · {} · asked by {}",
            request_visit(request),
            document(request),
            request.requested_by
        ),
        payload: print_payload(request),
    };
    let to = |user: &User| LAB.contains(&user.role);
    log(send(db_path, events, notice, actor, to));
}

/// Tells whoever asked. A report the lab sent by itself goes to reception too.
pub fn print_resolved(
    db_path: &Path,
    events: &EventBus,
    request: &PrintRequest,
    actor: &SessionUser,
) {
    log(clear(db_path, PRINT_PENDING, PRINT_KEY, request.id));
    let approved = request.status == "approved";
    let (kind, word) = if approved {
        (PRINT_APPROVED, "approved")
    } else {
        (PRINT_REJECTED, "rejected")
    };
    let detail = match request.reason.as_deref() {
        Some(reason) => reason.to_owned(),
        None => format!("{} · ready to print", document(request)),
    };
    let notice = Notice {
        kind,
        key: PRINT_KEY,
        subject_id: request.id,
        title: format!("Print {word} · {}", request.patient_name),
        body: format!("{} · {detail}", request_visit(request)),
        payload: print_payload(request),
    };
    let from_lab = is_lab_user(db_path, &request.requested_by);
    let to = |user: &User| {
        user.username.eq_ignore_ascii_case(&request.requested_by)
            || (approved && from_lab && DESK.contains(&user.role))
    };
    log(send(db_path, events, notice, actor, to));
}

/// Printed by one receptionist: the others need not print it again.
pub fn report_printed(db_path: &Path, request: &PrintRequest) {
    match (request.kind.as_str(), request.lab_order_id) {
        ("lab_report", Some(id)) => log(clear(db_path, REPORT_READY, ORDER_KEY, id)),
        ("lab_report" | "packet", _) => {
            log(clear(db_path, REPORT_READY, "visit_id", request.visit_id))
        }
        _ => {}
    }
    log(clear(db_path, PRINT_APPROVED, PRINT_KEY, request.id));
}

fn is_lab_user(db_path: &Path, username: &str) -> bool {
    db::open(db_path)
        .and_then(|connection| user_repo::find_by_username(&connection, username))
        .is_ok_and(|user| user.is_some_and(|user| user.role == Role::Lab))
}

fn request_visit(request: &PrintRequest) -> String {
    token_or_visit(&request.token_label, request.visit_id)
}

fn document(request: &PrintRequest) -> &'static str {
    if request.kind == "packet" {
        "Full packet"
    } else {
        "Lab report"
    }
}

fn print_payload(request: &PrintRequest) -> serde_json::Value {
    json!({
        "print_request_id": request.id,
        "visit_id": request.visit_id,
        "lab_order_id": request.lab_order_id,
        "patient_name": request.patient_name,
        "token_number": request.token_label,
    })
}
