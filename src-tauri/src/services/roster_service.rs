//! Duty rosters: one shift per staff member per day, plus the notifications
//! that tell staff about them. Notifications go through `notify::send`
//! (→ `notification_worker::enqueue_or_merge` → `enqueue_and_broadcast`).

use std::collections::HashMap;
use std::path::Path;

use chrono::{Duration, Local, NaiveDate, NaiveDateTime, NaiveTime};

use crate::db::{self, repositories::roster_repo};
use crate::errors::AppError;
use crate::models::notification::NewNotification;
use crate::models::roster::{
    BulkRosterInput, BulkRosterResult, RosterEntry, SaveRosterEntry, StaffRoster, SHIFT_TYPES,
};
use crate::models::user::SessionUser;
use crate::services::events::EventBus;
use crate::services::notification_worker;

mod notify;
#[cfg(test)]
mod tests;

const MAX_RANGE_DAYS: i64 = 62;
const MAX_NOTES: usize = 300;
/// A single call writing more rows than this sends one message per staff.
const BULK_BATCH_THRESHOLD: usize = 10;

fn today() -> NaiveDate {
    Local::now().date_naive()
}

fn parse_date(value: &str, field: &str) -> Result<NaiveDate, AppError> {
    NaiveDate::parse_from_str(value.trim(), "%Y-%m-%d")
        .map_err(|_| AppError::Validation(format!("{field} must be a YYYY-MM-DD date")))
}

fn parse_range(from: &str, to: &str) -> Result<(NaiveDate, NaiveDate), AppError> {
    let (from, to) = (parse_date(from, "from")?, parse_date(to, "to")?);
    if to < from {
        return Err(AppError::Validation(
            "The end date is before the start date".into(),
        ));
    }
    if (to - from).num_days() >= MAX_RANGE_DAYS {
        return Err(AppError::Validation(format!(
            "Choose at most {MAX_RANGE_DAYS} days"
        )));
    }
    Ok((from, to))
}

fn clean_time(value: Option<String>, field: &str) -> Result<Option<String>, AppError> {
    match value
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
    {
        None => Ok(None),
        Some(v) => NaiveTime::parse_from_str(&v, "%H:%M")
            .map(|t| Some(t.format("%H:%M").to_string()))
            .map_err(|_| AppError::Validation(format!("{field} must be HH:MM"))),
    }
}

/// Normalises shift type, times and notes. Off days carry no times.
fn normalise(mut input: SaveRosterEntry) -> Result<SaveRosterEntry, AppError> {
    input.shift_type = input.shift_type.trim().to_lowercase();
    if !SHIFT_TYPES.contains(&input.shift_type.as_str()) {
        return Err(AppError::Validation(
            "Shift must be morning, evening, night or off".into(),
        ));
    }
    input.roster_date = parse_date(&input.roster_date, "rosterDate")?.to_string();
    input.start_time = clean_time(input.start_time, "Start time")?;
    input.end_time = clean_time(input.end_time, "End time")?;
    if input.shift_type == "off" {
        input.start_time = None;
        input.end_time = None;
    } else if input.start_time.is_none() || input.end_time.is_none() {
        return Err(AppError::Validation(
            "Start and end times are required for a shift".into(),
        ));
    }
    input.notes = input
        .notes
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty());
    if input
        .notes
        .as_ref()
        .is_some_and(|n| n.chars().count() > MAX_NOTES)
    {
        return Err(AppError::Validation(format!(
            "Notes must be at most {MAX_NOTES} characters"
        )));
    }
    Ok(input)
}

fn same_shift(a: &RosterEntry, b: &SaveRosterEntry) -> bool {
    a.shift_type == b.shift_type
        && a.start_time == b.start_time
        && a.end_time == b.end_time
        && a.notes == b.notes
}

/// Active staff with their entries in `from..=to`, grouped for the week grid.
pub fn list_range(db_path: &Path, from: &str, to: &str) -> Result<Vec<StaffRoster>, AppError> {
    let (from, to) = parse_range(from, to)?;
    let connection = db::open(db_path)?;
    let mut by_staff: HashMap<i64, Vec<RosterEntry>> = HashMap::new();
    for entry in roster_repo::list_range(&connection, &from.to_string(), &to.to_string())? {
        by_staff.entry(entry.staff_id).or_default().push(entry);
    }
    Ok(roster_repo::active_staff(&connection)?
        .into_iter()
        .map(
            |(staff_id, staff_name, staff_role, has_account)| StaffRoster {
                entries: by_staff.remove(&staff_id).unwrap_or_default(),
                staff_id,
                staff_name,
                staff_role,
                has_account,
            },
        )
        .collect())
}

