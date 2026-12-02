//! Night cycles, their movement history and the discrepancy figures.

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::night_pharmacy::{DiscrepancyLine, NightCycle, NightMovement};

/// Per item and cycle: received − dispensed − discarded − returned − on hand.
/// `returned` and `on hand` come from the batch rows, the rest from movements,
/// so stock that leaves a batch without a movement shows as a gap.
const LINES_SQL: &str = "SELECT c.id, c.business_date, n.id, n.name, \
       COALESCE(SUM(CASE WHEN m.kind = 'restock' THEN m.qty END), 0), \
       COALESCE(SUM(CASE WHEN m.kind = 'dispense' THEN m.qty END), 0), \
       COALESCE(SUM(CASE WHEN m.kind = 'discard' THEN m.qty END), 0), \
       COALESCE((SELECT SUM(s.returned_qty) FROM night_pharmacy_stock s \
                 WHERE s.cycle_id = c.id AND s.night_item_id = n.id), 0), \
       COALESCE((SELECT SUM(s.qty_remaining) FROM night_pharmacy_stock s \
                 WHERE s.cycle_id = c.id AND s.night_item_id = n.id), 0) \
     FROM night_pharmacy_movements m \
     JOIN night_pharmacy_cycles c ON c.id = m.cycle_id \
     JOIN night_pharmacy_items n ON n.id = m.night_item_id ";

const CYCLE_SQL: &str = "SELECT c.id, c.business_date, c.opened_at, uo.username, \
       c.opened_forced, c.closed_at, uc.username, c.closed_forced, c.status, \
       c.total_restock_paise, c.total_dispensed_paise, c.total_returned_paise, \
       c.total_discarded_paise, c.notes, \
       (SELECT COUNT(DISTINCT night_item_id) FROM night_pharmacy_stock WHERE cycle_id = c.id), \
       COALESCE((SELECT SUM(CASE kind WHEN 'restock' THEN qty WHEN 'dispense' THEN -qty \
                 WHEN 'discard' THEN -qty ELSE 0 END) FROM night_pharmacy_movements \
                 WHERE cycle_id = c.id), 0) \
       - COALESCE((SELECT SUM(returned_qty + qty_remaining) FROM night_pharmacy_stock \
                   WHERE cycle_id = c.id), 0) \
     FROM night_pharmacy_cycles c \
     LEFT JOIN users uo ON uo.id = c.opened_by \
     LEFT JOIN users uc ON uc.id = c.closed_by ";

fn map_cycle(row: &Row<'_>) -> rusqlite::Result<NightCycle> {
    Ok(NightCycle {
        id: row.get(0)?,
        business_date: row.get(1)?,
        opened_at: row.get(2)?,
        opened_by_name: row.get(3)?,
        opened_forced: row.get(4)?,
        closed_at: row.get(5)?,
        closed_by_name: row.get(6)?,
        closed_forced: row.get(7)?,
        status: row.get(8)?,
        total_restock_paise: row.get(9)?,
        total_dispensed_paise: row.get(10)?,
        total_returned_paise: row.get(11)?,
        total_discarded_paise: row.get(12)?,
        notes: row.get(13)?,
        restocked_items: row.get(14)?,
        gap_qty: row.get(15)?,
    })
}

pub fn find(connection: &Connection, id: i64) -> Result<Option<NightCycle>, AppError> {
    let sql = format!("{CYCLE_SQL} WHERE c.id = ?1");
    Ok(connection
        .query_row(&sql, params![id], map_cycle)
        .optional()?)
}

pub fn open_cycle(connection: &Connection) -> Result<Option<NightCycle>, AppError> {
    let sql = format!("{CYCLE_SQL} WHERE c.status = 'open' LIMIT 1");
    Ok(connection.query_row(&sql, [], map_cycle).optional()?)
}

pub fn last_closed(connection: &Connection) -> Result<Option<NightCycle>, AppError> {
    let sql = format!("{CYCLE_SQL} WHERE c.status = 'closed' ORDER BY c.closed_at DESC LIMIT 1");
    Ok(connection.query_row(&sql, [], map_cycle).optional()?)
}

/// Whether a cycle (open or closed) was opened at or after `since` (local stamp):
/// tonight's, when `since` is the start of tonight's opening window. A forced
/// daytime cycle opened earlier does not count.
pub fn ran_since(connection: &Connection, since: &str) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM night_pharmacy_cycles WHERE opened_at >= ?1 \
         AND status <> 'abandoned')",
        params![since],
        |row| row.get(0),
    )?)
}

