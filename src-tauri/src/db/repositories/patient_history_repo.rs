//! A patient's whole history, read by patient id. The general visit list is
//! capped at 500 rows, so it cannot be filtered for this.

use rusqlite::{params, Connection, OptionalExtension};

use crate::db::repositories::{token_repo, visit_repo};
use crate::errors::AppError;
use crate::models::patient::{OpenVisit, PatientMoney, PatientVisit};
use crate::models::visit::VisitCharge;

/// Money held for a charge is the plain sum of its ledger rows.
const PAID: &str =
    "(SELECT COALESCE(SUM(y.amount_paise), 0) FROM payments y WHERE y.charge_id = c.id)";

pub fn visits(connection: &Connection, patient_id: i64) -> Result<Vec<PatientVisit>, AppError> {
    let sql = format!(
        "SELECT v.id, s.business_date, {token}, d.name, \
           (SELECT k.chief_complaints FROM consultations k WHERE k.visit_id = v.id), \
           v.status, v.created_at, v.invoice_number, v.invoice_generated_at, \
           (SELECT COALESCE(SUM(c.amount_paise), 0) FROM visit_charges c \
             WHERE c.visit_id = v.id AND c.voided_at IS NULL), \
           (SELECT COALESCE(SUM(y.amount_paise), 0) FROM payments y \
             JOIN visit_charges c ON c.id = y.charge_id WHERE c.visit_id = v.id), \
           (SELECT COALESCE(SUM(c.amount_paise - {PAID}), 0) FROM visit_charges c \
             WHERE c.visit_id = v.id AND c.voided_at IS NULL AND v.status <> 'cancelled'), \
           v.doctor_id \
         FROM visits v JOIN shifts s ON s.id = v.shift_id \
         LEFT JOIN doctors d ON d.id = v.doctor_id \
         WHERE v.patient_id = ?1 ORDER BY v.id DESC",
        token = token_repo::VISIT_TOKEN_NUMBER,
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![patient_id], |row| {
        Ok(PatientVisit {
            id: row.get(0)?,
            business_date: row.get(1)?,
            token_label: row.get::<_, Option<i64>>(2)?.map(token_repo::label),
            doctor_name: row.get(3)?,
            chief_complaint: row.get(4)?,
            status: row.get(5)?,
            created_at: row.get(6)?,
            invoice_number: row.get(7)?,
            invoice_generated_at: row.get(8)?,
            total_paise: row.get(9)?,
            paid_paise: row.get(10)?,
            balance_paise: row.get(11)?,
            doctor_id: row.get(12)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Cancelled visits cannot take money, so they are neither billed nor owed.
pub fn totals(visits: &[PatientVisit]) -> PatientMoney {
    let live = visits.iter().filter(|visit| visit.status != "cancelled");
    PatientMoney {
        billed_paise: live.filter_map(|visit| visit.total_paise).sum(),
        paid_paise: visits.iter().filter_map(|visit| visit.paid_paise).sum(),
        outstanding_paise: visits.iter().filter_map(|visit| visit.balance_paise).sum(),
    }
}

pub fn outstanding(connection: &Connection, patient_id: i64) -> Result<Vec<VisitCharge>, AppError> {
    let sql = format!(
        "SELECT c.id FROM visit_charges c JOIN visits v ON v.id = c.visit_id \
         WHERE v.patient_id = ?1 AND v.status <> 'cancelled' AND c.voided_at IS NULL \
           AND c.amount_paise > {PAID} ORDER BY c.id"
    );
    let mut statement = connection.prepare(&sql)?;
    let ids = statement
        .query_map(params![patient_id], |row| row.get::<_, i64>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let mut charges = Vec::with_capacity(ids.len());
    for id in ids {
        charges.extend(visit_repo::find_charge(connection, id)?);
    }
    Ok(charges)
}

pub fn open_visit_on(
    connection: &Connection,
    patient_id: i64,
    business_date: &str,
) -> Result<Option<OpenVisit>, AppError> {
    let sql = format!(
        "SELECT v.id, {}, d.name FROM visits v JOIN shifts s ON s.id = v.shift_id \
         LEFT JOIN doctors d ON d.id = v.doctor_id \
         WHERE v.patient_id = ?1 AND v.status = 'open' AND s.business_date = ?2 \
         ORDER BY v.id DESC LIMIT 1",
        token_repo::VISIT_TOKEN_NUMBER
    );
    Ok(connection
        .query_row(&sql, params![patient_id, business_date], |row| {
            Ok(OpenVisit {
                visit_id: row.get(0)?,
                token_label: row.get::<_, Option<i64>>(1)?.map(token_repo::label),
                doctor_name: row.get(2)?,
            })
        })
        .optional()?)
}
