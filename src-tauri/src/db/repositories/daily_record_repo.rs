use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::daily_record::{DailyRecord, DailyShift};

const COLUMNS: &str =
    "id, business_date, opening_balance_paise, total_income_paise, total_expense_paise, \
     total_payroll_paise, closing_balance_paise, status, finalized_at, finalized_by, \
     reopened_at, reopened_reason, notes, created_at";

fn map_row(row: &Row<'_>) -> rusqlite::Result<DailyRecord> {
    Ok(DailyRecord {
        id: row.get(0)?,
        business_date: row.get(1)?,
        opening_balance_paise: row.get(2)?,
        total_income_paise: row.get(3)?,
        total_expense_paise: row.get(4)?,
        total_payroll_paise: row.get(5)?,
        closing_balance_paise: row.get(6)?,
        status: row.get(7)?,
        finalized_at: row.get(8)?,
        finalized_by: row.get(9)?,
        reopened_at: row.get(10)?,
        reopened_reason: row.get(11)?,
        notes: row.get(12)?,
        created_at: row.get(13)?,
    })
}

pub fn list(connection: &Connection) -> Result<Vec<DailyRecord>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM daily_records ORDER BY business_date DESC");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn find_by_date(connection: &Connection, date: &str) -> Result<Option<DailyRecord>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM daily_records WHERE business_date = ?1");
    Ok(connection
        .query_row(&sql, params![date], map_row)
        .optional()?)
}

pub fn find_by_id(connection: &Connection, id: i64) -> Result<Option<DailyRecord>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM daily_records WHERE id = ?1");
    Ok(connection
        .query_row(&sql, params![id], map_row)
        .optional()?)
}

/// Finalized day totals are frozen until the record is reopened.
pub fn assert_not_finalized(connection: &Connection, date: &str) -> Result<(), AppError> {
    if let Some(record) = find_by_date(connection, date)? {
        if record.status == "finalized" {
            return Err(AppError::Domain {
                code: "DAY_FINALIZED",
                message: format!("{date} is finalized. Reopen the daily record first."),
            });
        }
    }
    Ok(())
}

pub fn create(
    connection: &Connection,
    date: &str,
    opening_balance_paise: i64,
) -> Result<DailyRecord, AppError> {
    connection.execute(
        "INSERT INTO daily_records (business_date, opening_balance_paise, closing_balance_paise) \
         VALUES (?1, ?2, ?2)",
        params![date, opening_balance_paise],
    )?;
    find_by_date(connection, date)?.ok_or_else(|| AppError::NotFound("created daily record".into()))
}

pub fn update_totals(
    connection: &Connection,
    id: i64,
    opening: i64,
    income: i64,
    expense: i64,
    payroll: i64,
    closing: i64,
) -> Result<DailyRecord, AppError> {
    connection.execute(
        "UPDATE daily_records SET opening_balance_paise = ?2, total_income_paise = ?3, \
         total_expense_paise = ?4, total_payroll_paise = ?5, closing_balance_paise = ?6 \
         WHERE id = ?1",
        params![id, opening, income, expense, payroll, closing],
    )?;
    find_by_id(connection, id)?.ok_or_else(|| AppError::NotFound(format!("daily record {id}")))
}

#[allow(clippy::too_many_arguments)]
pub fn finalize(
    connection: &Connection,
    id: i64,
    finalized_by: &str,
    notes: Option<&str>,
    opening: i64,
    income: i64,
    expense: i64,
    payroll: i64,
    closing: i64,
) -> Result<DailyRecord, AppError> {
    connection.execute(
        "UPDATE daily_records SET opening_balance_paise = ?2, total_income_paise = ?3, \
         total_expense_paise = ?4, total_payroll_paise = ?5, closing_balance_paise = ?6, \
         status = 'finalized', finalized_at = datetime('now'), finalized_by = ?7, notes = ?8 \
         WHERE id = ?1",
        params![
            id,
            opening,
            income,
            expense,
            payroll,
            closing,
            finalized_by,
            notes
        ],
    )?;
    find_by_id(connection, id)?.ok_or_else(|| AppError::NotFound(format!("daily record {id}")))
}

