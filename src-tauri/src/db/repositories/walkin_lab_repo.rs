//! SQL for the walk-in lab receipt: turnaround inputs, the stored reporting
//! time, and the visit's lab charges with what was paid on them.

use rusqlite::{params, Connection, OptionalExtension};

use crate::errors::AppError;

/// One ordered test's own turnaround and catalogue category.
pub struct TurnaroundRow {
    pub turnaround_hours: Option<i64>,
    pub category: Option<String>,
}

/// Every test on the visit's live (not cancelled) lab orders.
pub fn turnaround_rows(connection: &Connection, visit_id: i64) -> Result<Vec<TurnaroundRow>, AppError> {
    let mut statement = connection.prepare(
        "SELECT t.turnaround_hours, t.category
           FROM lab_order_items i
           JOIN lab_orders o ON o.id = i.lab_order_id
           JOIN lab_tests t ON t.id = i.lab_test_id
          WHERE o.visit_id = ?1 AND o.status <> 'cancelled'",
    )?;
    let rows = statement
        .query_map([visit_id], |row| {
            Ok(TurnaroundRow { turnaround_hours: row.get(0)?, category: row.get(1)? })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn set_report_due(connection: &Connection, visit_id: i64, due_at: &str) -> Result<(), AppError> {
    connection.execute(
        "UPDATE lab_orders SET report_due_at = ?2 WHERE visit_id = ?1 AND status <> 'cancelled'",
        params![visit_id, due_at],
    )?;
    Ok(())
}

/// The latest reporting time stamped on the visit's lab orders.
pub fn report_due(connection: &Connection, visit_id: i64) -> Result<Option<String>, AppError> {
    Ok(connection
        .query_row(
            "SELECT MAX(report_due_at) FROM lab_orders WHERE visit_id = ?1 AND status <> 'cancelled'",
            [visit_id],
            |row| row.get::<_, Option<String>>(0),
        )
        .optional()?
        .flatten())
}

/// A lab charge with the net amount paid on it (reversals included).
pub struct ChargeLine {
    pub id: i64,
    pub description: String,
    pub amount_paise: i64,
    pub paid_paise: i64,
}

/// Standing (not voided) lab charges, oldest first: the allocation order.
pub fn lab_charges(connection: &Connection, visit_id: i64) -> Result<Vec<ChargeLine>, AppError> {
    let mut statement = connection.prepare(
        "SELECT c.id, c.description, c.amount_paise,
                COALESCE((SELECT SUM(p.amount_paise) FROM payments p WHERE p.charge_id = c.id), 0)
           FROM visit_charges c
          WHERE c.visit_id = ?1 AND c.category = 'lab' AND c.voided_at IS NULL
          ORDER BY c.id",
    )?;
    let rows = statement
        .query_map([visit_id], |row| {
            Ok(ChargeLine {
                id: row.get(0)?,
                description: row.get(1)?,
                amount_paise: row.get(2)?,
                paid_paise: row.get(3)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// Methods of the money that is still standing on the visit's lab charges,
/// in the order it was first taken.
pub fn payment_methods(connection: &Connection, visit_id: i64) -> Result<Vec<String>, AppError> {
    let mut statement = connection.prepare(
        "SELECT p.method
           FROM payments p
           JOIN visit_charges c ON c.id = p.charge_id
          WHERE c.visit_id = ?1 AND c.category = 'lab' AND c.voided_at IS NULL
          GROUP BY p.method
         HAVING SUM(p.amount_paise) > 0
          ORDER BY MIN(p.id)",
    )?;
    let rows = statement
        .query_map([visit_id], |row| row.get(0))?
        .collect::<Result<Vec<String>, _>>()?;
    Ok(rows)
}
