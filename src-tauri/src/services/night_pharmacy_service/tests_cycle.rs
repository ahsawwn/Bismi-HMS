//! Schedule, open, close, worker and discrepancy tests.

use chrono::Duration;
use rusqlite::params;

use super::tests::*;
use super::worker::{tick, Tick};
use super::*;
use crate::models::night_pharmacy::{DispenseLine, DispenseNight};
use crate::models::report::DateRange;
use crate::services::events::EventBus;

fn sell(path: &std::path::Path, item: i64, qty: i64) {
    let input = DispenseNight {
        items: vec![DispenseLine {
            night_item_id: item,
            qty,
            night_stock_id: None,
        }],
        visit_id: None,
        patient_name: Some("Walk-in".into()),
        payment_method: None,
        notes: None,
    };
    dispense_at(path, input, ME, small_hours()).expect("dispense");
}

#[test]
fn a_night_belongs_to_the_evening_it_started() {
    let schedule = Schedule::default();
    assert_eq!(schedule.business_date(evening()), today());
    assert_eq!(schedule.business_date(small_hours()), today());
    assert_eq!(
        schedule.business_date(morning()),
        today() + Duration::days(1)
    );
    assert!(schedule.in_night(small_hours()) && !schedule.in_night(morning()));
    assert!(
        schedule.in_open_window(at(today(), 22, 30))
            && !schedule.in_open_window(at(today(), 22, 29))
    );
    assert!(schedule.in_open_window(at(today() + Duration::days(1), 0, 0) - Duration::minutes(31)));
    assert!(
        schedule.in_close_window(at(today(), 7, 30))
            && !schedule.in_close_window(at(today(), 8, 31))
    );
}

#[test]
fn opening_pulls_each_item_up_to_par_from_its_main_batch() {
    let path = test_db();
    let main = main_item(&path, "Adrenaline", 30, Some(200));
    let item = night_item(&path, main, "Adrenaline", 10);
    let outcome = open_cycle_at(&path, ME, false, false, None, evening()).expect("open");
    assert!(outcome.warnings.is_empty(), "{:?}", outcome.warnings);
    assert_eq!(main_stock(&path, main), 20);
    let batches = night_stock_repo::list(
        &db::open(&path).unwrap(),
        &iso(today()),
        outcome.cycle.id,
        None,
    )
    .unwrap();
    assert_eq!(batches.len(), 1);
    let batch = &batches[0];
    assert_eq!(
        (
            batch.batch_no.as_str(),
            batch.qty_received,
            batch.night_item_id
        ),
        ("MB-Adrenaline", 10, item)
    );
    assert_eq!(batch.expiry_on, iso(today() + Duration::days(200)));
    assert_eq!(batch.source_pharmacy_item_id, Some(main));
    assert_eq!(outcome.cycle.total_restock_paise, 10 * 15_000);
    assert_eq!(outcome.cycle.business_date, iso(today()));
}

#[test]
fn opening_skips_items_it_cannot_restock_and_says_why() {
    let path = test_db();
    let no_batch = main_item(&path, "Plain", 30, None);
    let expired = main_item(&path, "Stale", 30, Some(-1));
    let short = main_item(&path, "Scarce", 3, Some(100));
    night_item(&path, no_batch, "Plain", 5);
    night_item(&path, expired, "Stale", 5);
    night_item(&path, short, "Scarce", 5);
    let outcome = open_cycle_at(&path, ME, false, false, None, evening()).expect("open");
    let text = outcome.warnings.join("\n");
    assert!(
        text.contains("Plain: not restocked — main pharmacy item has no batch number"),
        "{text}"
    );
    assert!(
        text.contains("Stale: not restocked — main pharmacy batch has expired"),
        "{text}"
    );
    assert!(text.contains("Scarce: only 3 of 5"), "{text}");
    assert_eq!(
        (
            main_stock(&path, no_batch),
            main_stock(&path, expired),
            main_stock(&path, short)
        ),
        (30, 30, 0)
    );
}

