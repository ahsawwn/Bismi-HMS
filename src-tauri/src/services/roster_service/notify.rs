//! Roster notification wording and timing. Every row goes through
//! `notification_worker::enqueue_or_merge`, which falls back to
//! `enqueue_and_broadcast` — never a direct `notification_queue` insert.

use std::path::Path;

use chrono::{Duration, Local, NaiveDate, NaiveTime, TimeZone, Utc};
use serde_json::json;

use crate::errors::AppError;
use crate::models::notification::NewNotification;
use crate::models::roster::RosterEntry;
use crate::services::events::EventBus;
use crate::services::notification_worker;

pub const KIND_NEW: &str = "roster_new";
pub const KIND_CHANGED: &str = "roster_changed";
pub const KIND_REMINDER: &str = "shift_reminder";
/// Repeated edits within this window update the pending row instead.
pub const MERGE_WINDOW_SECONDS: i64 = 10 * 60;

/// "Mon 30 Nov".
pub fn pretty_date(date: NaiveDate) -> String {
    date.format("%a %-d %b").to_string()
}

pub fn shift_label(shift_type: &str) -> &'static str {
    match shift_type {
        "morning" => "Morning",
        "evening" => "Evening",
        "night" => "Night",
        _ => "Off",
    }
}

/// "Morning shift · 08:00–14:00" or "Off day".
pub fn describe(entry: &RosterEntry) -> String {
    if entry.shift_type == "off" {
        return "Off day".into();
    }
    let times = match (&entry.start_time, &entry.end_time) {
        (Some(start), Some(end)) => format!(" · {start}–{end}"),
        (Some(start), None) => format!(" · {start}"),
        _ => String::new(),
    };
    format!("{} shift{times}", shift_label(&entry.shift_type))
}

/// 08:00 local on the day before `date`, as a SQLite UTC stamp; `None`
/// (deliver now) once that moment has passed.
pub fn schedule_for(date: NaiveDate) -> Option<String> {
    let eight = NaiveTime::from_hms_opt(8, 0, 0)?;
    let local = Local
        .from_local_datetime(&(date - Duration::days(1)).and_time(eight))
        .earliest()?;
    let utc = local.with_timezone(&Utc);
    (utc > Utc::now()).then(|| utc.format("%Y-%m-%d %H:%M:%S").to_string())
}

pub struct Message {
    pub user_id: i64,
    pub sender: Option<i64>,
    pub kind: &'static str,
    pub title: String,
    pub body: String,
    pub merge_key: String,
    pub scheduled_for: Option<String>,
    pub roster_date: String,
}

pub fn send(db_path: &Path, events: &EventBus, message: Message) -> Result<(), AppError> {
    let input = NewNotification {
        user_id: message.user_id,
        sender_user_id: message.sender,
        kind: message.kind.into(),
        title: message.title,
        body: message.body,
        payload: json!({ "mergeKey": message.merge_key, "rosterDate": message.roster_date }),
        scheduled_for: message.scheduled_for,
    };
    notification_worker::enqueue_or_merge(db_path, events, input, MERGE_WINDOW_SECONDS)?;
    Ok(())
}

/// The per-entry message for a single save (or a small bulk).
pub fn for_entry(
    user_id: i64,
    sender: i64,
    entry: &RosterEntry,
    is_new: bool,
    date: NaiveDate,
) -> Message {
    let kind = if is_new { KIND_NEW } else { KIND_CHANGED };
    let title = if is_new {
        "New duty roster"
    } else {
        "Roster changed"
    };
    Message {
        user_id,
        sender: Some(sender),
        kind,
        title: title.into(),
        body: format!("{}: {}", pretty_date(date), describe(entry)),
        merge_key: format!("date:{}", entry.roster_date),
        scheduled_for: schedule_for(date),
        roster_date: entry.roster_date.clone(),
    }
}

/// One message per staff member for a large bulk assignment.
pub fn for_week(user_id: i64, sender: i64, week_of: NaiveDate, first_future: NaiveDate) -> Message {
    Message {
        user_id,
        sender: Some(sender),
        kind: KIND_CHANGED,
        title: "Roster updated".into(),
        body: format!(
            "Your roster has been updated for the week of {}",
            pretty_date(week_of)
        ),
        merge_key: format!("week:{week_of}"),
        scheduled_for: schedule_for(first_future),
        roster_date: first_future.to_string(),
    }
}
