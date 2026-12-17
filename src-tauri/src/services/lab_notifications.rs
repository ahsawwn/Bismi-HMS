//! Wording and recipients for the lab hand-offs: new order → lab, report ready
//! → reception and the visit's doctor, print request → lab, decision → whoever asked. Called by
//! `lab_service` and `print_request_service` right after their commit. A failure
//! here is logged, never returned: the clinical write already succeeded, and an
//! error would make the client repeat it.

mod doctor;
mod print;
mod send;

use std::path::Path;

use serde_json::json;

use crate::db::{self, repositories::lab_repo};
use crate::errors::AppError;
use crate::models::lab::{LabOrder, LabOrderItem};
use crate::models::user::{Role, SessionUser, User};

use super::events::EventBus;

pub use doctor::{critical_values_for_doctor, results_ready_for_doctor};
#[cfg(test)]
use doctor::{CRITICAL_VALUE, RESULTS_FOR_DOCTOR};
pub use print::{print_requested, print_resolved, report_printed};
pub use send::log;
use send::{clear, send, token_or_visit, Notice};

pub const ORDER_NEW: &str = "lab_order_new";
pub const REPORT_READY: &str = "lab_report_ready";

const ORDER_KEY: &str = "lab_order_id";
const LAB: [Role; 1] = [Role::Lab];
const DESK: [Role; 2] = [Role::Reception, Role::Admin];

/// Tells each lab user about a new order.
pub fn order_created(db_path: &Path, events: &EventBus, order: &LabOrder, actor: &SessionUser) {
    let notice = Notice {
        kind: ORDER_NEW,
        key: ORDER_KEY,
        subject_id: order.id,
        title: format!("New lab order · {}", patient(order)),
        body: format!("{} · {}", tests(order.items.len()), order_visit(order)),
        payload: order_payload(order, order.items.len()),
    };
    let to = |user: &User| LAB.contains(&user.role);
    log(send(db_path, events, notice, actor, to));
}

/// Tells reception and admin, once per order, that a report can be printed.
pub fn report_ready(db_path: &Path, events: &EventBus, order: &LabOrder, actor: &SessionUser) {
    let reported = order.items.iter().filter(|item| has_result(item)).count();
    let notice = Notice {
        kind: REPORT_READY,
        key: ORDER_KEY,
        subject_id: order.id,
        title: format!("Lab report ready · {}", patient(order)),
        body: format!(
            "{} · {} · click to review and print",
            order_visit(order),
            tests(reported)
        ),
        payload: order_payload(order, reported),
    };
    let to = |user: &User| DESK.contains(&user.role);
    log(send(db_path, events, notice, actor, to));
}

/// Completed, every test has a result or a refusal, and there is at least one
/// result: an order refused in full has no report to print.
pub fn find_ready(db_path: &Path, order_id: i64) -> Result<Option<LabOrder>, AppError> {
    let order = lab_repo::find_order(&db::open(db_path)?, order_id)?;
    Ok(order.filter(|order| {
        order.status == "completed"
            && order.items.iter().any(has_result)
            && order
                .items
                .iter()
                .all(|item| item.refused_at.is_some() || has_result(item))
    }))
}

/// The order left the lab queue: its "new order" alerts need no action.
pub fn order_closed(db_path: &Path, order_id: i64) {
    log(clear(db_path, ORDER_NEW, ORDER_KEY, order_id));
}

fn has_result(item: &LabOrderItem) -> bool {
    let value = item.result_value.as_deref().unwrap_or_default();
    item.refused_at.is_none() && !value.trim().is_empty()
}

fn patient(order: &LabOrder) -> &str {
    order.patient_name.as_deref().unwrap_or("Unknown patient")
}

fn tests(count: usize) -> String {
    if count == 1 {
        "1 test".into()
    } else {
        format!("{count} tests")
    }
}

fn order_visit(order: &LabOrder) -> String {
    token_or_visit(&order.token_label, order.visit_id)
}

fn order_payload(order: &LabOrder, test_count: usize) -> serde_json::Value {
    json!({
        "lab_order_id": order.id,
        "visit_id": order.visit_id,
        "patient_name": patient(order),
        "token_number": order.token_label,
        "test_count": test_count,
    })
}

#[cfg(test)]
#[path = "lab_notifications_tests.rs"]
mod tests;
