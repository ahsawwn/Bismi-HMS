//! Earnings SQL. Days are business dates (the visit's or payment's shift), never
//! `date(created_at)`, which is UTC. Shares accrue on billed, non-voided charges
//! of non-cancelled visits; collected sums every ledger row, so a reversal's
//! negative row nets its payment out (never filter on `reversed_at`).

use rusqlite::{params, Connection, Row};

use crate::errors::AppError;

pub mod config;
pub mod visits;

/// Buckets one charge: a home visit's fee (and extras) is home-visit money,
/// any lab charge is lab money, an ordinary visit's doctor fee is consultation.
pub(crate) const CONSULT: &str =
    "CASE WHEN c.category = 'doctor_fee' AND v.visit_type <> 'home_visit' THEN {AMT} ELSE 0 END";
pub(crate) const LAB: &str = "CASE WHEN c.category = 'lab' THEN {AMT} ELSE 0 END";
pub(crate) const HOME: &str = "CASE WHEN v.visit_type = 'home_visit' \
     AND c.category IN ('doctor_fee', 'other') THEN {AMT} ELSE 0 END";

pub(crate) fn bucket(template: &str, amount: &str) -> String {
    template.replace("{AMT}", amount)
}

#[derive(Debug, Clone, Default)]
pub struct DayTotals {
    pub subject_id: i64,
    pub day: String,
    pub consult_billed: i64,
    pub lab_billed: i64,
    pub home_billed: i64,
    pub consult_collected: i64,
    pub lab_collected: i64,
    pub home_collected: i64,
}

fn map_totals(row: &Row<'_>) -> rusqlite::Result<DayTotals> {
    Ok(DayTotals {
        subject_id: row.get(0)?,
        day: row.get(1)?,
        consult_billed: row.get(2)?,
        lab_billed: row.get(3)?,
        home_billed: row.get(4)?,
        consult_collected: row.get(5)?,
        lab_collected: row.get(6)?,
        home_collected: row.get(7)?,
    })
}

/// Per doctor per business day, `from..=to`; `doctor_id` None = every doctor.
pub fn doctor_day_totals(
    conn: &Connection,
    doctor_id: Option<i64>,
    from: &str,
    to: &str,
) -> Result<Vec<DayTotals>, AppError> {
    let (bc, bl, bh) = (bucket(CONSULT, "c.amount_paise"), bucket(LAB, "c.amount_paise"), bucket(HOME, "c.amount_paise"));
    let (pc, pl, ph) = (bucket(CONSULT, "p.amount_paise"), bucket(LAB, "p.amount_paise"), bucket(HOME, "p.amount_paise"));
    let sql = format!(
        "WITH billed AS (
           SELECT v.doctor_id AS doctor_id, s.business_date AS day,
                  SUM({bc}) AS consult, SUM({bl}) AS lab, SUM({bh}) AS home
           FROM visit_charges c
           JOIN visits v ON v.id = c.visit_id
           JOIN shifts s ON s.id = v.shift_id
           WHERE v.doctor_id IS NOT NULL AND (?1 IS NULL OR v.doctor_id = ?1)
             AND s.business_date BETWEEN ?2 AND ?3
             AND c.voided_at IS NULL AND v.status <> 'cancelled'
           GROUP BY v.doctor_id, s.business_date),
         collected AS (
           SELECT v.doctor_id AS doctor_id, ps.business_date AS day,
                  SUM({pc}) AS consult, SUM({pl}) AS lab, SUM({ph}) AS home
           FROM payments p
           JOIN visit_charges c ON c.id = p.charge_id
           JOIN visits v ON v.id = c.visit_id
           JOIN shifts ps ON ps.id = p.shift_id
           WHERE v.doctor_id IS NOT NULL AND (?1 IS NULL OR v.doctor_id = ?1)
             AND ps.business_date BETWEEN ?2 AND ?3
           GROUP BY v.doctor_id, ps.business_date),
         days AS (SELECT doctor_id, day FROM billed UNION SELECT doctor_id, day FROM collected)
         SELECT d.doctor_id, d.day,
                COALESCE(b.consult, 0), COALESCE(b.lab, 0), COALESCE(b.home, 0),
                COALESCE(k.consult, 0), COALESCE(k.lab, 0), COALESCE(k.home, 0)
         FROM days d
         LEFT JOIN billed b ON b.doctor_id = d.doctor_id AND b.day = d.day
         LEFT JOIN collected k ON k.doctor_id = d.doctor_id AND k.day = d.day
         ORDER BY d.day, d.doctor_id"
    );
    let mut statement = conn.prepare(&sql)?;
    let rows = statement.query_map(params![doctor_id, from, to], map_totals)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// The hospital's whole lab revenue per business day (staff lab shares).
/// `subject_id` is 0; only the lab columns are filled.
pub fn lab_day_totals(conn: &Connection, from: &str, to: &str) -> Result<Vec<DayTotals>, AppError> {
    let sql = "WITH billed AS (
           SELECT s.business_date AS day, SUM(c.amount_paise) AS lab
           FROM visit_charges c JOIN visits v ON v.id = c.visit_id JOIN shifts s ON s.id = v.shift_id
           WHERE c.category = 'lab' AND c.voided_at IS NULL AND v.status <> 'cancelled'
             AND s.business_date BETWEEN ?1 AND ?2
           GROUP BY s.business_date),
         collected AS (
           SELECT ps.business_date AS day, SUM(p.amount_paise) AS lab
           FROM payments p JOIN visit_charges c ON c.id = p.charge_id JOIN shifts ps ON ps.id = p.shift_id
           WHERE c.category = 'lab' AND ps.business_date BETWEEN ?1 AND ?2
           GROUP BY ps.business_date),
         days AS (SELECT day FROM billed UNION SELECT day FROM collected)
         SELECT 0, d.day, 0, COALESCE(b.lab, 0), 0, 0, COALESCE(k.lab, 0), 0
         FROM days d LEFT JOIN billed b ON b.day = d.day LEFT JOIN collected k ON k.day = d.day
         ORDER BY d.day";
    let mut statement = conn.prepare(sql)?;
    let rows = statement.query_map(params![from, to], map_totals)?;
    Ok(rows.collect::<Result<_, _>>()?)
}
