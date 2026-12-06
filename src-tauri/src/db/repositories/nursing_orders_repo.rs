//! Doctor's orders as a ward nurse reads them: medicines and pending lab tests,
//! never prices. IV orders come from `iv_repo`.

use rusqlite::{params, Connection};

use crate::errors::AppError;
use crate::models::nursing::{OrderedMedicine, PendingLabOrder, PrescriptionSummary};

pub fn prescriptions(connection: &Connection, visit_id: i64) -> Result<Vec<PrescriptionSummary>, AppError> {
    let mut statement = connection.prepare(
        "SELECT p.id, d.name, p.diagnosis, p.advice, p.created_at
           FROM prescriptions p LEFT JOIN doctors d ON d.id = p.doctor_id
          WHERE p.visit_id = ?1 ORDER BY p.id DESC",
    )?;
    let heads = statement
        .query_map(params![visit_id], |row| {
            Ok(PrescriptionSummary {
                id: row.get(0)?,
                doctor_name: row.get(1)?,
                diagnosis: row.get(2)?,
                advice: row.get(3)?,
                created_at: row.get(4)?,
                items: Vec::new(),
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut items = connection.prepare(
        "SELECT medicine_name, dosage, frequency, duration_days, instructions
           FROM prescription_items WHERE prescription_id = ?1 ORDER BY sort_order, id",
    )?;
    heads
        .into_iter()
        .map(|mut head| {
            head.items = items
                .query_map(params![head.id], |row| {
                    Ok(OrderedMedicine {
                        medicine_name: row.get(0)?,
                        dosage: row.get(1)?,
                        frequency: row.get(2)?,
                        duration_days: row.get(3)?,
                        instructions: row.get(4)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(head)
        })
        .collect()
}

pub fn pending_labs(connection: &Connection, visit_id: i64) -> Result<Vec<PendingLabOrder>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, status, ordered_at FROM lab_orders
          WHERE visit_id = ?1 AND status IN ('ordered', 'in_progress') ORDER BY id",
    )?;
    let orders = statement
        .query_map(params![visit_id], |row| {
            Ok(PendingLabOrder { id: row.get(0)?, status: row.get(1)?, ordered_at: row.get(2)?, tests: Vec::new() })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    let mut tests = connection.prepare(
        "SELECT t.name FROM lab_order_items i JOIN lab_tests t ON t.id = i.lab_test_id
          WHERE i.lab_order_id = ?1 ORDER BY i.id",
    )?;
    orders
        .into_iter()
        .map(|mut order| {
            order.tests = tests
                .query_map(params![order.id], |row| row.get(0))?
                .collect::<Result<Vec<String>, _>>()?;
            Ok(order)
        })
        .collect()
}
