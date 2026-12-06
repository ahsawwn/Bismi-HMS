//! Reads for the patient billing page. Balances come from the payments ledger
//! (a plain SUM, reversals included), never from a stored column.

use rusqlite::{params, Connection};

use crate::db::repositories::{payment_repo, visit_repo};
use crate::errors::AppError;
use crate::models::patient_billing::{BillingCharge, OutstandingPatient};
use crate::models::payment::PaymentRow;

const PAID: &str =
    "(SELECT COALESCE(SUM(y.amount_paise), 0) FROM payments y WHERE y.charge_id = c.id)";

/// Every charge of the patient, voided ones included, oldest first.
pub fn charges(connection: &Connection, patient_id: i64) -> Result<Vec<BillingCharge>, AppError> {
    let sql = format!(
        "SELECT {}, s.business_date, v.status, v.invoice_number, d.name \
         FROM visit_charges c JOIN visits v ON v.id = c.visit_id \
         JOIN shifts s ON s.id = v.shift_id LEFT JOIN doctors d ON d.id = v.doctor_id \
         WHERE v.patient_id = ?1 ORDER BY s.business_date, c.id",
        visit_repo::CHARGE_COLUMNS
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![patient_id], |row| {
        let mut charge = visit_repo::map_charge(row)?;
        let visit_status: String = row.get(11)?;
        if visit_status == "cancelled" {
            charge.status = "voided";
        }
        Ok(BillingCharge {
            charge,
            business_date: row.get(10)?,
            visit_status,
            invoice_number: row.get(12)?,
            doctor_name: row.get(13)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Every payment and reversal on the patient's charges, oldest first.
pub fn payments(connection: &Connection, patient_id: i64) -> Result<Vec<PaymentRow>, AppError> {
    let sql = format!(
        "SELECT {}, v.id, v.patient_name, c.description {} \
         JOIN visit_charges c ON c.id = p.charge_id JOIN visits v ON v.id = c.visit_id \
         WHERE v.patient_id = ?1 ORDER BY p.id",
        payment_repo::COLUMNS,
        payment_repo::JOINS
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![patient_id], |row| {
        Ok(PaymentRow {
            payment: payment_repo::map_row(row)?,
            visit_id: row.get(14)?,
            patient_name: row.get(15)?,
            charge_description: row.get(16)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Patients who still owe money, largest balance first. With `since`, only
/// charges on visits from that business date on are counted.
pub fn outstanding_patients(
    connection: &Connection,
    since: Option<&str>,
) -> Result<Vec<OutstandingPatient>, AppError> {
    let sql = format!(
        "SELECT p.id, p.name, p.phone, SUM(c.amount_paise - {PAID}), MIN(s.business_date), \
           COUNT(c.id) \
         FROM visit_charges c JOIN visits v ON v.id = c.visit_id \
         JOIN shifts s ON s.id = v.shift_id JOIN patients p ON p.id = v.patient_id \
         WHERE c.voided_at IS NULL AND v.status <> 'cancelled' AND c.amount_paise > {PAID} \
           AND (?1 IS NULL OR s.business_date >= ?1) \
         GROUP BY p.id ORDER BY 4 DESC, p.id LIMIT 200"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![since], |row| {
        Ok(OutstandingPatient {
            patient_id: row.get(0)?,
            name: row.get(1)?,
            phone: row.get(2)?,
            outstanding_paise: row.get(3)?,
            oldest_unpaid_date: row.get(4)?,
            charge_count: row.get(5)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