#[test]
fn one_cycle_a_night_and_only_in_the_window_unless_forced() {
    let path = test_db();
    let main = main_item(&path, "Tramadol", 30, Some(200));
    night_item(&path, main, "Tramadol", 5);
    let midday = at(today(), 13, 0);
    assert_eq!(
        code(open_cycle_at(&path, ME, false, false, None, midday).unwrap_err()),
        "OUTSIDE_NIGHT_WINDOW"
    );
    open_tonight(&path);
    assert_eq!(
        code(open_cycle_at(&path, ME, false, false, None, evening()).unwrap_err()),
        "NIGHT_CYCLE_OPEN"
    );
    close_cycle_at(&path, ME, false, false, None, morning()).expect("close");
    let again = open_cycle_at(&path, ME, false, false, None, at(today(), 23, 20)).unwrap_err();
    assert_eq!(code(again), "NIGHT_CYCLE_ALREADY_RAN");
    // An admin may force a daytime cycle; it warns that the main pharmacy is open.
    let forced = open_cycle_at(
        &path,
        ME,
        true,
        false,
        None,
        at(today() + Duration::days(1), 13, 0),
    )
    .expect("forced");
    assert!(forced.cycle.opened_forced);
    assert!(forced
        .warnings
        .iter()
        .any(|w| w.contains("main pharmacy is normally open")));
}

#[test]
fn closing_returns_the_rest_and_discards_what_expired_overnight() {
    let path = test_db();
    let good = main_item(&path, "Paracetamol", 40, Some(200));
    let tonight = main_item(&path, "Insulin", 40, Some(0));
    let good_item = night_item(&path, good, "Paracetamol", 10);
    night_item(&path, tonight, "Insulin", 4);
    let opened = open_cycle_at(&path, ME, false, false, None, evening()).expect("open");
    assert!(opened.warnings.iter().any(|w| w.contains("expires today")));
    sell(&path, good_item, 3);

    let refused = close_cycle_at(&path, ME, false, false, None, small_hours()).unwrap_err();
    assert_eq!(code(refused), "OUTSIDE_NIGHT_WINDOW");
    let closed = close_cycle_at(
        &path,
        ME,
        false,
        false,
        Some("quiet night".into()),
        morning(),
    )
    .expect("close");
    assert_eq!(
        main_stock(&path, good),
        40 - 3,
        "received - dispensed went back"
    );
    assert_eq!(
        main_stock(&path, tonight),
        36,
        "expired units are not returned"
    );
    let cycle = closed.cycle;
    assert_eq!(cycle.status, "closed");
    assert_eq!(cycle.total_dispensed_paise, 3 * 15_000);
    assert_eq!(cycle.total_returned_paise, 7 * 15_000);
    assert_eq!(cycle.total_discarded_paise, 4 * 15_000);
    assert_eq!(cycle.gap_qty, 0);
    assert!(closed
        .warnings
        .iter()
        .any(|w| w.contains("Insulin: 4 expired")));
    assert!(discrepancies(&path, &iso(today()), &iso(today()))
        .unwrap()
        .iter()
        .all(|l| l.gap == 0));
    let refused = dispense_at(
        &path,
        DispenseNight {
            items: vec![DispenseLine {
                night_item_id: good_item,
                qty: 1,
                night_stock_id: None,
            }],
            visit_id: None,
            patient_name: Some("Late".into()),
            payment_method: None,
            notes: None,
        },
        ME,
        small_hours(),
    );
    assert_eq!(code(refused.unwrap_err()), "NO_NIGHT_CYCLE");
}

#[test]
fn forced_early_close_returns_everything_and_warns() {
    let path = test_db();
    let main = main_item(&path, "Midazolam", 12, Some(200));
    night_item(&path, main, "Midazolam", 6);
    open_tonight(&path);
    assert_eq!(main_stock(&path, main), 6);
    let outcome =
        close_cycle_at(&path, ME, true, false, None, small_hours()).expect("forced close");
    assert!(outcome.cycle.closed_forced);
    assert!(outcome.warnings.iter().any(|w| w.contains("Closed early")));
    assert_eq!(main_stock(&path, main), 12);
}

