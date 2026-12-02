//! Fixtures shared with `tests_cycle`, and the dispense/discard tests.

use std::path::{Path, PathBuf};

use chrono::{Duration, NaiveDate, NaiveDateTime, NaiveTime};
use rusqlite::params;

use super::*;
use crate::db::repositories::{
    night_stock_repo::{NewBatch, NewMovement},
    patient_repo, pharmacy_repo,
};
use crate::models::night_pharmacy::{
    DiscardNightStock, DispenseLine, DispenseNight, SaveNightItem, RESTOCK,
};
use crate::models::patient::CreatePatient;
use crate::models::pharmacy::CreatePharmacyItem;
use crate::models::shift::OpenShift;
use crate::models::visit::CreateVisit;
use crate::services::{pharmacy_service, shift_service, visit_service};

pub(super) const ME: Actor<'static> = Actor {
    id: None,
    name: "night.nurse",
};

pub(super) fn test_db() -> PathBuf {
    let path = std::env::temp_dir().join(format!("bismi-night-{}.db", uuid::Uuid::new_v4()));
    db::run_migrations(&path).expect("migrations");
    shift_service::open_for_test(&path, ME.name);
    path
}

pub(super) fn today() -> NaiveDate {
    chrono::Local::now().date_naive()
}

pub(super) fn at(date: NaiveDate, h: u32, m: u32) -> NaiveDateTime {
    date.and_time(NaiveTime::from_hms_opt(h, m, 0).expect("time"))
}

/// Tonight 23:00, 02:00 and 08:00 tomorrow.
pub(super) fn evening() -> NaiveDateTime {
    at(today(), 23, 0)
}
pub(super) fn small_hours() -> NaiveDateTime {
    at(today() + Duration::days(1), 2, 0)
}
pub(super) fn morning() -> NaiveDateTime {
    at(today() + Duration::days(1), 8, 0)
}

pub(super) fn iso(date: NaiveDate) -> String {
    date.format("%Y-%m-%d").to_string()
}

/// A main item; `expiry_days` from today, `None` for no batch/expiry.
pub(super) fn main_item(path: &Path, name: &str, stock: i64, expiry_days: Option<i64>) -> i64 {
    pharmacy_service::create_item(
        path,
        CreatePharmacyItem {
            name: name.into(),
            form: Some("injection".into()),
            strength: None,
            unit: "amp".into(),
            opening_stock: stock,
            reorder_level: 5,
            purchase_price_paise: 5_000,
            sale_price_paise: 12_000,
            batch_no: expiry_days.map(|_| format!("MB-{name}")),
            expiry_on: expiry_days.map(|days| iso(today() + Duration::days(days))),
        },
    )
    .expect("main item")
    .id
}

pub(super) fn main_stock(path: &Path, id: i64) -> i64 {
    pharmacy_repo::find_item(&db::open(path).unwrap(), id)
        .unwrap()
        .unwrap()
        .stock_qty
}

pub(super) fn night_item(path: &Path, main: i64, name: &str, par: i64) -> i64 {
    create_item(
        path,
        SaveNightItem {
            pharmacy_item_id: main,
            name: name.into(),
            generic_name: None,
            form: Some("injection".into()),
            strength: None,
            unit: "amp".into(),
            reorder_par: par,
            max_par: par.max(1) * 2,
            sale_price_paise: 15_000,
            active: true,
        },
        "admin",
    )
    .expect("night item")
    .id
}

/// A second batch in the open cycle, logged as a restock like a real one.
pub(super) fn add_batch(
    path: &Path,
    cycle: i64,
    item: i64,
    main: i64,
    batch: &str,
    expiry_days: i64,
    qty: i64,
) -> i64 {
    let connection = db::open(path).unwrap();
    let received = format!("2000-01-01 00:00:{:02}", qty % 60);
    let id = night_stock_repo::insert_batch(
        &connection,
        &NewBatch {
            cycle_id: cycle,
            item_id: item,
            batch_no: batch,
            expiry_on: &iso(today() + Duration::days(expiry_days)),
            qty,
            source_pharmacy_item_id: main,
            received_at: &received,
        },
    )
    .unwrap();
    night_stock_repo::insert_movement(
        &connection,
        &NewMovement {
            cycle_id: cycle,
            item_id: item,
            stock_id: Some(id),
            kind: RESTOCK,
            qty,
            unit_price_paise: 15_000,
            visit_id: None,
            visit_charge_id: None,
            income_id: None,
            patient_name: None,
            payment_method: None,
            pharmacy_movement_id: None,
            notes: None,
            created_at: &received,
            user_id: None,
        },
    )
    .unwrap();
    id
}

pub(super) fn code(error: AppError) -> &'static str {
    match error {
        AppError::Domain { code, .. } => code,
        AppError::Validation(_) => "VALIDATION",
        other => panic!("unexpected error {other:?}"),
    }
}

pub(super) fn open_tonight(path: &Path) -> NightCycle {
    open_cycle_at(path, ME, false, false, None, evening())
        .expect("open")
        .cycle
}

fn walk_in(item: i64, qty: i64, batch: Option<i64>) -> DispenseNight {
    DispenseNight {
        items: vec![DispenseLine {
            night_item_id: item,
            qty,
            night_stock_id: batch,
        }],
        visit_id: None,
        patient_name: Some("Walk-in Ali".into()),
        payment_method: Some("cash".into()),
        notes: None,
    }
}

