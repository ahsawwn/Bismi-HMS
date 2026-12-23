//! Cross-match and transfusion SQL. Results are never updated: triggers refuse
//! any change to a recorded result; only verify/issue/release stamps are set once.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::bloodbank::{CrossMatch, Transfusion, TransfusionFilter, TransfusionVitals};

const CM_COLUMNS: &str = "c.id, c.blood_request_id, c.blood_unit_id, u.bag_number, u.blood_group, \
    u.component, u.expiry_on, u.status, c.patient_blood_group, c.compatibility, c.method, \
    c.cross_matched_at, c.cross_matched_by, COALESCE(cu.display_name, cu.username), \
    COALESCE(vu.display_name, vu.username), c.verified_at, c.notes, c.released_at, \
    (SELECT t.id FROM transfusions t WHERE t.cross_match_id = c.id), \
    c.patient_hb, c.donor_hb, c.patient_hb_source, c.patient_hb_source_ref";

const CM_FROM: &str = "FROM cross_matches c JOIN blood_units u ON u.id = c.blood_unit_id \
    JOIN blood_requests r ON r.id = c.blood_request_id \
    LEFT JOIN users cu ON cu.id = c.cross_matched_by LEFT JOIN users vu ON vu.id = c.verified_by";

fn map_cross_match(row: &Row<'_>) -> rusqlite::Result<CrossMatch> {
    Ok(CrossMatch {
        id: row.get(0)?,
        blood_request_id: row.get(1)?,
        blood_unit_id: row.get(2)?,
        bag_number: row.get(3)?,
        unit_blood_group: row.get(4)?,
        component: row.get(5)?,
        expiry_on: row.get(6)?,
        unit_status: row.get(7)?,
        patient_blood_group: row.get(8)?,
        compatibility: row.get(9)?,
        method: row.get(10)?,
        cross_matched_at: row.get(11)?,
        cross_matched_by: row.get(12)?,
        cross_matched_by_name: row.get::<_, Option<String>>(13)?.unwrap_or_default(),
        verified_by_name: row.get(14)?,
        verified_at: row.get(15)?,
        notes: row.get(16)?,
        released_at: row.get(17)?,
        transfusion_id: row.get(18)?,
        patient_hb: row.get(19)?,
        donor_hb: row.get(20)?,
        patient_hb_source: row.get(21)?,
        patient_hb_source_ref: row.get(22)?,
    })
}

pub struct NewCrossMatch<'a> {
    pub request_id: i64,
    pub unit_id: i64,
    pub patient_blood_group: &'a str,
    pub compatibility: &'a str,
    pub method: Option<&'a str>,
    pub by: i64,
    pub notes: Option<&'a str>,
    pub patient_hb: Option<f64>,
    pub patient_hb_source: &'a str,
    pub patient_hb_source_ref: Option<&'a str>,
}

