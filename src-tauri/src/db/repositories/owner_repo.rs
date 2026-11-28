use rusqlite::{params, Connection};

use crate::errors::AppError;
use crate::models::owner::DoctorTokens;

pub fn tokens_by_doctor(conn: &Connection, date: &str) -> Result<Vec<DoctorTokens>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT d.id, d.name, \
           SUM(t.status = 'waiting'), SUM(t.status = 'in_consult'), SUM(t.status = 'done') \
         FROM visit_tokens t JOIN doctors d ON d.id = t.doctor_id \
         WHERE t.business_date = ?1 \
         GROUP BY d.id, d.name ORDER BY d.name",
    )?;
    let rows = stmt.query_map(params![date], |r| {
        Ok(DoctorTokens {
            doctor_id: r.get(0)?,
            doctor_name: r.get(1)?,
            waiting: r.get(2)?,
            in_consult: r.get(3)?,
            done: r.get(4)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn lab_pending(conn: &Connection) -> Result<i64, AppError> {
    Ok(conn.query_row(
        "SELECT COUNT(*) FROM lab_orders WHERE status IN ('ordered', 'in_progress')",
        [],
        |r| r.get(0),
    )?)
}