pub fn reopen(connection: &Connection, id: i64, reason: &str) -> Result<DailyRecord, AppError> {
    connection.execute(
        "UPDATE daily_records SET status = 'draft', reopened_at = datetime('now'), \
         reopened_reason = ?2 WHERE id = ?1",
        params![id, reason],
    )?;
    find_by_id(connection, id)?.ok_or_else(|| AppError::NotFound(format!("daily record {id}")))
}

pub fn update_notes(
    connection: &Connection,
    id: i64,
    notes: Option<&str>,
) -> Result<DailyRecord, AppError> {
    connection.execute(
        "UPDATE daily_records SET notes = ?2 WHERE id = ?1",
        params![id, notes],
    )?;
    find_by_id(connection, id)?.ok_or_else(|| AppError::NotFound(format!("daily record {id}")))
}

pub fn previous_closing_balance(
    connection: &Connection,
    date: &str,
) -> Result<Option<i64>, AppError> {
    Ok(connection
        .query_row(
            "SELECT closing_balance_paise FROM daily_records WHERE business_date < ?1 \
             ORDER BY business_date DESC LIMIT 1",
            params![date],
            |row| row.get(0),
        )
        .optional()?)
}

pub fn shift_opening_total(connection: &Connection, date: &str) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COALESCE(SUM(opening_cash_paise), 0) FROM shifts WHERE business_date = ?1",
        params![date],
        |row| row.get(0),
    )?)
}

pub fn charge_income_total(connection: &Connection, date: &str) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COALESCE(SUM(c.amount_paise), 0) FROM visit_charges c \
         JOIN visits v ON v.id = c.visit_id \
         JOIN shifts s ON s.id = v.shift_id \
         WHERE s.business_date = ?1 AND v.status != 'cancelled' \
           AND c.voided_at IS NULL \
           AND c.paid_method IN ('cash', 'card', 'online')",
        params![date],
        |row| row.get(0),
    )?)
}

pub fn misc_income_total(connection: &Connection, date: &str) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COALESCE(SUM(amount_paise), 0) FROM incomes WHERE received_on = ?1",
        params![date],
        |row| row.get(0),
    )?)
}

pub fn expense_total(connection: &Connection, date: &str) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COALESCE(SUM(amount_paise), 0) FROM expenses WHERE spent_on = ?1",
        params![date],
        |row| row.get(0),
    )?)
}

pub fn payroll_total(connection: &Connection, date: &str) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COALESCE(SUM(amount_paise), 0) FROM salary_payments WHERE paid_on = ?1",
        params![date],
        |row| row.get(0),
    )?)
}

pub fn open_shift_ids(connection: &Connection, date: &str) -> Result<Vec<i64>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id FROM shifts WHERE business_date = ?1 AND closed_at IS NULL ORDER BY id",
    )?;
    let ids = statement.query_map(params![date], |row| row.get(0))?;
    Ok(ids.collect::<Result<Vec<_>, _>>()?)
}

pub fn shifts(connection: &Connection, date: &str) -> Result<Vec<DailyShift>, AppError> {
    let mut statement = connection.prepare(
        "SELECT id, shift_type, opened_by, opening_cash_paise, \
         CASE WHEN closed_at IS NULL THEN 0 ELSE 1 END \
         FROM shifts WHERE business_date = ?1 ORDER BY id",
    )?;
    let rows = statement.query_map(params![date], |row| {
        Ok(DailyShift {
            id: row.get(0)?,
            shift_type: row.get(1)?,
            opened_by: row.get(2)?,
            opening_cash_paise: row.get(3)?,
            closed: row.get::<_, i64>(4)? != 0,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn first_shift_opened_by(
    connection: &Connection,
    date: &str,
) -> Result<Option<String>, AppError> {
    Ok(connection
        .query_row(
            "SELECT opened_by FROM shifts WHERE business_date = ?1 AND opened_by IS NOT NULL \
             ORDER BY id LIMIT 1",
            params![date],
            |row| row.get(0),
        )
        .optional()?)
}
