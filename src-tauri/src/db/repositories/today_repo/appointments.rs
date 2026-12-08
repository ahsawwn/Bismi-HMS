//! Follow-up appointments: visits whose consultation or prescription set
//! `follow_up_on` to the date. One row per visit.

use rusqlite::{params, Connection};

use crate::errors::AppError;
use crate::models::today::Appointment;

const FOLLOW_UPS: &str = "SELECT visit_id, \
       COALESCE(NULLIF(trim(diagnosis), ''), NULLIF(trim(chief_complaints), '')) AS reason \
     FROM consultations WHERE follow_up_on = ?1 \
     UNION ALL \
     SELECT visit_id, COALESCE(NULLIF(trim(diagnosis), ''), NULLIF(trim(complaints), '')) \
     FROM prescriptions WHERE follow_up_on = ?1";

pub fn count_appointments(conn: &Connection, date: &str) -> Result<i64, AppError> {
    let sql = format!(
        "SELECT COUNT(DISTINCT f.visit_id) FROM ({FOLLOW_UPS}) f \
         JOIN visits v ON v.id = f.visit_id WHERE v.status <> 'cancelled'"
    );
    Ok(conn.query_row(&sql, params![date], |row| row.get(0))?)
}

pub fn appointments(conn: &Connection, date: &str) -> Result<Vec<Appointment>, AppError> {
    let sql = format!(
        "SELECT v.id, v.patient_id, COALESCE(p.name, v.patient_name), p.phone, p.cnic, d.name, \
           MAX(f.reason), s.business_date, \
           EXISTS (SELECT 1 FROM visits v2 JOIN shifts s2 ON s2.id = v2.shift_id \
                   WHERE v2.patient_id = v.patient_id AND v2.id <> v.id \
                     AND v2.status <> 'cancelled' AND s2.business_date = ?1) \
         FROM ({FOLLOW_UPS}) f JOIN visits v ON v.id = f.visit_id \
         JOIN shifts s ON s.id = v.shift_id \
         LEFT JOIN patients p ON p.id = v.patient_id LEFT JOIN doctors d ON d.id = v.doctor_id \
         WHERE v.status <> 'cancelled' \
         GROUP BY v.id ORDER BY d.name, COALESCE(p.name, v.patient_name)"
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(params![date], |row| {
        Ok(Appointment {
            visit_id: row.get(0)?,
            patient_id: row.get(1)?,
            patient_name: row.get(2)?,
            phone: row.get(3)?,
            cnic: row.get(4)?,
            doctor_name: row.get(5)?,
            reason: row.get(6)?,
            original_date: row.get(7)?,
            follow_up_on: date.to_string(),
            arrived: row.get(8)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}
