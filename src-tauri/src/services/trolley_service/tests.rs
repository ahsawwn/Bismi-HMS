use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::Duration;

use super::*;
use crate::db::repositories::{patient_repo, pharmacy_repo};
use crate::models::patient::CreatePatient;
use crate::models::pharmacy::CreatePharmacyItem;
use crate::models::shift::OpenShift;
use crate::models::trolley::{ConsumeTrolley, DisposeTrolleyStock, RestockTrolley};
use crate::models::visit::CreateVisit;
use crate::services::{pharmacy_service, shift_service, visit_service};

const ME: Actor<'static> = Actor {
    id: None,
    name: "nurse",
};

fn test_db() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-trolley-test-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    crate::services::shift_service::open_for_test(&path, ME.name);
    path
}

fn in_days(days: i64) -> String {
    iso(today() + Duration::days(days))
}

fn pharmacy_item(path: &Path, stock: i64) -> i64 {
    pharmacy_service::create_item(
        path,
        CreatePharmacyItem {
            name: "Adrenaline 1mg/mL".into(),
            form: Some("injection".into()),
            strength: Some("1 mg/mL".into()),
            unit: "amp".into(),
            opening_stock: stock,
            reorder_level: 2,
            purchase_price_paise: 5000,
            sale_price_paise: 12000,
            batch_no: Some("PH-77".into()),
            expiry_on: None,
        },
    )
    .expect("pharmacy item")
    .id
}

fn adrenaline(path: &Path) -> TrolleyItem {
    seed_common_items(path, "admin").expect("seed");
    list_items(path, false)
        .expect("items")
        .into_iter()
        .find(|item| item.name == "Adrenaline")
        .expect("adrenaline")
}

fn restock_batch(
    path: &Path,
    item: i64,
    source: i64,
    batch: &str,
    days: i64,
    qty: i64,
) -> Result<TrolleyItem, AppError> {
    restock(
        path,
        RestockTrolley {
            trolley_item_id: item,
            batch_no: batch.into(),
            expiry_on: in_days(days),
            qty,
            source_pharmacy_item_id: source,
            notes: None,
        },
        ME,
    )
}

fn open_visit(path: &Path) -> i64 {
    let patient = patient_repo::create(
        &db::open(path).expect("connection"),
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
    .expect("patient");
    let shift = shift_service::open(
        path,
        OpenShift {
            shift_type: "morning".into(),
            business_date: iso(today()),
            opened_by: None,
            opening_cash_paise: 0,
        },
    )
    .expect("shift");
    visit_service::create(
        path,
        CreateVisit {
            shift_id: shift.id,
            patient_id: patient.id,
            doctor_id: None,
            notes: None,
        },
    )
    .expect("visit")
    .id
}

fn consume_input(stock: i64, qty: i64, visit: Option<i64>, name: Option<&str>) -> ConsumeTrolley {
    ConsumeTrolley {
        trolley_stock_id: stock,
        qty,
        visit_id: visit,
        patient_name: name.map(Into::into),
        reason: "emergency".into(),
        notes: None,
    }
}

fn code(error: AppError) -> &'static str {
    match error {
        AppError::Domain { code, .. } => code,
        AppError::Validation(_) => "VALIDATION",
        other => panic!("unexpected error {other:?}"),
    }
}

#[test]
fn seed_creates_twelve_items_once() {
    let path = test_db();
    assert_eq!(seed_common_items(&path, "admin").expect("seed"), 12);
    assert_eq!(seed_common_items(&path, "admin").expect("reseed"), 0);
    let item = adrenaline(&path);
    assert_eq!((item.min_qty, item.max_qty, item.usable_qty), (2, 5, 0));
    assert!(item.needs_restock);
}

#[test]
fn restock_moves_stock_from_pharmacy_and_orders_batches_fefo() {
    let path = test_db();
    let source = pharmacy_item(&path, 20);
    let item = adrenaline(&path);
    let after = restock_batch(&path, item.id, source, "B001", 365, 5).expect("restock");
    assert_eq!(after.usable_qty, 5);
    let connection = db::open(&path).expect("connection");
    assert_eq!(
        pharmacy_repo::find_item(&connection, source)
            .unwrap()
            .unwrap()
            .stock_qty,
        15
    );
    let movement = pharmacy_repo::list_movements(&connection, Some(source), 5).expect("movements");
    assert_eq!(
        (movement[0].kind.as_str(), movement[0].qty_change),
        ("adjustment", -5)
    );

    restock_batch(&path, item.id, source, "B002", 90, 2).expect("second batch");
    let detail = get_item_with_batches(&path, item.id).expect("detail");
    let order: Vec<_> = detail.batches.iter().map(|b| b.batch_no.as_str()).collect();
    assert_eq!(order, ["B002", "B001"]);
    assert_eq!(
        detail.batches[0].source_pharmacy_batch_no.as_deref(),
        Some("PH-77")
    );
}

#[test]
fn restock_rejects_past_expiry_short_source_and_expiry_mismatch() {
    let path = test_db();
    let source = pharmacy_item(&path, 3);
    let item = adrenaline(&path);
    assert_eq!(
        code(restock_batch(&path, item.id, source, "B1", 0, 1).unwrap_err()),
        "EXPIRY_NOT_FUTURE"
    );
    assert_eq!(
        code(restock_batch(&path, item.id, source, "B1", 30, 4).unwrap_err()),
        "INSUFFICIENT_STOCK"
    );
    restock_batch(&path, item.id, source, "B1", 30, 1).expect("restock");
    assert_eq!(
        code(restock_batch(&path, item.id, source, "B1", 60, 1).unwrap_err()),
        "BATCH_EXPIRY_MISMATCH"
    );
    let connection = db::open(&path).expect("connection");
    assert_eq!(
        pharmacy_repo::find_item(&connection, source)
            .unwrap()
            .unwrap()
            .stock_qty,
        2
    );
}

