//! Prescriptions reception can print without a doctor pressing "Send Rx".

use rusqlite::{params, Connection, Row};

use crate::db::repositories::token_repo;
use crate::errors::AppError;
use crate::models::print_request::ReadyPrescription;

/// Visits from `since` (business date) on that have a prescription, a finished
/// consult (completed consultation, token done or visit completed), no lab order
/// still in the lab, and no live prescription print request. A visit with no lab
/// orders counts as "all labs done": lab orders are never required.
pub fn list_ready_prescriptions(
    conn: &Connection,
    since: &str,
) -> Result<Vec<ReadyPrescription>, AppError> {
    let sql = format!(
        "SELECT v.id, v.patient_name, (SELECT p.cnic FROM patients p WHERE p.id = v.patient_id),
            d.name, {},
            (SELECT MAX(rx.created_at) FROM prescriptions rx WHERE rx.visit_id = v.id) AS prescribed_at
         FROM visits v
         JOIN shifts s ON s.id = v.shift_id
         LEFT JOIN doctors d ON d.id = v.doctor_id
         WHERE v.status <> 'cancelled' AND s.business_date >= ?1
           AND EXISTS (SELECT 1 FROM prescriptions rx WHERE rx.visit_id = v.id)
           AND (v.status = 'completed'
                OR EXISTS (SELECT 1 FROM consultations c
                           WHERE c.visit_id = v.id AND c.completed_at IS NOT NULL)
                OR EXISTS (SELECT 1 FROM visit_tokens t
                           WHERE t.visit_id = v.id AND t.status = 'done'))
           AND NOT EXISTS (SELECT 1 FROM lab_orders o
                           WHERE o.visit_id = v.id AND o.status IN ('ordered', 'in_progress'))
           AND NOT EXISTS (SELECT 1 FROM print_requests pr
                           WHERE pr.visit_id = v.id AND pr.kind = 'prescription'
                             AND pr.status IN ('pending', 'approved', 'printed'))
         ORDER BY prescribed_at DESC, v.id DESC LIMIT 200",
        token_repo::VISIT_TOKEN_NUMBER
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params![since], map)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn map(row: &Row<'_>) -> rusqlite::Result<ReadyPrescription> {
    Ok(ReadyPrescription {
        visit_id: row.get(0)?,
        patient_name: row.get(1)?,
        patient_cnic: row.get(2)?,
        doctor_name: row.get(3)?,
        token_label: row.get::<_, Option<i64>>(4)?.map(token_repo::label),
        prescribed_at: row.get(5)?,
    })
}
