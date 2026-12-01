use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::db::repositories::token_repo;
use crate::errors::AppError;
use crate::models::print_request::PrintRequest;

fn select() -> String {
    format!(
        "SELECT pr.id, pr.visit_id, pr.lab_order_id, pr.kind, pr.requested_by, pr.status,
            pr.reason, pr.created_at, pr.resolved_at, pr.resolved_by, pr.printed_at,
            v.patient_name, d.name, {},
            (SELECT p.cnic FROM patients p WHERE p.id = v.patient_id)
         FROM print_requests pr JOIN visits v ON v.id = pr.visit_id
         LEFT JOIN doctors d ON d.id = v.doctor_id",
        token_repo::VISIT_TOKEN_NUMBER
    )
}

fn map(row: &Row<'_>) -> rusqlite::Result<PrintRequest> {
    Ok(PrintRequest {
        id: row.get(0)?,
        visit_id: row.get(1)?,
        lab_order_id: row.get(2)?,
        kind: row.get(3)?,
        requested_by: row.get(4)?,
        status: row.get(5)?,
        reason: row.get(6)?,
        created_at: row.get(7)?,
        resolved_at: row.get(8)?,
        resolved_by: row.get(9)?,
        printed_at: row.get(10)?,
        patient_name: row.get(11)?,
        doctor_name: row.get(12)?,
        token_label: row.get::<_, Option<i64>>(13)?.map(token_repo::label),
        patient_cnic: row.get(14)?,
    })
}

pub fn get(conn: &Connection, id: i64) -> Result<Option<PrintRequest>, AppError> {
    let sql = format!("{} WHERE pr.id = ?1", select());
    Ok(conn.query_row(&sql, [id], map).optional()?)
}

/// A pending request for the same visit/kind/order made within the last 10 minutes.
pub fn find_recent_pending(
    conn: &Connection,
    visit_id: i64,
    kind: &str,
    lab_order_id: Option<i64>,
) -> Result<Option<i64>, AppError> {
    Ok(conn
        .query_row(
            "SELECT id FROM print_requests
             WHERE visit_id = ?1 AND kind = ?2 AND lab_order_id IS ?3 AND status = 'pending'
               AND created_at >= datetime('now', '-10 minutes')
             ORDER BY id DESC LIMIT 1",
            params![visit_id, kind, lab_order_id],
            |row| row.get(0),
        )
        .optional()?)
}

pub fn insert(
    conn: &Connection,
    visit_id: i64,
    lab_order_id: Option<i64>,
    kind: &str,
    requested_by: &str,
    status: &str,
) -> Result<i64, AppError> {
    let resolved = if status == "approved" {
        Some(requested_by)
    } else {
        None
    };
    conn.execute(
        "INSERT INTO print_requests (visit_id, lab_order_id, kind, requested_by, status, resolved_by, resolved_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, CASE WHEN ?6 IS NULL THEN NULL ELSE datetime('now') END)",
        params![visit_id, lab_order_id, kind, requested_by, status, resolved],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn list_pending(conn: &Connection) -> Result<Vec<PrintRequest>, AppError> {
    let sql = format!("{} WHERE pr.status = 'pending' ORDER BY pr.created_at, pr.id", select());
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], map)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Everything released to reception: auto-approved prescriptions/invoices and
/// lab reports/packets after a lab approval. Already-printed jobs stay visible
/// so a lost sheet can be reprinted.
pub fn list_for_inbox(conn: &Connection) -> Result<Vec<PrintRequest>, AppError> {
    let sql = format!(
        "{} WHERE pr.status IN ('approved', 'printed') \
         ORDER BY pr.printed_at IS NOT NULL, pr.created_at DESC, pr.id DESC LIMIT 200", select()
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], map)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn resolve(
    conn: &Connection,
    id: i64,
    status: &str,
    by: &str,
    reason: Option<&str>,
) -> Result<(), AppError> {
    conn.execute(
        "UPDATE print_requests SET status = ?2, resolved_by = ?3, reason = ?4, resolved_at = datetime('now')
         WHERE id = ?1",
        params![id, status, by, reason],
    )?;
    Ok(())
}

pub fn mark_printed(conn: &Connection, id: i64) -> Result<(), AppError> {
    conn.execute(
        "UPDATE print_requests SET status = 'printed', printed_at = datetime('now') WHERE id = ?1",
        [id],
    )?;
    Ok(())
}

pub fn count_pending(conn: &Connection) -> Result<i64, AppError> {
    Ok(conn.query_row(
        "SELECT COUNT(*) FROM print_requests WHERE status = 'pending'",
        [],
        |r| r.get(0),
    )?)
}

pub fn visit_exists(conn: &Connection, visit_id: i64) -> Result<bool, AppError> {
    Ok(conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM visits WHERE id = ?1)",
        [visit_id],
        |r| r.get(0),
    )?)
}