pub fn insert(connection: &Connection, new: &NewCrossMatch<'_>) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO cross_matches (blood_request_id, blood_unit_id, patient_blood_group, \
         compatibility, method, cross_matched_by, notes, patient_hb, patient_hb_source, patient_hb_source_ref) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            new.request_id,
            new.unit_id,
            new.patient_blood_group,
            new.compatibility,
            new.method,
            new.by,
            new.notes,
            new.patient_hb,
            new.patient_hb_source,
            new.patient_hb_source_ref,
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

/// Latest completed HGB result for the patient within the last 7 days.
/// `result_value` is free text; only a value that parses as a number counts.
pub fn latest_patient_hb(connection: &Connection, patient_id: i64) -> Result<Option<f64>, AppError> {
    let mut statement = connection.prepare(
        "SELECT oi.result_value FROM lab_order_items oi \
         JOIN lab_tests t ON t.id = oi.lab_test_id \
         JOIN lab_orders o ON o.id = oi.lab_order_id \
         JOIN visits v ON v.id = o.visit_id \
         WHERE v.patient_id = ?1 AND t.code = 'HGB' AND oi.refused_at IS NULL \
           AND oi.completed_at IS NOT NULL AND oi.completed_at >= datetime('now', '-7 days') \
         ORDER BY oi.completed_at DESC",
    )?;
    let values = statement
        .query_map(params![patient_id], |row| row.get::<_, Option<String>>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(values.into_iter().flatten().find_map(|value| value.trim().parse::<f64>().ok()))
}

/// Manual entry for a patient's HB when no recent lab result was found;
/// applies to every standing cross-match on the request still marked missing.
pub fn set_patient_hb_manual(connection: &Connection, request_id: i64, hb: f64, by_ref: &str) -> Result<usize, AppError> {
    Ok(connection.execute(
        "UPDATE cross_matches SET patient_hb = ?2, patient_hb_source = 'manual', patient_hb_source_ref = ?3 \
         WHERE blood_request_id = ?1 AND released_at IS NULL",
        params![request_id, hb, by_ref],
    )?)
}

/// First-report snapshot of the donor's HB from `donor_screenings`, only
/// while the column is still unset (keeps the report stable afterward).
pub fn snapshot_donor_hb(connection: &Connection, cross_match_id: i64, hb: f64) -> Result<(), AppError> {
    connection.execute(
        "UPDATE cross_matches SET donor_hb = ?2 WHERE id = ?1 AND donor_hb IS NULL",
        params![cross_match_id, hb],
    )?;
    Ok(())
}

pub fn exists(connection: &Connection, request_id: i64, unit_id: i64) -> Result<bool, AppError> {
    Ok(connection
        .query_row(
            "SELECT 1 FROM cross_matches WHERE blood_request_id = ?1 AND blood_unit_id = ?2",
            params![request_id, unit_id],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

pub fn find(connection: &Connection, id: i64) -> Result<Option<CrossMatch>, AppError> {
    let sql = format!("SELECT {CM_COLUMNS} {CM_FROM} WHERE c.id = ?1");
    Ok(connection.query_row(&sql, params![id], map_cross_match).optional()?)
}

fn query(connection: &Connection, filter: &str, id: i64) -> Result<Vec<CrossMatch>, AppError> {
    let sql = format!("SELECT {CM_COLUMNS} {CM_FROM} WHERE {filter} ORDER BY c.id");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![id], map_cross_match)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn for_request(connection: &Connection, request_id: i64) -> Result<Vec<CrossMatch>, AppError> {
    query(connection, "c.blood_request_id = ?1", request_id)
}

pub fn for_visit(connection: &Connection, visit_id: i64) -> Result<Vec<CrossMatch>, AppError> {
    query(connection, "r.visit_id = ?1", visit_id)
}

/// Issued units on this visit not yet started, still standing.
pub fn ready_for_visit(connection: &Connection, visit_id: i64) -> Result<Vec<CrossMatch>, AppError> {
    query(
        connection,
        "r.visit_id = ?1 AND c.released_at IS NULL AND c.issued_at IS NOT NULL \
         AND u.status = 'issued' AND NOT EXISTS (SELECT 1 FROM transfusions t WHERE t.cross_match_id = c.id)",
        visit_id,
    )
}

/// The standing cross-match holding a unit, if any.
pub fn standing_for_unit(connection: &Connection, unit_id: i64) -> Result<Option<CrossMatch>, AppError> {
    let sql = format!(
        "SELECT {CM_COLUMNS} {CM_FROM} WHERE c.blood_unit_id = ?1 AND c.released_at IS NULL \
           AND c.compatibility = 'compatible' ORDER BY c.id DESC LIMIT 1"
    );
    Ok(connection.query_row(&sql, params![unit_id], map_cross_match).optional()?)
}

pub fn verify(connection: &Connection, id: i64, by: i64) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE cross_matches SET verified_by = ?2, verified_at = datetime('now') \
         WHERE id = ?1 AND verified_by IS NULL AND cross_matched_by <> ?2",
        params![id, by],
    )? == 1)
}

pub fn mark_issued(connection: &Connection, id: i64, by: i64) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE cross_matches SET issued_at = datetime('now'), issued_by = ?2 \
         WHERE id = ?1 AND issued_at IS NULL AND released_at IS NULL",
        params![id, by],
    )? == 1)
}