pub fn list(connection: &Connection, from: &str, to: &str) -> Result<Vec<NightCycle>, AppError> {
    let sql = format!(
        "{CYCLE_SQL} WHERE c.business_date BETWEEN ?1 AND ?2 ORDER BY c.business_date DESC, c.id DESC"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![from, to], map_cycle)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn insert(
    connection: &Connection,
    business_date: &str,
    opened_at: &str,
    user_id: Option<i64>,
    forced: bool,
    notes: Option<&str>,
) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO night_pharmacy_cycles (business_date, opened_at, opened_by, opened_forced, notes) \
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![business_date, opened_at, user_id, forced, notes],
    )?;
    Ok(connection.last_insert_rowid())
}

/// Adds to one of the running totals.
pub fn add_total(
    connection: &Connection,
    id: i64,
    column: &str,
    paise: i64,
) -> Result<(), AppError> {
    let column = match column {
        "restock" => "total_restock_paise",
        "dispense" => "total_dispensed_paise",
        "return" => "total_returned_paise",
        _ => "total_discarded_paise",
    };
    connection.execute(
        &format!("UPDATE night_pharmacy_cycles SET {column} = {column} + ?2 WHERE id = ?1"),
        params![id, paise],
    )?;
    Ok(())
}

pub fn close(
    connection: &Connection,
    id: i64,
    closed_at: &str,
    user_id: Option<i64>,
    forced: bool,
    notes: Option<&str>,
) -> Result<(), AppError> {
    let updated = connection.execute(
        "UPDATE night_pharmacy_cycles SET status = 'closed', closed_at = ?2, closed_by = ?3, \
         closed_forced = ?4, notes = CASE WHEN ?5 IS NULL THEN notes \
           WHEN notes IS NULL THEN ?5 ELSE notes || char(10) || ?5 END \
         WHERE id = ?1 AND status = 'open'",
        params![id, closed_at, user_id, forced, notes],
    )?;
    if updated == 0 {
        return Err(AppError::Domain {
            code: "NO_NIGHT_CYCLE",
            message: "This night cycle is already closed".into(),
        });
    }
    Ok(())
}

pub fn movements(connection: &Connection, cycle_id: i64) -> Result<Vec<NightMovement>, AppError> {
    let mut statement = connection.prepare(
        "SELECT m.id, m.cycle_id, m.kind, m.night_item_id, n.name, s.batch_no, s.expiry_on, \
           m.qty, m.unit_price_paise, m.total_paise, m.visit_id, m.patient_name, \
           m.payment_method, m.notes, m.created_at, u.username \
         FROM night_pharmacy_movements m \
         JOIN night_pharmacy_items n ON n.id = m.night_item_id \
         LEFT JOIN night_pharmacy_stock s ON s.id = m.night_stock_id \
         LEFT JOIN users u ON u.id = m.created_by \
         WHERE m.cycle_id = ?1 ORDER BY m.id",
    )?;
    let rows = statement.query_map(params![cycle_id], |row| {
        Ok(NightMovement {
            id: row.get(0)?,
            cycle_id: row.get(1)?,
            kind: row.get(2)?,
            night_item_id: row.get(3)?,
            item_name: row.get(4)?,
            batch_no: row.get(5)?,
            expiry_on: row.get(6)?,
            qty: row.get(7)?,
            unit_price_paise: row.get(8)?,
            total_paise: row.get(9)?,
            visit_id: row.get(10)?,
            patient_name: row.get(11)?,
            payment_method: row.get(12)?,
            notes: row.get(13)?,
            created_at: row.get(14)?,
            user_name: row.get(15)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Discrepancy lines for one cycle (`cycle_id`) or a date range.
pub fn lines(
    connection: &Connection,
    cycle_id: Option<i64>,
    from: &str,
    to: &str,
) -> Result<Vec<DiscrepancyLine>, AppError> {
    let sql = format!(
        "{LINES_SQL} WHERE (?1 IS NOT NULL AND c.id = ?1) \
           OR (?1 IS NULL AND c.business_date BETWEEN ?2 AND ?3) \
         GROUP BY c.id, n.id ORDER BY c.business_date, c.id, n.name COLLATE NOCASE"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![cycle_id, from, to], |row| {
        let (received, dispensed, discarded, returned, on_hand): (i64, i64, i64, i64, i64) = (
            row.get(4)?,
            row.get(5)?,
            row.get(6)?,
            row.get(7)?,
            row.get(8)?,
        );
        Ok(DiscrepancyLine {
            cycle_id: row.get(0)?,
            business_date: row.get(1)?,
            night_item_id: row.get(2)?,
            item_name: row.get(3)?,
            received,
            dispensed,
            discarded,
            returned,
            on_hand,
            gap: received - dispensed - discarded - returned - on_hand,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}
