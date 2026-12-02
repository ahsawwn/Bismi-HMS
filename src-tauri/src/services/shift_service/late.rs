//! Lateness against the duty roster, worked out once when a shift opens.

use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use rusqlite::Connection;

use crate::db::repositories::{shift_repo::OpenStamp, shift_session_repo};
use crate::errors::AppError;

/// No roster (or a day off) means nothing to compare against: zero late.
/// Opening early is never negative.
pub fn stamp(
    connection: &Connection,
    user_id: i64,
    business_date: &str,
    now: NaiveDateTime,
) -> Result<OpenStamp, AppError> {
    let scheduled = shift_session_repo::roster_start(connection, user_id, business_date)?;
    let late_minutes = scheduled
        .as_deref()
        .and_then(|time| late_minutes(business_date, time, now))
        .unwrap_or(0);
    Ok(OpenStamp {
        user_id: Some(user_id),
        scheduled_start_time: scheduled,
        late_minutes,
    })
}

/// Minutes between the rostered start (local time) and `now`, floored at 0.
pub fn late_minutes(business_date: &str, start: &str, now: NaiveDateTime) -> Option<i64> {
    let date = NaiveDate::parse_from_str(business_date, "%Y-%m-%d").ok()?;
    let start = start.trim();
    let time = NaiveTime::parse_from_str(start, "%H:%M")
        .or_else(|_| NaiveTime::parse_from_str(start, "%H:%M:%S"))
        .ok()?;
    Some((now - date.and_time(time)).num_minutes().max(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(value: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M").expect("time")
    }

    #[test]
    fn counts_minutes_after_the_rostered_start_and_never_negative() {
        assert_eq!(late_minutes("2026-12-02", "09:00", at("2026-12-02 09:15")), Some(15));
        assert_eq!(late_minutes("2026-12-02", "09:00", at("2026-12-02 08:55")), Some(0));
        assert_eq!(late_minutes("2026-12-02", "09:00:00", at("2026-12-02 09:01")), Some(1));
        assert_eq!(late_minutes("2026-12-02", "nine", at("2026-12-02 09:15")), None);
    }
}