pub fn release(connection: &Connection, id: i64) -> Result<(), AppError> {
    connection.execute(
        "UPDATE cross_matches SET released_at = datetime('now') WHERE id = ?1 AND released_at IS NULL",
        params![id],
    )?;
    Ok(())
}

pub fn issued_since(connection: &Connection, since_utc: &str) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(*) FROM cross_matches WHERE issued_at >= ?1",
        params![since_utc],
        |row| row.get(0),
    )?)
}

// ===== Transfusions =====

const TX_COLUMNS: &str = "t.id, t.cross_match_id, c.blood_request_id, t.visit_id, \
    COALESCE(p.name, v.patient_name), u.bag_number, u.blood_group, u.component, t.started_at, \
    t.ended_at, COALESCE(su.display_name, su.username), COALESCE(eu.display_name, eu.username), \
    t.pre_vitals, t.post_vitals, t.reaction, t.reaction_details, t.units_given, t.notes, \
    COALESCE(rv.display_name, rv.username), t.reviewed_at, t.review_notes";

const TX_FROM: &str = "FROM transfusions t JOIN cross_matches c ON c.id = t.cross_match_id \
    JOIN blood_units u ON u.id = c.blood_unit_id JOIN visits v ON v.id = t.visit_id \
    LEFT JOIN patients p ON p.id = v.patient_id LEFT JOIN users su ON su.id = t.started_by \
    LEFT JOIN users eu ON eu.id = t.ended_by LEFT JOIN users rv ON rv.id = t.reviewed_by";

fn vitals(text: Option<String>) -> Option<TransfusionVitals> {
    text.and_then(|value| serde_json::from_str(&value).ok())
}

fn map_transfusion(row: &Row<'_>) -> rusqlite::Result<Transfusion> {
    Ok(Transfusion {
        id: row.get(0)?,
        cross_match_id: row.get(1)?,
        blood_request_id: row.get(2)?,
        visit_id: row.get(3)?,
        patient_name: row.get(4)?,
        bag_number: row.get(5)?,
        blood_group: row.get(6)?,
        component: row.get(7)?,
        started_at: row.get(8)?,
        ended_at: row.get(9)?,
        started_by_name: row.get::<_, Option<String>>(10)?.unwrap_or_default(),
        ended_by_name: row.get(11)?,
        pre_vitals: vitals(row.get(12)?),
        post_vitals: vitals(row.get(13)?),
        reaction: row.get(14)?,
        reaction_details: row.get(15)?,
        units_given: row.get(16)?,
        notes: row.get(17)?,
        reviewed_by_name: row.get(18)?,
        reviewed_at: row.get(19)?,
        review_notes: row.get(20)?,
    })
}

pub fn insert_transfusion(
    connection: &Connection,
    cross_match_id: i64,
    visit_id: i64,
    by: i64,
    pre_vitals: &str,
) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO transfusions (cross_match_id, visit_id, started_by, pre_vitals) VALUES (?1, ?2, ?3, ?4)",
        params![cross_match_id, visit_id, by, pre_vitals],
    )?;
    Ok(connection.last_insert_rowid())
}

pub struct EndRow<'a> {
    pub by: i64,
    pub post_vitals: &'a str,
    pub reaction: Option<&'a str>,
    pub reaction_details: Option<&'a str>,
    pub notes: Option<&'a str>,
}

/// Compare-and-set: ends only a transfusion still running.
pub fn end_transfusion(connection: &Connection, id: i64, end: &EndRow<'_>) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE transfusions SET ended_at = datetime('now'), ended_by = ?2, post_vitals = ?3, \
         reaction = ?4, reaction_details = ?5, notes = ?6 WHERE id = ?1 AND ended_at IS NULL",
        params![id, end.by, end.post_vitals, end.reaction, end.reaction_details, end.notes],
    )? == 1)
}

pub fn review(connection: &Connection, id: i64, by: i64, notes: Option<&str>) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE transfusions SET reviewed_by = ?2, reviewed_at = datetime('now'), review_notes = ?3 \
         WHERE id = ?1 AND reaction IS NOT NULL AND reviewed_at IS NULL",
        params![id, by, notes],
    )? == 1)
}