#[test]
fn missing_stock_shows_up_as_a_gap() {
    let path = test_db();
    let main = main_item(&path, "Morphine", 20, Some(200));
    let item = night_item(&path, main, "Morphine", 5);
    let cycle = open_tonight(&path);
    sell(&path, item, 1);
    // Two ampoules leave the cupboard without a record.
    db::open(&path)
        .unwrap()
        .execute(
            "UPDATE night_pharmacy_stock SET qty_remaining = qty_remaining - 2 WHERE cycle_id = ?1",
            params![cycle.id],
        )
        .unwrap();
    close_cycle_at(&path, ME, false, false, None, morning()).expect("close");
    let lines = discrepancies(&path, &iso(today()), &iso(today())).unwrap();
    assert_eq!(lines.len(), 1);
    let line = &lines[0];
    assert_eq!(
        (line.received, line.dispensed, line.returned, line.gap),
        (5, 1, 2, 2)
    );
    assert_eq!(cycle_detail(&path, cycle.id).unwrap().cycle.gap_qty, 2);
    assert_eq!(main_stock(&path, main), 15 + 2);
    let dir = std::env::temp_dir().join(format!("bismi-night-report-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let range = DateRange {
        start_date: iso(today()),
        end_date: iso(today()),
    };
    let pdf = report::night_pharmacy_report_in(&path, range, Some(&dir)).expect("report");
    assert!(pdf.is_file());
}

#[test]
fn worker_opens_at_night_closes_in_the_morning_and_never_reopens() {
    let path = test_db();
    let main = main_item(&path, "Furosemide", 20, Some(200));
    night_item(&path, main, "Furosemide", 5);
    let bus = EventBus::new();
    assert_eq!(tick(&path, &bus, at(today(), 22, 55)).unwrap(), Tick::Idle);
    let Tick::Opened(id) = tick(&path, &bus, evening()).unwrap() else {
        panic!("should open")
    };
    assert_eq!(tick(&path, &bus, at(today(), 23, 5)).unwrap(), Tick::Idle);
    assert_eq!(
        tick(&path, &bus, at(today() + Duration::days(1), 7, 55)).unwrap(),
        Tick::Idle
    );
    assert_eq!(tick(&path, &bus, morning()).unwrap(), Tick::Closed(id));
    assert_eq!(main_stock(&path, main), 20);
    assert_eq!(
        tick(&path, &bus, morning() + Duration::minutes(5)).unwrap(),
        Tick::Idle
    );

    // An admin force-closes the next night early: the worker does not reopen it.
    let next = evening() + Duration::days(1);
    assert!(matches!(tick(&path, &bus, next).unwrap(), Tick::Opened(_)));
    close_cycle_at(&path, ME, true, false, None, next + Duration::hours(2)).expect("force close");
    assert_eq!(
        tick(&path, &bus, next + Duration::hours(3)).unwrap(),
        Tick::Idle
    );
    let status = status_at(&path, next + Duration::hours(3)).unwrap();
    assert!(status.ran_tonight && !status.auto_open_missed && status.cycle.is_none());
}

#[test]
fn status_flags_a_missed_auto_open() {
    let path = test_db();
    let status = status_at(&path, at(today(), 23, 10)).unwrap();
    assert!(status.auto_open_missed && status.in_night_window && status.cycle.is_none());
    let daytime = status_at(&path, at(today(), 14, 0)).unwrap();
    assert!(!daytime.auto_open_missed && !daytime.in_night_window);
    assert_eq!(daytime.next_open_at, format!("{} 23:00:00", iso(today())));
}

#[test]
fn a_forced_daytime_cycle_does_not_block_tonights_auto_open() {
    let path = test_db();
    let main = main_item(&path, "Hydrocortisone", 20, Some(200));
    night_item(&path, main, "Hydrocortisone", 5);
    let bus = EventBus::new();
    let afternoon = at(today(), 14, 0);
    open_cycle_at(&path, ME, true, false, None, afternoon).expect("forced open");
    close_cycle_at(&path, ME, true, false, None, afternoon + Duration::hours(1))
        .expect("forced close");
    let status = status_at(&path, at(today(), 16, 0)).unwrap();
    assert!(!status.ran_tonight, "the daytime cycle is not tonight's");
    assert!(matches!(
        tick(&path, &bus, evening()).unwrap(),
        Tick::Opened(_)
    ));
    assert_eq!(main_stock(&path, main), 15);
}