#[test]
fn visit_consumption_bills_and_walk_in_needs_a_name() {
    let path = test_db();
    let source = pharmacy_item(&path, 20);
    let item = adrenaline(&path);
    restock_batch(&path, item.id, source, "B002", 90, 5).expect("restock");
    let stock = get_item_with_batches(&path, item.id).unwrap().batches[0].id;
    let visit = open_visit(&path);
    assert!(list_visit_options(&path)
        .unwrap()
        .iter()
        .any(|v| v.visit_id == visit));
    assert_eq!(list_sources(&path).unwrap()[0].stock_qty, 15);

    let used = consume(&path, consume_input(stock, 2, Some(visit), None), ME).expect("consume");
    assert_eq!(used.charge_paise, Some(24_000));
    assert_eq!(used.item.usable_qty, 3);
    let charges = visit_service::get(&path, visit).expect("visit").charges;
    assert!(charges.iter().any(
        |c| c.category == "pharmacy" && c.description.starts_with("Trolley: Adrenaline (B002)")
    ));

    assert_eq!(
        code(consume(&path, consume_input(stock, 1, None, None), ME).unwrap_err()),
        "VALIDATION"
    );
    let walk_in = consume(
        &path,
        consume_input(stock, 1, None, Some("Unknown male")),
        ME,
    )
    .expect("walk-in");
    assert_eq!(walk_in.visit_charge_id, None);
    assert_eq!(
        code(consume(&path, consume_input(stock, 3, None, Some("x")), ME).unwrap_err()),
        "INSUFFICIENT_STOCK"
    );

    let low = low_stock(&path).unwrap();
    assert!(low.iter().all(|i| i.name != "Adrenaline"), "{low:?}");
    consume(&path, consume_input(stock, 1, None, Some("x")), ME).expect("down to 1");
    let low = low_stock(&path).unwrap();
    let adrenaline = low
        .iter()
        .find(|i| i.name == "Adrenaline")
        .expect("now low");
    assert_eq!(adrenaline.usable_qty, 1);
    assert_eq!(
        low[0].min_qty - low[0].usable_qty,
        2,
        "largest shortfall first"
    );
    let log = activity(&path, None, None, None).expect("activity");
    assert_eq!(log.iter().filter(|a| a.action == "consume").count(), 3);
    assert_eq!(log.iter().filter(|a| a.action == "restock").count(), 1);
}

#[test]
fn expired_batches_cannot_be_dispensed_only_disposed() {
    let path = test_db();
    let source = pharmacy_item(&path, 20);
    let item = adrenaline(&path);
    restock_batch(&path, item.id, source, "OLD", 10, 3).expect("restock");
    let stock = get_item_with_batches(&path, item.id).unwrap().batches[0].id;
    assert_eq!(
        code(
            dispose_expired(
                &path,
                DisposeTrolleyStock {
                    trolley_stock_id: stock,
                    notes: "x".into()
                },
                ME
            )
            .unwrap_err()
        ),
        "BATCH_NOT_EXPIRED"
    );
    db::open(&path)
        .unwrap()
        .execute(
            "UPDATE trolley_stock SET expiry_on = ?1 WHERE id = ?2",
            rusqlite::params![in_days(-1), stock],
        )
        .unwrap();
    assert_eq!(status(&path).unwrap().expired_count, 1);
    assert_eq!(
        code(consume(&path, consume_input(stock, 1, None, Some("x")), ME).unwrap_err()),
        "BATCH_EXPIRED"
    );
    assert_eq!(
        code(
            dispose_expired(
                &path,
                DisposeTrolleyStock {
                    trolley_stock_id: stock,
                    notes: " ".into()
                },
                ME
            )
            .unwrap_err()
        ),
        "VALIDATION"
    );
    let after = dispose_expired(
        &path,
        DisposeTrolleyStock {
            trolley_stock_id: stock,
            notes: "Expired".into(),
        },
        ME,
    )
    .expect("dispose");
    assert_eq!(after.total_qty, 0);
    assert!(get_item_with_batches(&path, item.id)
        .unwrap()
        .batches
        .is_empty());
    let log = activity(&path, None, None, None).unwrap();
    assert_eq!(log[0].action, "dispose");
}

#[test]
fn expiring_soon_uses_the_warning_window() {
    let path = test_db();
    let source = pharmacy_item(&path, 20);
    let item = adrenaline(&path);
    restock_batch(&path, item.id, source, "SOON", 60, 1).expect("soon");
    restock_batch(&path, item.id, source, "LATER", 200, 1).expect("later");
    let soon = expiring_soon(&path).expect("expiring");
    assert_eq!(
        soon.iter().map(|b| b.batch_no.as_str()).collect::<Vec<_>>(),
        ["SOON"]
    );
    let status = status(&path).unwrap();
    assert_eq!(
        (
            status.expiring_count,
            status.critical_count,
            status.warning_days
        ),
        (1, 0, 90)
    );
}
