//! Share config: the current values on doctors/staff and the dated rate history.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::earnings::Compensation;

/// One dated rate row; applies from `effective_from` until the next row.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Rate {
    pub effective_from: String,
    pub enabled: bool,
    pub consultation: f64,
    pub lab: f64,
    pub home_visit: f64,
}

pub fn rates_for(conn: &Connection, subject_type: &str, subject_id: i64) -> Result<Vec<Rate>, AppError> {
    let mut statement = conn.prepare(
        "SELECT effective_from, share_enabled, consultation_percent, lab_percent, home_visit_percent
         FROM share_rates WHERE subject_type = ?1 AND subject_id = ?2 ORDER BY effective_from",
    )?;
    let rows = statement.query_map(params![subject_type, subject_id], |row| {
        Ok(Rate {
            effective_from: row.get(0)?,
            enabled: row.get::<_, i64>(1)? != 0,
            consultation: row.get(2)?,
            lab: row.get(3)?,
            home_visit: row.get(4)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Saving twice on one day replaces that day's row; earlier days keep theirs.
pub fn upsert_rate(
    conn: &Connection,
    subject_type: &str,
    subject_id: i64,
    rate: &Rate,
    actor: &str,
) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO share_rates (subject_type, subject_id, effective_from, share_enabled,
           consultation_percent, lab_percent, home_visit_percent, created_by)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT (subject_type, subject_id, effective_from) DO UPDATE SET
           share_enabled = excluded.share_enabled,
           consultation_percent = excluded.consultation_percent,
           lab_percent = excluded.lab_percent,
           home_visit_percent = excluded.home_visit_percent,
           created_by = excluded.created_by, created_at = datetime('now')",
        params![
            subject_type,
            subject_id,
            rate.effective_from,
            i64::from(rate.enabled),
            rate.consultation,
            rate.lab,
            rate.home_visit,
            actor
        ],
    )?;
    Ok(())
}

const DOCTOR_SELECT: &str = "SELECT d.id, d.name, 'doctor', d.base_salary_paise, d.share_enabled,
     d.consultation_share_percent, d.lab_share_percent, d.home_visit_share_percent,
     d.home_visit_enabled,
     (SELECT MAX(effective_from) FROM share_rates r WHERE r.subject_type = 'doctor' AND r.subject_id = d.id)
     FROM doctors d";
const STAFF_SELECT: &str = "SELECT s.id, s.name, s.role, s.monthly_salary_paise, s.share_enabled,
     0, s.lab_share_percent, 0, 0,
     (SELECT MAX(effective_from) FROM share_rates r WHERE r.subject_type = 'staff' AND r.subject_id = s.id)
     FROM staff s";

fn map(subject_type: &'static str) -> impl Fn(&Row<'_>) -> rusqlite::Result<Compensation> {
    move |row| {
        Ok(Compensation {
            subject_type: subject_type.into(),
            subject_id: row.get(0)?,
            name: row.get(1)?,
            role: row.get(2)?,
            base_salary_paise: row.get(3)?,
            share_enabled: row.get::<_, i64>(4)? != 0,
            consultation_share_percent: row.get(5)?,
            lab_share_percent: row.get(6)?,
            home_visit_share_percent: row.get(7)?,
            home_visit_enabled: row.get::<_, i64>(8)? != 0,
            effective_from: row.get(9)?,
        })
    }
}

pub fn doctor(conn: &Connection, id: i64) -> Result<Option<Compensation>, AppError> {
    let sql = format!("{DOCTOR_SELECT} WHERE d.id = ?1");
    Ok(conn.query_row(&sql, params![id], map("doctor")).optional()?)
}

pub fn staff(conn: &Connection, id: i64) -> Result<Option<Compensation>, AppError> {
    let sql = format!("{STAFF_SELECT} WHERE s.id = ?1");
    Ok(conn.query_row(&sql, params![id], map("staff")).optional()?)
}

/// Every doctor, active first.
pub fn doctors(conn: &Connection) -> Result<Vec<Compensation>, AppError> {
    let sql = format!("{DOCTOR_SELECT} ORDER BY d.active DESC, d.name COLLATE NOCASE");
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map([], map("doctor"))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Staff who have ever had a share configured (accountants never can).
pub fn sharing_staff(conn: &Connection) -> Result<Vec<Compensation>, AppError> {
    let sql = format!(
        "{STAFF_SELECT} WHERE EXISTS (SELECT 1 FROM share_rates r
           WHERE r.subject_type = 'staff' AND r.subject_id = s.id)
         ORDER BY s.name COLLATE NOCASE"
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map([], map("staff"))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn save_doctor(conn: &Connection, id: i64, c: &Compensation) -> Result<(), AppError> {
    conn.execute(
        "UPDATE doctors SET base_salary_paise = ?2, share_enabled = ?3,
           consultation_share_percent = ?4, lab_share_percent = ?5,
           home_visit_share_percent = ?6, home_visit_enabled = ?7 WHERE id = ?1",
        params![
            id,
            c.base_salary_paise,
            i64::from(c.share_enabled),
            c.consultation_share_percent,
            c.lab_share_percent,
            c.home_visit_share_percent,
            i64::from(c.home_visit_enabled)
        ],
    )?;
    Ok(())
}

pub fn save_staff(conn: &Connection, id: i64, enabled: bool, lab: f64) -> Result<(), AppError> {
    conn.execute(
        "UPDATE staff SET share_enabled = ?2, lab_share_percent = ?3 WHERE id = ?1",
        params![id, i64::from(enabled), lab],
    )?;
    Ok(())
}
