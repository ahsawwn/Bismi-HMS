use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::payment::{MethodTotals, Payment, PaymentFilter, PaymentRow, RecordPayment};

// There is no delete, and the only update marks a row as reversed. Triggers in
// 027_payments.sql enforce the same.

pub(crate) const COLUMNS: &str = "p.id, p.charge_id, p.shift_id, s.business_date, p.amount_paise, p.method, \
     p.reference, p.received_at, p.received_by, u.display_name, p.notes, \
     p.reversal_of_payment_id, p.reversed_at, p.reversed_reason";
pub(crate) const JOINS: &str = "FROM payments p JOIN shifts s ON s.id = p.shift_id \
     LEFT JOIN users u ON u.id = p.received_by";

pub(crate) fn map_row(row: &Row<'_>) -> rusqlite::Result<Payment> {
    Ok(Payment {
        id: row.get(0)?,
        charge_id: row.get(1)?,
        shift_id: row.get(2)?,
        business_date: row.get(3)?,
        amount_paise: row.get(4)?,
        method: row.get(5)?,
        reference: row.get(6)?,
        received_at: row.get(7)?,
        received_by: row.get(8)?,
        received_by_name: row.get(9)?,
        notes: row.get(10)?,
        reversal_of_payment_id: row.get(11)?,
        reversed_at: row.get(12)?,
        reversed_reason: row.get(13)?,
    })
}

pub fn insert(
    connection: &Connection,
    input: &RecordPayment,
    shift_id: i64,
    received_by: &str,
    reversal_of: Option<i64>,
) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO payments (charge_id, shift_id, amount_paise, method, reference, notes, \
         received_by, reversal_of_payment_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, \
         (SELECT id FROM users WHERE username = ?7), ?8)",
        params![
            input.charge_id,
            shift_id,
            input.amount_paise,
            input.method,
            input.reference,
            input.notes,
            received_by,
            reversal_of
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

/// False when the payment was already reversed.
pub fn mark_reversed(connection: &Connection, id: i64, reason: &str) -> Result<bool, AppError> {
    Ok(connection.execute(
        "UPDATE payments SET reversed_at = datetime('now'), reversed_reason = ?2 \
         WHERE id = ?1 AND reversed_at IS NULL",
        params![id, reason],
    )? == 1)
}

pub fn find(connection: &Connection, id: i64) -> Result<Option<Payment>, AppError> {
    let sql = format!("SELECT {COLUMNS} {JOINS} WHERE p.id = ?1");
    Ok(connection
        .query_row(&sql, params![id], map_row)
        .optional()?)
}

pub fn for_charge(connection: &Connection, charge_id: i64) -> Result<Vec<Payment>, AppError> {
    let sql = format!("SELECT {COLUMNS} {JOINS} WHERE p.charge_id = ?1 ORDER BY p.id");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![charge_id], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn for_visit(connection: &Connection, visit_id: i64) -> Result<Vec<Payment>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} {JOINS} JOIN visit_charges c ON c.id = p.charge_id \
         WHERE c.visit_id = ?1 ORDER BY p.id"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![visit_id], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn exists_for_charge(connection: &Connection, charge_id: i64) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM payments WHERE charge_id = ?1)",
        params![charge_id],
        |row| row.get(0),
    )?)
}

pub fn exists_for_visit(connection: &Connection, visit_id: i64) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM payments p JOIN visit_charges c ON c.id = p.charge_id \
         WHERE c.visit_id = ?1)",
        params![visit_id],
        |row| row.get(0),
    )?)
}

const BY_DATE: &str = "SELECT p.method, SUM(p.amount_paise) FROM payments p \
     JOIN shifts s ON s.id = p.shift_id WHERE s.business_date = ?1 GROUP BY p.method";
const BY_SHIFT: &str =
    "SELECT method, SUM(amount_paise) FROM payments WHERE shift_id = ?1 GROUP BY method";
const BY_INVOICE: &str = "SELECT p.method, SUM(p.amount_paise) FROM payments p \
     JOIN visit_charges c ON c.id = p.charge_id \
     WHERE c.visit_id = ?1 AND c.voided_at IS NULL GROUP BY p.method";

pub fn totals_for_date(connection: &Connection, date: &str) -> Result<MethodTotals, AppError> {
    totals(connection, BY_DATE, date)
}

pub fn totals_for_shift(connection: &Connection, shift_id: i64) -> Result<MethodTotals, AppError> {
    totals(connection, BY_SHIFT, shift_id)
}

/// Net per method on the charges of one visit that are still standing.
pub fn totals_for_invoice(
    connection: &Connection,
    visit_id: i64,
) -> Result<MethodTotals, AppError> {
    totals(connection, BY_INVOICE, visit_id)
}

fn totals(
    connection: &Connection,
    sql: &str,
    key: impl rusqlite::ToSql,
) -> Result<MethodTotals, AppError> {
    let mut statement = connection.prepare(sql)?;
    let rows = statement.query_map(params![key], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(MethodTotals::from_rows(
        rows.collect::<Result<Vec<_>, _>>()?,
    ))
}

/// Newest first; the date is the business date of the receiving shift.
pub fn history(
    connection: &Connection,
    filter: &PaymentFilter,
) -> Result<Vec<PaymentRow>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS}, v.id, v.patient_name, c.description {JOINS} \
         JOIN visit_charges c ON c.id = p.charge_id \
         JOIN visits v ON v.id = c.visit_id \
         WHERE s.business_date BETWEEN ?1 AND ?2 \
           AND (?3 IS NULL OR p.method = ?3) \
           AND (?4 IS NULL OR instr(lower(v.patient_name), lower(?4)) > 0) \
         ORDER BY p.id DESC"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(
        params![filter.from, filter.to, filter.method, filter.patient],
        |row| {
            Ok(PaymentRow {
                payment: map_row(row)?,
                visit_id: row.get(14)?,
                patient_name: row.get(15)?,
                charge_description: row.get(16)?,
            })
        },
    )?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}
