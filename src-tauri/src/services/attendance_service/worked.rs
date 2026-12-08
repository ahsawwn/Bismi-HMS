//! Worked time today from `attendance_events`: check-in → check-out (or shift
//! close) stretches, minus pause → resume gaps, clipped to today (server local
//! day) and counted up to now while still working.

use chrono::{Duration, Local, NaiveDateTime, TimeZone, Utc};
use rusqlite::Connection;

use crate::db::repositories::attendance_event_repo;
use crate::errors::AppError;
use crate::models::qr_attendance::WorkedToday;

const STAMP: &str = "%Y-%m-%d %H:%M:%S";
/// How far before today's midnight to start reading, so a night shift that
/// began yesterday is known to be running.
const LOOKBACK_HOURS: i64 = 36;

fn parse(stamp: &str) -> Option<NaiveDateTime> {
    NaiveDateTime::parse_from_str(stamp, STAMP).ok()
}

/// Today's local midnight as a UTC stamp.
pub fn window_since() -> String {
    let midnight = Local::now().date_naive().and_hms_opt(0, 0, 0).expect("midnight");
    let utc = Local
        .from_local_datetime(&midnight)
        .earliest()
        .map(|local| local.with_timezone(&Utc).naive_utc())
        .unwrap_or_else(|| Utc::now().naive_utc() - Duration::hours(24));
    utc.format(STAMP).to_string()
}

/// Pure: walks `(event_type, event_at)` oldest first; `window_start` and `now`
/// are UTC stamps. Unmatched ends and repeated starts are ignored.
pub fn worked_from(events: &[(String, String)], window_start: &str, now: &str) -> WorkedToday {
    let (Some(window), Some(now_at)) = (parse(window_start), parse(now)) else {
        return WorkedToday { worked_minutes: 0, is_checked_in: false, is_paused: false, current_session_started_at: None };
    };
    let mut working = false;
    let mut paused = false;
    let mut start: Option<NaiveDateTime> = None;
    let mut stretches: Vec<(NaiveDateTime, NaiveDateTime)> = Vec::new();
    for (kind, at) in events {
        let Some(at) = parse(at) else { continue };
        match kind.as_str() {
            "check_in" if !working => {
                working = true;
                paused = false;
                start = Some(at);
            }
            "pause" if working && !paused => {
                stretches.extend(start.take().map(|begun| (begun, at)));
                paused = true;
            }
            "resume" if working && paused => {
                paused = false;
                start = Some(at);
            }
            "check_out" | "shift_close" if working => {
                if !paused {
                    stretches.extend(start.take().map(|begun| (begun, at)));
                }
                working = false;
                paused = false;
                start = None;
            }
            _ => {}
        }
    }
    let running = if working && !paused { start } else { None };
    stretches.extend(running.map(|begun| (begun, now_at)));
    let seconds: i64 = stretches
        .iter()
        .map(|(from, to)| ((*to).min(now_at) - (*from).max(window)).num_seconds().max(0))
        .sum();
    WorkedToday {
        worked_minutes: seconds / 60,
        is_checked_in: working,
        is_paused: working && paused,
        current_session_started_at: running.map(|at| at.format(STAMP).to_string()),
    }
}

pub fn worked_today_in(connection: &Connection, user_id: i64) -> Result<WorkedToday, AppError> {
    let window = window_since();
    let since = parse(&window)
        .map(|at| (at - Duration::hours(LOOKBACK_HOURS)).format(STAMP).to_string())
        .unwrap_or_else(|| window.clone());
    let events = attendance_event_repo::since(connection, user_id, &since)?;
    let now = Utc::now().naive_utc().format(STAMP).to_string();
    Ok(worked_from(&events, &window, &now))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn events(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter().map(|(kind, at)| ((*kind).into(), (*at).into())).collect()
    }

    #[test]
    fn pause_gap_is_not_worked() {
        // 09:00 in, 13:00 pause, 14:00 resume, 18:00 shift close = 4 h + 4 h.
        let day = events(&[
            ("check_in", "2026-12-08 09:00:00"),
            ("pause", "2026-12-08 13:00:00"),
            ("resume", "2026-12-08 14:00:00"),
            ("shift_close", "2026-12-08 18:00:00"),
        ]);
        let worked = worked_from(&day, "2026-12-08 00:00:00", "2026-12-08 20:00:00");
        assert_eq!(worked.worked_minutes, 480);
        assert!(!worked.is_checked_in);
    }

    #[test]
    fn running_stretch_counts_up_to_now_and_clips_to_today() {
        let night = events(&[("check_in", "2026-12-07 22:00:00")]);
        let worked = worked_from(&night, "2026-12-08 00:00:00", "2026-12-08 02:30:00");
        assert_eq!(worked.worked_minutes, 150);
        assert!(worked.is_checked_in);
        assert_eq!(worked.current_session_started_at.as_deref(), Some("2026-12-07 22:00:00"));
    }

    #[test]
    fn paused_now_and_check_out_while_paused() {
        let day = events(&[("check_in", "2026-12-08 08:00:00"), ("pause", "2026-12-08 09:00:00")]);
        let worked = worked_from(&day, "2026-12-08 00:00:00", "2026-12-08 12:00:00");
        assert_eq!((worked.worked_minutes, worked.is_paused), (60, true));
        let mut out = day.clone();
        out.push(("check_out".into(), "2026-12-08 10:00:00".into()));
        out.push(("check_in".into(), "2026-12-08 11:00:00".into()));
        let worked = worked_from(&out, "2026-12-08 00:00:00", "2026-12-08 11:30:00");
        assert_eq!((worked.worked_minutes, worked.is_paused), (90, false));
    }
}