pub fn get_week_roster(db_path: &Path, from: &str) -> Result<Vec<StaffRoster>, AppError> {
    let start = parse_date(from, "from")?;
    list_range(
        db_path,
        &start.to_string(),
        &(start + Duration::days(6)).to_string(),
    )
}

/// The signed-in user's own entries; empty when no staff record is linked.
pub fn get_my_roster(
    db_path: &Path,
    user: &SessionUser,
    from: &str,
    to: &str,
) -> Result<Vec<RosterEntry>, AppError> {
    let (from, to) = parse_range(from, to)?;
    let Some(staff_id) = user.staff_id else {
        return Ok(Vec::new());
    };
    let connection = db::open(db_path)?;
    roster_repo::list_for_staff(&connection, staff_id, &from.to_string(), &to.to_string())
}

pub fn get_today_for_user(
    db_path: &Path,
    user: &SessionUser,
) -> Result<Option<RosterEntry>, AppError> {
    let Some(staff_id) = user.staff_id else {
        return Ok(None);
    };
    roster_repo::find_for(&db::open(db_path)?, staff_id, &today().to_string())
}

/// Create or update the (staff, date) entry. Today/future changes notify the
/// staff member's linked account; an unchanged save sends nothing.
pub fn save(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    input: SaveRosterEntry,
) -> Result<RosterEntry, AppError> {
    let input = normalise(input)?;
    let connection = db::open(db_path)?;
    if !roster_repo::staff_is_active(&connection, input.staff_id)? {
        return Err(AppError::NotFound(
            "Staff member not found or inactive".into(),
        ));
    }
    let previous = roster_repo::find_for(&connection, input.staff_id, &input.roster_date)?;
    let id = roster_repo::upsert(&connection, &input, actor.id)?;
    let entry = roster_repo::find(&connection, id)?
        .ok_or_else(|| AppError::NotFound("Roster entry not found".into()))?;
    let changed = previous.as_ref().is_none_or(|p| !same_shift(p, &input));
    let date = parse_date(&entry.roster_date, "rosterDate")?;
    if changed && date >= today() {
        if let Some(user_id) = roster_repo::user_for_staff(&connection, entry.staff_id)? {
            notify::send(
                db_path,
                events,
                notify::for_entry(user_id, actor.id, &entry, previous.is_none(), date),
            )?;
        }
    }
    Ok(entry)
}

/// Sets one shift for every chosen staff member on every day of the range.
/// Above `BULK_BATCH_THRESHOLD` rows, each person gets a single message.
pub fn bulk_assign(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    input: BulkRosterInput,
) -> Result<BulkRosterResult, AppError> {
    let (from, to) = parse_range(&input.from_date, &input.to_date)?;
    let mut staff_ids = input.staff_ids.clone();
    staff_ids.sort_unstable();
    staff_ids.dedup();
    if staff_ids.is_empty() {
        return Err(AppError::Validation(
            "Choose at least one staff member".into(),
        ));
    }
    let days: Vec<NaiveDate> = from.iter_days().take_while(|d| *d <= to).collect();
    let mut connection = db::open(db_path)?;
    let tx = connection.transaction()?;
    // (staff, user, entries written, previous rows) per person.
    let mut written: Vec<(i64, Vec<(RosterEntry, bool)>)> = Vec::new();
    for staff_id in &staff_ids {
        if !roster_repo::staff_is_active(&tx, *staff_id)? {
            return Err(AppError::NotFound(format!(
                "Staff #{staff_id} not found or inactive"
            )));
        }
        let mut rows = Vec::new();
        for day in &days {
            let save = normalise(SaveRosterEntry {
                staff_id: *staff_id,
                roster_date: day.to_string(),
                shift_type: input.shift_type.clone(),
                start_time: input.start_time.clone(),
                end_time: input.end_time.clone(),
                notes: input.notes.clone(),
            })?;
            let previous = roster_repo::find_for(&tx, *staff_id, &save.roster_date)?;
            if previous.as_ref().is_some_and(|p| same_shift(p, &save)) {
                continue;
            }
            let id = roster_repo::upsert(&tx, &save, actor.id)?;
            let entry = roster_repo::find(&tx, id)?
                .ok_or_else(|| AppError::NotFound("Roster entry".into()))?;
            rows.push((entry, previous.is_none()));
        }
        written.push((*staff_id, rows));
    }
    tx.commit()?;

    let total: usize = written.iter().map(|(_, rows)| rows.len()).sum();
    let mut notifications = 0;
    for (staff_id, rows) in &written {
        let future: Vec<&(RosterEntry, bool)> = rows
            .iter()
            .filter(|(e, _)| e.roster_date >= today().to_string())
            .collect();
        let Some(user_id) = (if future.is_empty() {
            None
        } else {
            roster_repo::user_for_staff(&connection, *staff_id)?
        }) else {
            continue;
        };
        if total > BULK_BATCH_THRESHOLD {
            let first = parse_date(&future[0].0.roster_date, "rosterDate")?;
            notify::send(
                db_path,
                events,
                notify::for_week(user_id, actor.id, from, first),
            )?;
            notifications += 1;
        } else {
            for (entry, is_new) in future {
                let date = parse_date(&entry.roster_date, "rosterDate")?;
                notify::send(
                    db_path,
                    events,
                    notify::for_entry(user_id, actor.id, entry, *is_new, date),
                )?;
                notifications += 1;
            }
        }
    }
    Ok(BulkRosterResult {
        entries: total,
        notifications,
    })
}

