//! Night pharmacy: a time-based 23:00 → 08:00 cycle, not a business shift.
//! Opening a cycle moves stock from the main pharmacy into night batches
//! (`open::open_cycle`); closing returns what is left to the same main item
//! and discards expired batches (`close::close_cycle`). Every dispense needs an
//! open cycle. The worker (`worker::run`) opens and closes on schedule.
//! Every function takes `now` (local time) so the schedule can be tested.

use std::path::Path;

use chrono::{Local, NaiveDateTime};
use rusqlite::Connection;

use crate::db::{
    self,
    repositories::{night_cycle_repo, night_item_repo, night_stock_repo},
};
use crate::errors::AppError;
use crate::models::night_pharmacy::{
    CycleDetail, DiscrepancyLine, NightCandidate, NightCycle, NightItem, NightStatus, NightStock,
};

mod close;
mod discard;
mod dispense;
mod items;
mod open;
mod report;
mod schedule;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_cycle;
pub mod worker;

pub use close::{close_cycle, close_cycle_at};
pub use discard::discard_expired;
pub use dispense::dispense;
#[cfg(test)]
use dispense::dispense_at;
pub use items::{create_item, import_items, update_item};
pub use open::{open_cycle, open_cycle_at};
pub use report::night_pharmacy_report;
pub use schedule::Schedule;

/// Who did it: `id` goes on night rows (none for the worker), `name` on the audit log.
#[derive(Clone, Copy)]
pub struct Actor<'a> {
    pub id: Option<i64>,
    pub name: &'a str,
}

/// The worker's identity on audit rows.
pub const SYSTEM: Actor<'static> = Actor {
    id: None,
    name: "system",
};

pub fn now() -> NaiveDateTime {
    Local::now().naive_local()
}

fn stamp(at: NaiveDateTime) -> String {
    at.format("%Y-%m-%d %H:%M:%S").to_string()
}

fn day(at: NaiveDateTime) -> String {
    at.format("%Y-%m-%d").to_string()
}

fn domain(code: &'static str, message: impl Into<String>) -> AppError {
    AppError::Domain {
        code,
        message: message.into(),
    }
}

fn require_open(connection: &Connection) -> Result<NightCycle, AppError> {
    night_cycle_repo::open_cycle(connection)?
        .ok_or_else(|| domain("NO_NIGHT_CYCLE", "No night cycle open"))
}

fn load_cycle(connection: &Connection, id: i64) -> Result<NightCycle, AppError> {
    night_cycle_repo::find(connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("night cycle {id}")))
}

pub fn status(db_path: &Path) -> Result<NightStatus, AppError> {
    status_at(db_path, now())
}

pub fn status_at(db_path: &Path, at: NaiveDateTime) -> Result<NightStatus, AppError> {
    let connection = db::open(db_path)?;
    let schedule = Schedule::load(&connection)?;
    let cycle = night_cycle_repo::open_cycle(&connection)?;
    let ran_tonight = night_cycle_repo::ran_since(&connection, &schedule.night_start(at))?;
    Ok(NightStatus {
        now: stamp(at),
        next_close_at: cycle
            .as_ref()
            .map(|c| schedule.due_close(&c.business_date))
            .transpose()?
            .map(stamp),
        last_closed: night_cycle_repo::last_closed(&connection)?,
        open_time: schedule.open.format("%H:%M").to_string(),
        close_time: schedule.close.format("%H:%M").to_string(),
        auto_open_enabled: schedule.auto_open,
        auto_close_enabled: schedule.auto_close,
        in_night_window: schedule.in_night(at),
        can_open_now: schedule.in_open_window(at),
        can_close_now: schedule.in_close_window(at),
        next_open_at: stamp(schedule.next_open(at)),
        auto_open_missed: cycle.is_none() && !ran_tonight && schedule.open_missed(at),
        ran_tonight,
        cycle,
    })
}

/// The night list with the open cycle's stock and batches.
pub fn stock(db_path: &Path) -> Result<NightStock, AppError> {
    let at = now();
    let connection = db::open(db_path)?;
    let today = day(at);
    let cycle = night_cycle_repo::open_cycle(&connection)?;
    let batches = match &cycle {
        Some(cycle) => night_stock_repo::list(&connection, &today, cycle.id, None)?,
        None => Vec::new(),
    };
    Ok(NightStock {
        cycle_id: cycle.map(|c| c.id),
        items: night_item_repo::list(&connection, &today, false)?,
        batches,
    })
}

pub fn list_items(db_path: &Path) -> Result<Vec<NightItem>, AppError> {
    night_item_repo::list(&db::open(db_path)?, &day(now()), false)
}

pub fn list_candidates(db_path: &Path) -> Result<Vec<NightCandidate>, AppError> {
    night_item_repo::candidates(&db::open(db_path)?)
}

pub fn list_cycles(db_path: &Path, from: &str, to: &str) -> Result<Vec<NightCycle>, AppError> {
    let (from, to) = report::range(from, to)?;
    night_cycle_repo::list(&db::open(db_path)?, &from, &to)
}

pub fn cycle_detail(db_path: &Path, id: i64) -> Result<CycleDetail, AppError> {
    let connection = db::open(db_path)?;
    Ok(CycleDetail {
        cycle: load_cycle(&connection, id)?,
        movements: night_cycle_repo::movements(&connection, id)?,
        lines: night_cycle_repo::lines(&connection, Some(id), "", "")?,
    })
}

/// Every item line in the range; a clean cycle has `gap == 0` on each.
pub fn discrepancies(
    db_path: &Path,
    from: &str,
    to: &str,
) -> Result<Vec<DiscrepancyLine>, AppError> {
    let (from, to) = report::range(from, to)?;
    night_cycle_repo::lines(&db::open(db_path)?, None, &from, &to)
}
