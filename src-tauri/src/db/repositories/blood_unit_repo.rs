//! Blood unit SQL: stock received from external banks and its status changes.
//! `days_to_expiry` is filled in by the service from today's local date.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::bloodbank::{BloodUnit, InventoryCell, ReceiveUnit, UnitFilter};

/// Statuses that are still on the shelf (not yet sent to a ward).
pub const IN_STOCK: &str = "('available','reserved','crossmatched')";

const COLUMNS: &str = "u.id, u.bag_number, u.blood_group, u.component, u.collected_on, u.expiry_on, \
    u.status, u.source_blood_bank, u.source_ref, u.received_at, ru.display_name, u.cost_paise, \
    u.notes, u.status_changed_at, u.status_reason";

const FROM: &str = "FROM blood_units u LEFT JOIN users ru ON ru.id = u.received_by";

fn map_row(row: &Row<'_>) -> rusqlite::Result<BloodUnit> {
    Ok(BloodUnit {
        id: row.get(0)?,
        bag_number: row.get(1)?,
        blood_group: row.get(2)?,
        component: row.get(3)?,
        collected_on: row.get(4)?,
        expiry_on: row.get(5)?,
        status: row.get(6)?,
        source_blood_bank: row.get(7)?,
        source_ref: row.get(8)?,
        received_at: row.get(9)?,
        received_by_name: row.get(10)?,
        cost_paise: Some(row.get(11)?),
        notes: row.get(12)?,
        status_changed_at: row.get(13)?,
        status_reason: row.get(14)?,
        days_to_expiry: 0,
    })
}

pub struct NewUnit<'a> {
    pub unit: &'a ReceiveUnit,
    pub expiry_on: &'a str,
    pub source_blood_bank: Option<&'a str>,
    pub source_ref: Option<&'a str>,
    pub received_by: i64,
}

pub fn insert(connection: &Connection, new: &NewUnit<'_>) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO blood_units (bag_number, blood_group, component, collected_on, expiry_on, \
         source_blood_bank, source_ref, received_by, cost_paise, notes) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            new.unit.bag_number.trim(),
            new.unit.blood_group,
            new.unit.component,
            new.unit.collected_on,
            new.expiry_on,
            new.source_blood_bank,
            new.source_ref,
            new.received_by,
            new.unit.cost_paise.unwrap_or(0),
            new.unit.notes.as_deref().map(str::trim).filter(|value| !value.is_empty()),
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

pub fn bag_exists(connection: &Connection, bag_number: &str) -> Result<bool, AppError> {
    Ok(connection
        .query_row(
            "SELECT 1 FROM blood_units WHERE bag_number = ?1 COLLATE NOCASE",
            params![bag_number.trim()],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

pub fn find(connection: &Connection, id: i64) -> Result<Option<BloodUnit>, AppError> {
    let sql = format!("SELECT {COLUMNS} {FROM} WHERE u.id = ?1");
    Ok(connection.query_row(&sql, params![id], map_row).optional()?)
}

pub fn list(connection: &Connection, filter: &UnitFilter) -> Result<Vec<BloodUnit>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} {FROM} \
         WHERE (?1 IS NULL OR u.blood_group = ?1) AND (?2 IS NULL OR u.component = ?2) \
           AND (?3 IS NULL OR u.status = ?3) AND (?4 IS NULL OR u.expiry_on >= ?4) \
           AND (?5 IS NULL OR u.expiry_on <= ?5) \
         ORDER BY u.expiry_on, u.id LIMIT 2000"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(
        params![
            filter.blood_group,
            filter.component,
            filter.status,
            filter.expiry_from,
            filter.expiry_to
        ],
        map_row,
    )?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Available, unexpired units of one component, soonest expiry first.
pub fn available(connection: &Connection, component: &str, today: &str) -> Result<Vec<BloodUnit>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} {FROM} WHERE u.status = 'available' AND u.component = ?1 \
           AND u.expiry_on >= ?2 ORDER BY u.expiry_on, u.id"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![component, today], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// In-stock units expiring between today and `until`, inclusive.
pub fn expiring(connection: &Connection, today: &str, until: &str) -> Result<Vec<BloodUnit>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} {FROM} WHERE u.status IN {IN_STOCK} \
           AND u.expiry_on >= ?1 AND u.expiry_on <= ?2 ORDER BY u.expiry_on, u.id"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![today, until], map_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// In-stock units whose expiry date has passed.
pub fn stale_ids(connection: &Connection, today: &str) -> Result<Vec<i64>, AppError> {
    let sql = format!("SELECT id FROM blood_units WHERE status IN {IN_STOCK} AND expiry_on < ?1");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![today], |row| row.get(0))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Compare-and-set: changes the status only from `from`. Returns whether it did.
pub fn set_status(
    connection: &Connection,
    id: i64,
    from: &str,
    to: &str,
    actor: Option<i64>,
    reason: Option<&str>,
) -> Result<bool, AppError> {
    let changed = connection.execute(
        "UPDATE blood_units SET status = ?3, status_changed_at = datetime('now'), \
         status_changed_by = ?4, status_reason = COALESCE(?5, status_reason) \
         WHERE id = ?1 AND status = ?2",
        params![id, from, to, actor, reason],
    )?;
    Ok(changed == 1)
}

pub fn inventory(connection: &Connection) -> Result<Vec<InventoryCell>, AppError> {
    let mut statement = connection.prepare(
        "SELECT blood_group, component, status, COUNT(*) FROM blood_units \
         GROUP BY blood_group, component, status ORDER BY blood_group, component, status",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(InventoryCell {
            blood_group: row.get(0)?,
            component: row.get(1)?,
            status: row.get(2)?,
            count: row.get(3)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Units received since `since_utc` (SQLite UTC stamp).
pub fn received_since(connection: &Connection, since_utc: &str) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(*) FROM blood_units WHERE received_at >= ?1",
        params![since_utc],
        |row| row.get(0),
    )?)
}