/// Admin-only (deletes are admin-only). Tells the person if the day was ahead.
pub fn delete(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    id: i64,
) -> Result<bool, AppError> {
    let connection = db::open(db_path)?;
    let Some(entry) = roster_repo::find(&connection, id)? else {
        return Ok(false);
    };
    roster_repo::delete(&connection, id)?;
    let date = parse_date(&entry.roster_date, "rosterDate")?;
    if date >= today() {
        if let Some(user_id) = roster_repo::user_for_staff(&connection, entry.staff_id)? {
            notify::send(
                db_path,
                events,
                notify::Message {
                    user_id,
                    sender: Some(actor.id),
                    kind: notify::KIND_CHANGED,
                    title: "Roster changed".into(),
                    body: format!(
                        "{}: your roster entry was removed",
                        notify::pretty_date(date)
                    ),
                    merge_key: format!("date:{}", entry.roster_date),
                    scheduled_for: None,
                    roster_date: entry.roster_date.clone(),
                },
            )?;
        }
    }
    Ok(true)
}

/// Worker entry point (every 15 min): see `send_shift_reminders_at`.
pub fn send_shift_reminders(db_path: &Path, events: &EventBus) -> Result<usize, AppError> {
    send_shift_reminders_at(db_path, events, Local::now().naive_local())
}

/// Enqueues a reminder for each working shift starting in (20, 35] minutes
/// that has none yet. The 15-minute window matches the 15-minute tick, so
/// every start time falls in exactly one scan; `reminder_sent_at` stops
/// repeats. Today and tomorrow are both scanned so a 00:15 night shift is
/// reminded at 23:45.
pub fn send_shift_reminders_at(
    db_path: &Path,
    events: &EventBus,
    now: NaiveDateTime,
) -> Result<usize, AppError> {
    let connection = db::open(db_path)?;
    let (today, tomorrow) = (
        now.date().to_string(),
        (now.date() + Duration::days(1)).to_string(),
    );
    let mut sent = 0;
    for entry in roster_repo::reminder_candidates(&connection, &[&today, &tomorrow])? {
        let Some(start) = entry
            .start_time
            .as_deref()
            .and_then(|t| NaiveTime::parse_from_str(t, "%H:%M").ok())
        else {
            continue;
        };
        let Ok(date) = NaiveDate::parse_from_str(&entry.roster_date, "%Y-%m-%d") else {
            continue;
        };
        let minutes_ahead = (date.and_time(start) - now).num_seconds();
        if minutes_ahead <= 20 * 60 || minutes_ahead > 35 * 60 {
            continue;
        }
        if let Some(user_id) = roster_repo::user_for_staff(&connection, entry.staff_id)? {
            let minutes = (minutes_ahead + 59) / 60;
            notification_worker::enqueue_and_broadcast(
                db_path,
                events,
                NewNotification {
                    user_id,
                    sender_user_id: None,
                    kind: notify::KIND_REMINDER.into(),
                    title: format!("Shift starts in {minutes} minutes"),
                    body: format!(
                        "{} shift · {}",
                        notify::shift_label(&entry.shift_type),
                        entry.start_time.clone().unwrap_or_default()
                    ),
                    payload: serde_json::json!({ "rosterId": entry.id, "rosterDate": entry.roster_date }),
                    scheduled_for: None,
                },
            )?;
            sent += 1;
        }
        // Marked even without a linked account so the row is not rescanned.
        roster_repo::mark_reminded(&connection, entry.id)?;
    }
    Ok(sent)
}
