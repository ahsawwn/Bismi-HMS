//! Surgical safety checklist SQL. Item columns come only from the fixed
//! `PHASES` lists below, never from user input.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::ot::Checklist;

pub const SIGNIN: [&str; 6] = [
    "patient_identity_confirmed",
    "site_confirmed",
    "consent_signed",
    "allergies_checked",
    "difficult_airway_risk",
    "blood_loss_risk",
];
pub const TIMEOUT: [&str; 6] = [
    "team_introductions",
    "patient_name_confirmed",
    "procedure_confirmed",
    "critical_events_reviewed",
    "imaging_displayed",
    "antibiotic_given",
];
pub const SIGNOUT: [&str; 5] = [
    "procedure_named",
    "instrument_count_correct",
    "specimen_labeled",
    "equipment_issues",
    "recovery_plan_reviewed",
];

pub fn items(phase: &str) -> Option<&'static [&'static str]> {
    match phase {
        "signin" => Some(&SIGNIN),
        "timeout" => Some(&TIMEOUT),
        "signout" => Some(&SIGNOUT),
        _ => None,
    }
}

const SELECT: &str = "SELECT c.*, \
    COALESCE(u1.display_name, u1.username) AS signin_by_name, \
    COALESCE(u2.display_name, u2.username) AS timeout_by_name, \
    COALESCE(u3.display_name, u3.username) AS signout_by_name \
    FROM surgical_checklists c \
    LEFT JOIN users u1 ON u1.id = c.signin_completed_by \
    LEFT JOIN users u2 ON u2.id = c.timeout_completed_by \
    LEFT JOIN users u3 ON u3.id = c.signout_completed_by \
    WHERE c.surgery_id = ?1";

fn tick(row: &Row<'_>, column: &str) -> rusqlite::Result<bool> {
    Ok(row.get::<_, Option<i64>>(column)?.unwrap_or(0) != 0)
}

fn map_row(row: &Row<'_>) -> rusqlite::Result<Checklist> {
    Ok(Checklist {
        signin_patient_identity_confirmed: tick(row, "signin_patient_identity_confirmed")?,
        signin_site_confirmed: tick(row, "signin_site_confirmed")?,
        signin_consent_signed: tick(row, "signin_consent_signed")?,
        signin_allergies_checked: tick(row, "signin_allergies_checked")?,
        signin_difficult_airway_risk: tick(row, "signin_difficult_airway_risk")?,
        signin_blood_loss_risk: tick(row, "signin_blood_loss_risk")?,
        signin_completed_at: row.get("signin_completed_at")?,
        signin_completed_by_name: row.get("signin_by_name")?,
        signin_override_reason: row.get("signin_override_reason")?,
        timeout_team_introductions: tick(row, "timeout_team_introductions")?,
        timeout_patient_name_confirmed: tick(row, "timeout_patient_name_confirmed")?,
        timeout_procedure_confirmed: tick(row, "timeout_procedure_confirmed")?,
        timeout_critical_events_reviewed: tick(row, "timeout_critical_events_reviewed")?,
        timeout_imaging_displayed: tick(row, "timeout_imaging_displayed")?,
        timeout_antibiotic_given: tick(row, "timeout_antibiotic_given")?,
        timeout_completed_at: row.get("timeout_completed_at")?,
        timeout_completed_by_name: row.get("timeout_by_name")?,
        timeout_override_reason: row.get("timeout_override_reason")?,
        signout_procedure_named: tick(row, "signout_procedure_named")?,
        signout_instrument_count_correct: tick(row, "signout_instrument_count_correct")?,
        signout_specimen_labeled: tick(row, "signout_specimen_labeled")?,
        signout_equipment_issues: tick(row, "signout_equipment_issues")?,
        signout_recovery_plan_reviewed: tick(row, "signout_recovery_plan_reviewed")?,
        signout_completed_at: row.get("signout_completed_at")?,
        signout_completed_by_name: row.get("signout_by_name")?,
        signout_override_reason: row.get("signout_override_reason")?,
        notes: row.get("notes")?,
    })
}

pub fn find(connection: &Connection, surgery_id: i64) -> Result<Checklist, AppError> {
    Ok(connection
        .query_row(SELECT, params![surgery_id], map_row)
        .optional()?
        .unwrap_or_default())
}

/// Current ticks of one phase, in `items(phase)` order, and whether it is done.
pub fn phase_state(connection: &Connection, surgery_id: i64, phase: &str) -> Result<(Vec<bool>, bool), AppError> {
    let list = items(phase).ok_or_else(|| AppError::Validation("unknown checklist phase".into()))?;
    let columns: Vec<String> = list.iter().map(|item| format!("COALESCE({phase}_{item}, 0)")).collect();
    let sql = format!(
        "SELECT {}, {phase}_completed_at IS NOT NULL FROM surgical_checklists WHERE surgery_id = ?1",
        columns.join(", ")
    );
    let count = list.len();
    Ok(connection.query_row(&sql, params![surgery_id], |row| {
        let mut ticks = Vec::with_capacity(count);
        for index in 0..count {
            ticks.push(row.get::<_, i64>(index)? != 0);
        }
        Ok((ticks, row.get::<_, bool>(count)?))
    })?)
}

pub fn set_ticks(connection: &Connection, surgery_id: i64, phase: &str, ticks: &[bool]) -> Result<(), AppError> {
    let list = items(phase).ok_or_else(|| AppError::Validation("unknown checklist phase".into()))?;
    let sets: Vec<String> = list
        .iter()
        .zip(ticks)
        .map(|(item, on)| format!("{phase}_{item} = {}", i64::from(*on)))
        .collect();
    connection.execute(
        &format!("UPDATE surgical_checklists SET {} WHERE surgery_id = ?1", sets.join(", ")),
        params![surgery_id],
    )?;
    Ok(())
}

pub fn complete(
    connection: &Connection,
    surgery_id: i64,
    phase: &str,
    user_id: i64,
    override_reason: Option<&str>,
) -> Result<bool, AppError> {
    items(phase).ok_or_else(|| AppError::Validation("unknown checklist phase".into()))?;
    Ok(connection.execute(
        &format!(
            "UPDATE surgical_checklists SET {phase}_completed_at = datetime('now'), \
             {phase}_completed_by = ?2, {phase}_override_reason = ?3 \
             WHERE surgery_id = ?1 AND {phase}_completed_at IS NULL"
        ),
        params![surgery_id, user_id, override_reason],
    )? == 1)
}

pub fn set_notes(connection: &Connection, surgery_id: i64, notes: &str) -> Result<(), AppError> {
    connection.execute(
        "UPDATE surgical_checklists SET notes = ?2 WHERE surgery_id = ?1",
        params![surgery_id, notes],
    )?;
    Ok(())
}
