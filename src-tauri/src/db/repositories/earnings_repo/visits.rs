//! The visits behind one day's share (row expand on /earnings, phone day detail).

use rusqlite::{params, Connection};

use super::{bucket, CONSULT, HOME, LAB};
use crate::errors::AppError;

#[derive(Debug, Clone)]
pub struct VisitTotals {
    pub visit_id: i64,
    pub patient_name: String,
    pub visit_type: String,
    pub doctor_name: Option<String>,
    pub consult: i64,
    pub lab: i64,
    pub home: i64,
}

fn query(conn: &Connection, filter: &str, args: &[&dyn rusqlite::ToSql]) -> Result<Vec<VisitTotals>, AppError> {
    let sql = format!(
        "SELECT v.id, COALESCE(p.name, v.patient_name), v.visit_type, d.name,
                SUM({}), SUM({}), SUM({})
         FROM visit_charges c
         JOIN visits v ON v.id = c.visit_id
         JOIN shifts s ON s.id = v.shift_id
         LEFT JOIN patients p ON p.id = v.patient_id
         LEFT JOIN doctors d ON d.id = v.doctor_id
         WHERE c.voided_at IS NULL AND v.status <> 'cancelled' AND {filter}
         GROUP BY v.id ORDER BY v.id",
        bucket(CONSULT, "c.amount_paise"),
        bucket(LAB, "c.amount_paise"),
        bucket(HOME, "c.amount_paise"),
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(args, |row| {
        Ok(VisitTotals {
            visit_id: row.get(0)?,
            patient_name: row.get(1)?,
            visit_type: row.get(2)?,
            doctor_name: row.get(3)?,
            consult: row.get(4)?,
            lab: row.get(5)?,
            home: row.get(6)?,
        })
    })?;
    let all: Vec<VisitTotals> = rows.collect::<Result<_, _>>()?;
    Ok(all.into_iter().filter(|v| v.consult + v.lab + v.home > 0).collect())
}

pub fn for_doctor(conn: &Connection, doctor_id: i64, day: &str) -> Result<Vec<VisitTotals>, AppError> {
    query(conn, "v.doctor_id = ?1 AND s.business_date = ?2", params![doctor_id, day])
}

/// Every visit with lab charges on the day (staff lab share).
pub fn with_lab(conn: &Connection, day: &str) -> Result<Vec<VisitTotals>, AppError> {
    let mut visits = query(conn, "c.category = 'lab' AND s.business_date = ?1", params![day])?;
    for visit in &mut visits {
        visit.consult = 0;
        visit.home = 0;
    }
    Ok(visits)
}