fn open_visit(path: &Path) -> i64 {
    let patient = patient_repo::create(
        &db::open(path).unwrap(),
        &CreatePatient {
            name: "Bilal".into(),
            phone: None,
            alt_phone: None,
            cnic: None,
            cnic_reason: None,
            gender: None,
            date_of_birth: None,
            age_years: None,
            address: None,
            blood_group: None,
            allergies: None,
            chronic_conditions: None,
            notes: None,
        },
    )
    .unwrap();
    let shift = shift_service::open(
        path,
        OpenShift {
            shift_type: "morning".into(),
            business_date: iso(today()),
            opened_by: None,
            opening_cash_paise: 0,
        },
    )
    .unwrap();
    visit_service::create(
        path,
        CreateVisit {
            shift_id: shift.id,
            patient_id: patient.id,
            doctor_id: None,
            notes: None,
        },
    )
    .unwrap()
    .id
}

#[test]
fn dispense_goes_oldest_expiry_first_and_spills_into_the_next_batch() {
    let path = test_db();
    let main = main_item(&path, "Diclofenac", 50, Some(300));
    let item = night_item(&path, main, "Diclofenac", 4);
    let cycle = open_tonight(&path);
    let early = add_batch(&path, cycle.id, item, main, "EARLY", 40, 3);

    let result = dispense_at(&path, walk_in(item, 5, None), ME, small_hours()).expect("dispense");
    assert_eq!(result.total_paise, 5 * 15_000);
    assert!(result.income_id.is_some());
    let batches = night_stock_repo::list(
        &db::open(&path).unwrap(),
        &iso(today()),
        cycle.id,
        Some(item),
    )
    .unwrap();
    assert_eq!(batches[0].id, early, "FEFO puts the earlier expiry first");
    assert_eq!(batches[0].qty_remaining, 0);
    assert_eq!(
        batches[1].qty_remaining, 2,
        "the rest came from the main batch"
    );
    let income: i64 = db::open(&path)
        .unwrap()
        .query_row(
            "SELECT amount_paise FROM incomes WHERE id = ?1",
            params![result.income_id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(income, 75_000);
}

#[test]
fn visit_dispense_adds_a_pharmacy_charge() {
    let path = test_db();
    let main = main_item(&path, "Ondansetron", 20, Some(300));
    let item = night_item(&path, main, "Ondansetron", 5);
    open_tonight(&path);
    let visit = open_visit(&path);
    let input = DispenseNight {
        items: vec![DispenseLine {
            night_item_id: item,
            qty: 2,
            night_stock_id: None,
        }],
        visit_id: Some(visit),
        patient_name: None,
        payment_method: None,
        notes: None,
    };
    let result = dispense_at(&path, input, ME, small_hours()).expect("dispense");
    assert_eq!(result.visit_charge_ids.len(), 1);
    assert!(result.income_id.is_none());
    let (category, amount): (String, i64) = db::open(&path)
        .unwrap()
        .query_row(
            "SELECT category, amount_paise FROM visit_charges WHERE id = ?1",
            params![result.visit_charge_ids[0]],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!((category.as_str(), amount), ("pharmacy", 30_000));
}

#[test]
fn dispense_needs_an_open_cycle_and_a_closed_main_pharmacy() {
    let path = test_db();
    let main = main_item(&path, "Ketorolac", 20, Some(300));
    let item = night_item(&path, main, "Ketorolac", 5);
    let refused = dispense_at(&path, walk_in(item, 1, None), ME, small_hours()).unwrap_err();
    assert_eq!(code(refused), "NO_NIGHT_CYCLE");
    open_tonight(&path);
    let daytime = at(today() + Duration::days(1), 8, 10);
    assert_eq!(
        code(dispense_at(&path, walk_in(item, 1, None), ME, daytime).unwrap_err()),
        "MAIN_PHARMACY_OPEN"
    );
    assert_eq!(
        code(dispense_at(&path, walk_in(item, 6, None), ME, small_hours()).unwrap_err()),
        "INSUFFICIENT_STOCK"
    );
}

#[test]
fn expired_batch_is_never_dispensed_only_disposed() {
    let path = test_db();
    let main = main_item(&path, "Atropine", 20, Some(300));
    let item = night_item(&path, main, "Atropine", 2);
    let cycle = open_tonight(&path);
    let stale = add_batch(&path, cycle.id, item, main, "OLD", -2, 4);

    let chosen = dispense_at(&path, walk_in(item, 1, Some(stale)), ME, small_hours()).unwrap_err();
    assert_eq!(code(chosen), "BATCH_EXPIRED");
    // FEFO skips the expired batch and counts only the 2 good units.
    let short = dispense_at(&path, walk_in(item, 3, None), ME, small_hours()).unwrap_err();
    assert_eq!(code(short), "INSUFFICIENT_STOCK");
    dispense_at(&path, walk_in(item, 2, None), ME, small_hours()).expect("good units");

    let input = DiscardNightStock {
        night_stock_id: stale,
        notes: "expired before the night".into(),
    };
    let batch = discard_expired(&path, input, ME).expect("dispose");
    assert_eq!((batch.qty_remaining, batch.discarded_qty), (0, 4));
    let cycle = cycle_detail(&path, cycle.id).unwrap().cycle;
    assert_eq!(cycle.total_discarded_paise, 4 * 15_000);
    assert_eq!(cycle.gap_qty, 0);
}
