//! The night window from settings. A night belongs to the evening it began:
//! anything before `close` counts as the previous day's night.

use chrono::{Duration, NaiveDate, NaiveDateTime, NaiveTime};
use rusqlite::Connection;

use crate::db::repositories::settings_repo;
use crate::errors::AppError;

/// Manual open/close is allowed this many minutes either side of the set time.
const WINDOW_MINUTES: i64 = 30;
/// The worker does not open a cycle in the last hour before closing time.
const LATE_OPEN_CUTOFF_MINUTES: i64 = 60;
/// After open time, a missing cycle is shown as a failed auto-open.
const MISSED_AFTER_MINUTES: i64 = 5;

#[derive(Debug, Clone, Copy)]
pub struct Schedule {
    pub open: NaiveTime,
    pub close: NaiveTime,
    pub auto_open: bool,
    pub auto_close: bool,
}

fn time(value: Option<String>, default: NaiveTime) -> NaiveTime {
    value
        .and_then(|text| NaiveTime::parse_from_str(text.trim(), "%H:%M").ok())
        .unwrap_or(default)
}

fn flag(value: Option<String>) -> bool {
    value.is_none_or(|text| text.trim() != "false")
}

impl Default for Schedule {
    fn default() -> Self {
        Self {
            open: NaiveTime::from_hms_opt(23, 0, 0).unwrap_or_default(),
            close: NaiveTime::from_hms_opt(8, 0, 0).unwrap_or_default(),
            auto_open: true,
            auto_close: true,
        }
    }
}

impl Schedule {
    pub fn load(connection: &Connection) -> Result<Self, AppError> {
        let fallback = Self::default();
        let get = |key: &str| settings_repo::get(connection, key);
        let open = time(get("night_pharmacy.open_time")?, fallback.open);
        let close = time(get("night_pharmacy.close_time")?, fallback.close);
        // The night must cross midnight; anything else falls back to 23:00 → 08:00.
        let (open, close) = if open > close {
            (open, close)
        } else {
            (fallback.open, fallback.close)
        };
        Ok(Self {
            open,
            close,
            auto_open: flag(get("night_pharmacy.auto_open_enabled")?),
            auto_close: flag(get("night_pharmacy.auto_close_enabled")?),
        })
    }

    /// The evening this moment's night started on.
    pub fn business_date(&self, at: NaiveDateTime) -> NaiveDate {
        if at.time() < self.close {
            at.date() - Duration::days(1)
        } else {
            at.date()
        }
    }

    pub fn in_night(&self, at: NaiveDateTime) -> bool {
        at.time() >= self.open || at.time() < self.close
    }

    fn near(at: NaiveDateTime, target: NaiveTime) -> bool {
        let minutes = (at.time() - target).num_minutes();
        // Handle the wrap at midnight (23:50 vs 00:10).
        let minutes = minutes.rem_euclid(24 * 60);
        minutes <= WINDOW_MINUTES || minutes >= 24 * 60 - WINDOW_MINUTES
    }

    pub fn in_open_window(&self, at: NaiveDateTime) -> bool {
        Self::near(at, self.open)
    }

    pub fn in_close_window(&self, at: NaiveDateTime) -> bool {
        Self::near(at, self.close)
    }

    /// When a cycle for `business_date` is due to close (the next morning).
    pub fn due_close(&self, business_date: &str) -> Result<NaiveDateTime, AppError> {
        let date = NaiveDate::parse_from_str(business_date, "%Y-%m-%d")
            .map_err(|_| AppError::Validation("bad business date".into()))?;
        Ok((date + Duration::days(1)).and_time(self.close))
    }

    /// The worker may open: inside the night, not in its last hour.
    pub fn should_auto_open(&self, at: NaiveDateTime) -> bool {
        let cutoff = self.close - Duration::minutes(LATE_OPEN_CUTOFF_MINUTES);
        self.auto_open && (at.time() >= self.open || at.time() < cutoff)
    }

    /// Start of the opening window of the night `at` belongs to (local stamp).
    /// Cycles opened from then on count as that night's.
    pub fn night_start(&self, at: NaiveDateTime) -> String {
        let start = self.business_date(at).and_time(self.open) - Duration::minutes(WINDOW_MINUTES);
        start.format("%Y-%m-%d %H:%M:%S").to_string()
    }

    pub fn open_missed(&self, at: NaiveDateTime) -> bool {
        let start = self.business_date(at).and_time(self.open);
        self.in_night(at) && at >= start + Duration::minutes(MISSED_AFTER_MINUTES)
    }

    pub fn next_open(&self, at: NaiveDateTime) -> NaiveDateTime {
        let today = at.date().and_time(self.open);
        if at < today {
            today
        } else {
            today + Duration::days(1)
        }
    }
}
