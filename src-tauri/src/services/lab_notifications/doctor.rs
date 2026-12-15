//! Report ready → the doctor whose visit ordered the tests.

use std::path::Path;

use serde_json::json;

use super::send::{send, Notice};
use super::{has_result, log, patient, tests, ORDER_KEY};
use crate::db::{self, repositories::lab_repo};
use crate::errors::AppError;
use crate::models::lab::LabOrder;
use crate::models::user::{SessionUser, User};
use crate::services::events::EventBus;

pub const RESULTS_FOR_DOCTOR: &str = "lab_result_ready_for_doctor";
pub const CRITICAL_VALUE: &str = "lab_critical_value";
/// Dedupe key for `CRITICAL_VALUE`: one row per item, not per order, since two
/// critical items on one order are two separate events a doctor must not miss.
const ITEM_KEY: &str = "lab_order_item_id";

/// Tells the logins linked to the visit's doctor, once per order. Lab orders do
/// not record who ordered them; the visit's doctor is the one who did. `send`
/// skips the actor, so a doctor who entered the results is not told.
pub fn results_ready_for_doctor(
    db_path: &Path,
    events: &EventBus,
    order: &LabOrder,
    actor: &SessionUser,
) {
    log(notify(db_path, events, order, actor));
}

fn notify(
    db_path: &Path,
    events: &EventBus,
    order: &LabOrder,
    actor: &SessionUser,
) -> Result<(), AppError> {
    let Some(doctor_id) = lab_repo::visit_doctor_id_for(&db::open(db_path)?, order.id)? else {
        return Ok(());
    };
    let reported = order.items.iter().filter(|item| has_result(item)).count();
    let notice = Notice {
        kind: RESULTS_FOR_DOCTOR,
        key: ORDER_KEY,
        subject_id: order.id,
        title: format!("Lab results ready · {}", patient(order)),
        body: format!("{} complete · tap to view", tests(reported)),
        payload: json!({
            "visit_id": order.visit_id,
            "lab_order_id": order.id,
            "patient_id": order.patient_id,
            "patient_name": patient(order),
            "test_count": reported,
        }),
    };
    send(db_path, events, notice, actor, |user: &User| {
        user.doctor_id == Some(doctor_id)
    })
}

/// Tells the logins linked to the visit's doctor about each newly-critical
/// item on the order, once per item (`send`'s own dedupe, keyed on the item
/// id rather than the order id — unlike `results_ready_for_doctor`, two
/// critical items on one order are two separate events). `order.items` must
/// already carry `is_critical` (`lab_results::enrich_order`); the actor is
/// never told.
pub fn critical_values_for_doctor(
    db_path: &Path,
    events: &EventBus,
    order: &LabOrder,
    actor: &SessionUser,
) {
    log(notify_critical(db_path, events, order, actor));
}

fn notify_critical(
    db_path: &Path,
    events: &EventBus,
    order: &LabOrder,
    actor: &SessionUser,
) -> Result<(), AppError> {
    let items: Vec<_> = order.items.iter().filter(|item| item.is_critical).collect();
    if items.is_empty() {
        return Ok(());
    }
    let Some(doctor_id) = lab_repo::visit_doctor_id_for(&db::open(db_path)?, order.id)? else {
        return Ok(());
    };
    for item in items {
        let notice = Notice {
            kind: CRITICAL_VALUE,
            key: ITEM_KEY,
            subject_id: item.id,
            title: format!("CRITICAL: {} · {}", item.test_name, patient(order)),
            body: format!("{} is a critical value — tap to view", item.test_name),
            payload: json!({
                "visit_id": order.visit_id,
                "lab_order_id": order.id,
                "patient_id": order.patient_id,
                "lab_order_item_id": item.id,
                "test_name": item.test_name,
            }),
        };
        send(db_path, events, notice, actor, |user: &User| {
            user.doctor_id == Some(doctor_id)
        })?;
    }
    Ok(())
}