pub fn find_transfusion(connection: &Connection, id: i64) -> Result<Option<Transfusion>, AppError> {
    let sql = format!("SELECT {TX_COLUMNS} {TX_FROM} WHERE t.id = ?1");
    Ok(connection.query_row(&sql, params![id], map_transfusion).optional()?)
}

pub fn list_transfusions(connection: &Connection, filter: &TransfusionFilter) -> Result<Vec<Transfusion>, AppError> {
    let sql = format!(
        "SELECT {TX_COLUMNS} {TX_FROM} WHERE (?1 IS NULL OR t.started_at >= ?1) \
           AND (?2 IS NULL OR t.started_at < date(?2, '+1 day')) \
           AND (?3 = 0 OR t.reaction IS NOT NULL) AND (?4 = 0 OR t.reviewed_at IS NULL) \
         ORDER BY t.id DESC LIMIT 1000"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(
        params![
            filter.from,
            filter.to,
            filter.reaction_only.unwrap_or(false),
            filter.unreviewed_only.unwrap_or(false)
        ],
        map_transfusion,
    )?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn transfusions_for_visit(connection: &Connection, visit_id: i64) -> Result<Vec<Transfusion>, AppError> {
    let sql = format!("SELECT {TX_COLUMNS} {TX_FROM} WHERE t.visit_id = ?1 ORDER BY t.id DESC");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![visit_id], map_transfusion)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn transfused_since(connection: &Connection, since_utc: &str) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(*) FROM transfusions WHERE started_at >= ?1",
        params![since_utc],
        |row| row.get(0),
    )?)
}

/// The ward of the active admission on this visit (for nurse scoping).
pub fn active_ward_for_visit(connection: &Connection, visit_id: i64) -> Result<Option<i64>, AppError> {
    Ok(connection
        .query_row(
            "SELECT b.ward_id FROM admissions a JOIN beds b ON b.id = a.bed_id \
             WHERE a.visit_id = ?1 AND a.status = 'admitted' ORDER BY a.id DESC LIMIT 1",
            params![visit_id],
            |row| row.get(0),
        )
        .optional()?)
}

/// The visit behind an admission (bed transfers carry it over).
pub fn admission_visit(connection: &Connection, admission_id: i64) -> Result<Option<Option<i64>>, AppError> {
    Ok(connection
        .query_row(
            "SELECT visit_id FROM admissions WHERE id = ?1",
            params![admission_id],
            |row| row.get(0),
        )
        .optional()?)
}

pub fn visit_doctor(connection: &Connection, visit_id: i64) -> Result<Option<i64>, AppError> {
    Ok(connection
        .query_row("SELECT doctor_id FROM visits WHERE id = ?1", params![visit_id], |row| row.get(0))
        .optional()?
        .flatten())
}

/// "Ward · Bed" of the visit's active admission, for the issue slip.
pub fn visit_ward_bed(connection: &Connection, visit_id: i64) -> Result<Option<String>, AppError> {
    Ok(connection
        .query_row(
            "SELECT w.name || ' · Bed ' || b.bed_number FROM admissions a JOIN beds b ON b.id = a.bed_id \
             JOIN wards w ON w.id = b.ward_id WHERE a.visit_id = ?1 AND a.status = 'admitted' \
             ORDER BY a.id DESC LIMIT 1",
            params![visit_id],
            |row| row.get(0),
        )
        .optional()?)
}

/// Who issued the latest unit on a request, and when (UTC).
pub fn last_issuer(connection: &Connection, request_id: i64) -> Result<Option<(String, String)>, AppError> {
    Ok(connection
        .query_row(
            "SELECT COALESCE(u.display_name, u.username), c.issued_at FROM cross_matches c \
             JOIN users u ON u.id = c.issued_by WHERE c.blood_request_id = ?1 AND c.issued_at IS NOT NULL \
             ORDER BY c.issued_at DESC LIMIT 1",
            params![request_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?)
}
