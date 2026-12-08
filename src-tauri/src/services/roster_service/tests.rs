use chrono::{Duration, Local, NaiveDateTime};

use super::*;
use crate::models::user::Role;
use crate::services::events::AppEvent;
use crate::services::notification_worker::deliver_due;

fn setup(staff: usize) -> std::path::PathBuf {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-roster-{unique}.db"));
    db::run_migrations(&path).expect("migrations");
    let connection = db::open(&path).expect("open");
    connection
        .execute(
            "INSERT INTO users (id, username, display_name, password_hash, role) \
             VALUES (1, 'desk', 'Desk', 'hash', 'reception')",
            [],
        )
        .expect("desk user");
    for i in 1..=staff {
        let id = i as i64;
        connection
            .execute(
                "INSERT INTO staff (id, name, role) VALUES (?1, ?2, 'nurse')",
                rusqlite::params![id, format!("Nurse {i:02}")],
            )
            .expect("staff");
        connection
            .execute(
                "INSERT INTO users (id, username, display_name, password_hash, role, staff_id) \
                 VALUES (?1, ?2, ?2, 'hash', 'reception', ?3)",
                rusqlite::params![100 + id, format!("nurse{i}"), id],
            )
            .expect("linked user");
    }
    path
}

fn desk() -> SessionUser {
    SessionUser::test_as(1, "desk", "Desk", Role::Reception, None)
}

fn count(path: &Path, sql: &str) -> i64 {
    db::open(path)
        .expect("open")
        .query_row(sql, [], |row| row.get(0))
        .expect("count")
}

fn entry(staff_id: i64, date: NaiveDate, shift: &str, start: Option<&str>) -> SaveRosterEntry {
    SaveRosterEntry {
        staff_id,
        roster_date: date.to_string(),
        shift_type: shift.into(),
        start_time: start.map(Into::into),
        end_time: start.map(|_| "20:00".into()),
        notes: None,
    }
}

#[test]
fn saving_tomorrow_enqueues_one_roster_notification_for_the_linked_user() {
    let path = setup(1);
    let bus = EventBus::new();
    let tomorrow = today() + Duration::days(1);
    save(
        &path,
        &bus,
        &desk(),
        entry(1, tomorrow, "morning", Some("08:00")),
    )
    .expect("save");

    let (user, kind, scheduled): (i64, String, String) = db::open(&path)
        .expect("open")
        .query_row(
            "SELECT user_id, kind, scheduled_for FROM notification_queue",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .expect("row");
    assert_eq!((user, kind.as_str()), (101, notify::KIND_NEW));
    // Due at 08:00 local today (the day before), or now if that has passed.
    let expected = notify::schedule_for(tomorrow);
    match expected {
        Some(stamp) => assert_eq!(scheduled, stamp),
        None => assert!(scheduled <= chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string()),
    }

    // An identical save is not a change; a different one merges into the row.
    save(
        &path,
        &bus,
        &desk(),
        entry(1, tomorrow, "morning", Some("08:00")),
    )
    .expect("same");
    save(
        &path,
        &bus,
        &desk(),
        entry(1, tomorrow, "evening", Some("14:00")),
    )
    .expect("changed");
    assert_eq!(
        count(
            &path,
            "SELECT COUNT(*) FROM notification_queue WHERE kind = 'roster_new'"
        ),
        1
    );
    assert_eq!(
        count(
            &path,
            "SELECT COUNT(*) FROM notification_queue WHERE kind = 'roster_changed'"
        ),
        1
    );
    std::fs::remove_file(path).ok();
}

#[test]
fn bulk_week_for_fifteen_staff_sends_fifteen_notifications_and_dedupes_repeats() {
    let path = setup(15);
    let bus = EventBus::new();
    let from = today() + Duration::days(1);
    let input = BulkRosterInput {
        staff_ids: (1..=15).collect(),
        from_date: from.to_string(),
        to_date: (from + Duration::days(6)).to_string(),
        shift_type: "night".into(),
        start_time: Some("20:00".into()),
        end_time: Some("08:00".into()),
        notes: None,
    };
    let result = bulk_assign(&path, &bus, &desk(), input.clone()).expect("bulk");
    assert_eq!((result.entries, result.notifications), (105, 15));
    assert_eq!(count(&path, "SELECT COUNT(*) FROM duty_rosters"), 105);

    // Re-assigning the same week with a change updates the 15 pending rows.
    let again = BulkRosterInput {
        shift_type: "morning".into(),
        ..input
    };
    assert_eq!(
        bulk_assign(&path, &bus, &desk(), again)
            .expect("again")
            .notifications,
        15
    );
    assert_eq!(count(&path, "SELECT COUNT(*) FROM notification_queue"), 15);
    let week = get_week_roster(&path, &from.to_string()).expect("week");
    assert_eq!(week.len(), 15);
    assert!(week.iter().all(|s| s.entries.len() == 7 && s.has_account));
    std::fs::remove_file(path).ok();
}

#[test]
fn shift_reminder_is_sent_once_for_a_shift_thirty_minutes_away() {
    let path = setup(1);
    let bus = EventBus::new();
    let mut receiver = bus.subscribe();
    // A fixed clock keeps the test independent of the wall time.
    let now =
        NaiveDateTime::parse_from_str("2030-03-04 07:30:00", "%Y-%m-%d %H:%M:%S").expect("now");
    let date = now.date();
    save(
        &path,
        &bus,
        &desk(),
        entry(1, date, "morning", Some("08:00")),
    )
    .expect("save");
    while receiver.try_recv().is_ok() {}

    assert_eq!(send_shift_reminders_at(&path, &bus, now).expect("scan"), 1);
    let AppEvent::Notification {
        user_id,
        kind,
        title,
        ..
    } = receiver.try_recv().expect("pushed")
    else {
        panic!("expected a notification event");
    };
    assert_eq!(
        (user_id, kind.as_str(), title.as_str()),
        (101, "shift_reminder", "Shift starts in 30 minutes")
    );
    // The next scans never repeat it.
    assert_eq!(
        send_shift_reminders_at(&path, &bus, now).expect("rescan"),
        0
    );
    assert_eq!(deliver_due(&path, &bus).expect("worker"), 0);
    assert_eq!(
        count(
            &path,
            "SELECT COUNT(*) FROM duty_rosters WHERE reminder_sent_at IS NOT NULL"
        ),
        1
    );
    std::fs::remove_file(path).ok();
}

#[test]
fn off_days_and_far_shifts_are_not_reminded_and_validation_holds() {
    let path = setup(2);
    let bus = EventBus::new();
    let now = Local::now().naive_local();
    let date = now.date() + Duration::days(3);
    save(&path, &bus, &desk(), entry(1, date, "off", Some("08:00"))).expect("off");
    let off = get_my_roster(
        &path,
        &SessionUser {
            staff_id: Some(1),
            ..desk()
        },
        &date.to_string(),
        &date.to_string(),
    )
    .expect("mine");
    assert_eq!(off[0].start_time, None);
    assert_eq!(send_shift_reminders_at(&path, &bus, now).expect("scan"), 0);
    assert!(save(&path, &bus, &desk(), entry(2, date, "morning", None)).is_err());
    assert!(save(&path, &bus, &desk(), entry(2, date, "lunch", Some("08:00"))).is_err());
    assert!(get_my_roster(&path, &desk(), "2030-01-01", "2030-01-02")
        .expect("unlinked")
        .is_empty());
    std::fs::remove_file(path).ok();
}
