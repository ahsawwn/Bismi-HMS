use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::queue::{IssueToken, TokenStatus, VisitToken};

const COLUMNS: &str = "t.id, t.visit_id, v.patient_id, COALESCE(p.name, v.patient_name), \
    t.doctor_id, d.name, t.token_number, t.business_date, t.status, \
    t.called_at, t.completed_at, t.created_at";

const FROM: &str = "FROM visit_tokens t \
    JOIN visits v ON v.id = t.visit_id \
    JOIN doctors d ON d.id = t.doctor_id \
    LEFT JOIN patients p ON p.id = v.patient_id";

fn status(value: &str) -> Result<TokenStatus, AppError> {
    match value {
        "waiting" => Ok(TokenStatus::Waiting),
        "in_consult" => Ok(TokenStatus::InConsult),
        "done" => Ok(TokenStatus::Done),
        "skipped" => Ok(TokenStatus::Skipped),
        "cancelled" => Ok(TokenStatus::Cancelled),
        other => Err(AppError::InvariantViolated(format!(
            "unknown token status {other}"
        ))),
    }
}

/// How a token number is shown everywhere, for example `T-004`.
pub fn label(number: i64) -> String {
    format!("T-{number:03}")
}

/// SQL for the live token number of the visit aliased `v`; a cancelled token
/// no longer identifies anyone.
pub const VISIT_TOKEN_NUMBER: &str =
    "(SELECT t.token_number FROM visit_tokens t \
      WHERE t.visit_id = v.id AND t.status <> 'cancelled' ORDER BY t.id DESC LIMIT 1)";

fn map_row(row: &Row<'_>) -> rusqlite::Result<VisitToken> {
    let number: i64 = row.get(6)?;
    Ok(VisitToken {
        id: row.get(0)?,
        visit_id: row.get(1)?,
        patient_id: row.get(2)?,
        patient_name: row.get(3)?,
        doctor_id: row.get(4)?,
        doctor_name: row.get(5)?,
        token_number: number,
        token_label: label(number),
        business_date: row.get(7)?,
        status: status(&row.get::<_, String>(8)?).map_err(|error| {
            rusqlite::Error::FromSqlConversionFailure(
                8,
                rusqlite::types::Type::Text,
                Box::new(error),
            )
        })?,
        called_at: row.get(9)?,
        completed_at: row.get(10)?,
        created_at: row.get(11)?,
    })
}

pub fn find_by_id(connection: &Connection, id: i64) -> Result<Option<VisitToken>, AppError> {
    let sql = format!("SELECT {COLUMNS} {FROM} WHERE t.id = ?1");
    Ok(connection
        .query_row(&sql, params![id], map_row)
        .optional()?)
}

pub fn find_by_visit(
    connection: &Connection,
    visit_id: i64,
) -> Result<Option<VisitToken>, AppError> {
    let sql = format!("SELECT {COLUMNS} {FROM} WHERE t.visit_id = ?1");
    Ok(connection
        .query_row(&sql, params![visit_id], map_row)
        .optional()?)
}

pub fn list(
    connection: &Connection,
    business_date: &str,
    doctor_id: Option<i64>,
) -> Result<Vec<VisitToken>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} {FROM} WHERE t.business_date = ?1 \
         AND (?2 IS NULL OR t.doctor_id = ?2) \
         ORDER BY t.token_number"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![business_date, doctor_id], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Each doctor has a daily sequence derived from stored tokens. Cancelled and
/// skipped tokens keep their numbers, so they are never handed out again.
pub fn next_number(
    connection: &Connection,
    business_date: &str,
    doctor_id: i64,
) -> Result<i64, AppError> {
    let current: i64 = connection.query_row(
        "SELECT COALESCE(MAX(token_number), 0) FROM visit_tokens \
         WHERE business_date = ?1 AND doctor_id = ?2",
        params![business_date, doctor_id],
        |row| row.get(0),
    )?;
    Ok(current + 1)
}

pub fn issue(
    connection: &Connection,
    input: &IssueToken,
    token_number: i64,
) -> Result<VisitToken, AppError> {
    connection.execute(
        "INSERT INTO visit_tokens (visit_id, doctor_id, token_number, business_date, status) \
         VALUES (?1, ?2, ?3, ?4, 'waiting')",
        params![
            input.visit_id,
            input.doctor_id,
            token_number,
            input.business_date
        ],
    )?;
    find_by_id(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("created token".into()))
}

/// Compare-and-set prevents two doctors from calling the same token.
pub fn set_status(
    connection: &Connection,
    id: i64,
    from: TokenStatus,
    to: TokenStatus,
) -> Result<bool, AppError> {
    let now = if to == TokenStatus::InConsult || to == TokenStatus::Done {
        Some(chrono::Utc::now().to_rfc3339())
    } else {
        None
    };
    let changed = connection.execute(
        "UPDATE visit_tokens SET status = ?2, \
         called_at = CASE WHEN ?2 = 'in_consult' AND ?3 IS NOT NULL THEN ?3 ELSE called_at END, \
         completed_at = CASE WHEN ?2 = 'done' AND ?3 IS NOT NULL THEN ?3 ELSE completed_at END \
         WHERE id = ?1 AND status = ?4",
        params![id, to.as_str(), now, from.as_str()],
    )?;
    Ok(changed == 1)
}

pub fn find_waiting(
    connection: &Connection,
    business_date: &str,
    doctor_id: i64,
) -> Result<Option<VisitToken>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} {FROM} WHERE t.business_date = ?1 AND t.doctor_id = ?2 \
         AND t.status = 'waiting' ORDER BY t.token_number LIMIT 1"
    );
    Ok(connection
        .query_row(&sql, params![business_date, doctor_id], map_row)
        .optional()?)
}

pub fn find_in_consult(
    connection: &Connection,
    business_date: &str,
    doctor_id: i64,
) -> Result<Option<VisitToken>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} {FROM} WHERE t.business_date = ?1 AND t.doctor_id = ?2 \
         AND t.status = 'in_consult' ORDER BY t.token_number LIMIT 1"
    );
    Ok(connection
        .query_row(&sql, params![business_date, doctor_id], map_row)
        .optional()?)
}

/// Re-announces a token without changing its state.
pub fn touch_called_at(connection: &Connection, id: i64) -> Result<bool, AppError> {
    let now = chrono::Utc::now().to_rfc3339();
    Ok(connection.execute(
        "UPDATE visit_tokens SET called_at = ?2 WHERE id = ?1 AND status = 'in_consult'",
        params![id, now],
    )? == 1)
}
