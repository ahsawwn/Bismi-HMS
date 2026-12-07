//! Wording shared by the Rust-built A4 documents.

use chrono::{Local, NaiveDateTime, TimeZone, Utc};

/// `visits.created_at` and similar SQLite stamps are UTC
/// (`datetime('now')`); printed documents show hospital local time.
/// Anything that does not parse is printed unchanged.
pub(super) fn local_stamp(utc: &str) -> String {
    NaiveDateTime::parse_from_str(utc, "%Y-%m-%d %H:%M:%S")
        .map(|naive| {
            Utc.from_utc_datetime(&naive)
                .with_timezone(&Local)
                .format("%Y-%m-%d %H:%M")
                .to_string()
        })
        .unwrap_or_else(|_| utc.to_owned())
}

/// Charge categories as staff say them, not as stored.
pub(super) fn category_label(category: &str) -> String {
    match category {
        "doctor_fee" => "Doctor fee".into(),
        "lab" => "Lab".into(),
        "pharmacy" => "Pharmacy".into(),
        "ipd" => "IPD".into(),
        "surgery" => "Surgery".into(),
        "ot_charges" => "OT charges".into(),
        "anesthesia" => "Anesthesia".into(),
        "other" => "Other".into(),
        other => other.replace('_', " "),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_stamps_are_shown_in_local_time() {
        let naive = NaiveDateTime::parse_from_str("2026-12-06 12:15:04", "%Y-%m-%d %H:%M:%S").unwrap();
        let expected = Utc.from_utc_datetime(&naive).with_timezone(&Local).format("%Y-%m-%d %H:%M").to_string();
        assert_eq!(local_stamp("2026-12-06 12:15:04"), expected);
        assert_eq!(local_stamp("not a date"), "not a date");
    }

    #[test]
    fn categories_read_as_words() {
        assert_eq!(category_label("doctor_fee"), "Doctor fee");
        assert_eq!(category_label("new_kind"), "new kind");
    }
}
