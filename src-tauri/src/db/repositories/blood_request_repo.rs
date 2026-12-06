//! Blood request SQL. Counts come from the standing (unreleased, compatible)
//! cross-matches, so a request's progress is always derived from its units.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::db::repositories::token_repo::{label, VISIT_TOKEN_NUMBER};
use crate::errors::AppError;
use crate::models::bloodbank::{BloodRequest, CreateRequestInput};

fn columns() -> String {
    format!(
        "r.id, r.visit_id, v.patient_id, COALESCE(p.name, v.patient_name), p.blood_group, \
         {VISIT_TOKEN_NUMBER}, COALESCE(ru.display_name, ru.username), r.requested_at, r.component, \
         r.units_requested, r.urgency, r.indication, r.status, r.notes, r.closed_at, r.close_reason, \
         (SELECT COUNT(*) FROM cross_matches c WHERE c.blood_request_id = r.id \
            AND c.released_at IS NULL AND c.compatibility = 'compatible'), \
         (SELECT COUNT(*) FROM cross_matches c WHERE c.blood_request_id = r.id \
            AND c.released_at IS NULL AND c.compatibility = 'compatible' AND c.verified_by IS NOT NULL), \
         (SELECT COUNT(*) FROM cross_matches c WHERE c.blood_request_id = r.id \
            AND c.released_at IS NULL AND c.issued_at IS NOT NULL), \
         (SELECT COUNT(*) FROM cross_matches c JOIN transfusions t ON t.cross_match_id = c.id \
            WHERE c.blood_request_id = r.id)"
    )
}

const FROM: &str = "FROM blood_requests r JOIN visits v ON v.id = r.visit_id \
    LEFT JOIN patients p ON p.id = v.patient_id LEFT JOIN users ru ON ru.id = r.requested_by";

fn map_row(row: &Row<'_>) -> rusqlite::Result<BloodRequest> {
    Ok(BloodRequest {
        id: row.get(0)?,
        visit_id: row.get(1)?,
        patient_id: row.get(2)?,
        patient_name: row.get(3)?,
        patient_blood_group: row.get(4)?,
        token_label: row.get::<_, Option<i64>>(5)?.map(label),
        requested_by_name: row.get::<_, Option<String>>(6)?.unwrap_or_default(),
        requested_at: row.get(7)?,
        component: row.get(8)?,
        units_requested: row.get(9)?,
        urgency: row.get(10)?,
        indication: row.get(11)?,
        status: row.get(12)?,
        notes: row.get(13)?,
        closed_at: row.get(14)?,
        close_reason: row.get(15)?,
        matched_count: row.get(16)?,
        verified_count: row.get(17)?,
        issued_count: row.get(18)?,
        transfused_count: row.get(19)?,
    })
}

fn clean(value: &Option<String>) -> Option<&str> {
    value.as_deref().map(str::trim).filter(|value| !value.is_empty())
}

pub fn insert(
    connection: &Connection,
    input: &CreateRequestInput,
    urgency: &str,
    requested_by: i64,
) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO blood_requests (visit_id, requested_by, component, units_requested, urgency, \
         indication, notes) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            input.visit_id,
            requested_by,
            input.component,
            input.units_requested,
            urgency,
            clean(&input.indication),
            clean(&input.notes),
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

pub fn find(connection: &Connection, id: i64) -> Result<Option<BloodRequest>, AppError> {
    let sql = format!("SELECT {} {FROM} WHERE r.id = ?1", columns());
    Ok(connection.query_row(&sql, params![id], map_row).optional()?)
}

/// Open requests first (emergency, urgent, routine), then the newest.
pub fn list(connection: &Connection, status: Option<&str>) -> Result<Vec<BloodRequest>, AppError> {
    let sql = format!(
        "SELECT {} {FROM} WHERE (?1 IS NULL OR r.status = ?1) \
         ORDER BY CASE WHEN r.status IN ('pending','matched','issued','partially_transfused') THEN 0 ELSE 1 END, \
           CASE r.urgency WHEN 'emergency' THEN 0 WHEN 'urgent' THEN 1 ELSE 2 END, r.id DESC LIMIT 1000",
        columns()
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![status], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn for_visit(connection: &Connection, visit_id: i64) -> Result<Vec<BloodRequest>, AppError> {
    let sql = format!("SELECT {} {FROM} WHERE r.visit_id = ?1 ORDER BY r.id DESC", columns());
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![visit_id], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn for_patient(connection: &Connection, patient_id: i64) -> Result<Vec<BloodRequest>, AppError> {
    let sql = format!("SELECT {} {FROM} WHERE v.patient_id = ?1 ORDER BY r.id DESC", columns());
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![patient_id], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn set_status(connection: &Connection, id: i64, status: &str) -> Result<(), AppError> {
    connection.execute(
        "UPDATE blood_requests SET status = ?2 WHERE id = ?1",
        params![id, status],
    )?;
    Ok(())
}

pub fn close(
    connection: &Connection,
    id: i64,
    status: &str,
    actor: i64,
    reason: &str,
) -> Result<(), AppError> {
    connection.execute(
        "UPDATE blood_requests SET status = ?2, closed_at = datetime('now'), closed_by = ?3, \
         close_reason = ?4 WHERE id = ?1",
        params![id, status, actor, reason],
    )?;
    Ok(())
}

pub fn open_counts(connection: &Connection) -> Result<(i64, i64), AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(*), COALESCE(SUM(urgency <> 'routine'), 0) FROM blood_requests \
         WHERE status IN ('pending','matched','issued','partially_transfused')",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?)
}

/// (patient id, recorded blood group, visit status).
pub type VisitPatient = (Option<i64>, Option<String>, String);

/// The patient behind a visit, with their recorded group.
pub fn visit_patient(
    connection: &Connection,
    visit_id: i64,
) -> Result<Option<VisitPatient>, AppError> {
    Ok(connection
        .query_row(
            "SELECT v.patient_id, p.blood_group, v.status FROM visits v \
             LEFT JOIN patients p ON p.id = v.patient_id WHERE v.id = ?1",
            params![visit_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?)
}

pub fn set_patient_blood_group(connection: &Connection, patient_id: i64, group: &str) -> Result<(), AppError> {
    connection.execute(
        "UPDATE patients SET blood_group = ?2, updated_at = datetime('now') \
         WHERE id = ?1 AND (blood_group IS NULL OR TRIM(blood_group) = '')",
        params![patient_id, group],
    )?;
    Ok(())
}
