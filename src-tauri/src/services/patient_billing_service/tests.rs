use std::path::PathBuf;

use super::collect::allocate;
use super::*;
use crate::models::patient_billing::{
    BulkCharge, BulkCollect, BulkCollectResult, BulkSplit, StatementRange,
};
use crate::models::payment::RecordPayment;
use crate::models::shift::OpenShift;
use crate::models::visit::CreateVisit;
use crate::services::{payment_service, shift_service, visit_service};

/// Patient 1 with V1 unpaid Rs 500, V2 Rs 300 paid of Rs 800, V3 paid Rs 200.
struct Ledger {
    path: PathBuf,
    charges: [i64; 3],
}

impl Drop for Ledger {
    fn drop(&mut self) {
        std::fs::remove_file(&self.path).ok();
    }
}

impl Ledger {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("bismi-billing-{}.db", uuid::Uuid::new_v4()));
        db::run_migrations(&path).expect("migrations");
        db::open(&path)
            .expect("open")
            .execute_batch(
                "INSERT INTO users (id, username, display_name, password_hash, role) \
                   VALUES (7, 'desk', 'Desk One', 'hash', 'reception'); \
                 INSERT INTO patients (id, name, cnic, phone) \
                   VALUES (1, 'Ayesha Khan', '35202-1234567-1', '0300-1234567');",
            )
            .expect("seed");
        let shift = shift_service::open(
            &path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: Some("desk".into()),
                opening_cash_paise: 0,
            },
        )
        .expect("shift")
        .id;
        let connection = db::open(&path).expect("open");
        let mut charges = [0; 3];
        for (index, amount) in [50_000, 80_000, 20_000].into_iter().enumerate() {
            let visit = CreateVisit { shift_id: shift, patient_id: 1, doctor_id: None, notes: None };
            let visit = visit_service::create(&path, visit).expect("visit").id;
            connection
                .execute(
                    "INSERT INTO visit_charges (visit_id, category, description, amount_paise) \
                     VALUES (?1, 'other', ?2, ?3)",
                    rusqlite::params![visit, format!("Charge {}", index + 1), amount],
                )
                .expect("charge");
            charges[index] = connection.last_insert_rowid();
        }
        let ledger = Self { path, charges };
        ledger.pay(charges[1], 30_000);
        ledger.pay(charges[2], 20_000);
        ledger
    }

    fn pay(&self, charge_id: i64, amount_paise: i64) {
        let input = RecordPayment {
            charge_id,
            amount_paise,
            method: "cash".into(),
            reference: None,
            notes: None,
        };
        payment_service::record_payment(&self.path, input, "desk").expect("pay");
    }

    fn statuses(&self, status: &str) -> Vec<i64> {
        let filter = ChargeFilter { status: Some(status.into()), ..ChargeFilter::default() };
        list_charges(&self.path, 1, filter).expect("charges").iter().map(|c| c.charge.id).collect()
    }

    fn bulk(&self, charges: &[(i64, i64)], splits: &[(&str, i64)]) -> Result<BulkCollectResult, AppError> {
        self.bulk_as("desk", charges, splits)
    }

    fn bulk_as(&self, actor: &str, charges: &[(i64, i64)], splits: &[(&str, i64)]) -> Result<BulkCollectResult, AppError> {
        let input = BulkCollect {
            patient_id: 1,
            charges: charges.iter().map(|&(charge_id, amount_paise)| BulkCharge { charge_id, amount_paise }).collect(),
            splits: splits.iter().map(|&(method, amount)| split(method, amount)).collect(),
            notes: None,
        };
        collect_bulk_payments(&self.path, input, actor)
    }
}

fn split(method: &str, amount_paise: i64) -> BulkSplit {
    let reference = (method != "cash").then(|| "APPR-1".to_owned());
    BulkSplit { method: method.into(), amount_paise, reference }
}

#[test]
fn summary_and_filters_follow_the_ledger() {
    let ledger = Ledger::new();
    let summary = get_summary(&ledger.path, 1).expect("summary");
    assert_eq!(
        (summary.total_billed_paise, summary.total_paid_paise, summary.outstanding_paise),
        (150_000, 50_000, 100_000)
    );
    assert_eq!(summary.oldest_unpaid_date.as_deref(), Some("2026-11-26"));
    let [v1, v2, v3] = ledger.charges;
    assert_eq!(ledger.statuses("unpaid"), vec![v1, v2]);
    assert_eq!(ledger.statuses("partial"), vec![v2]);
    assert_eq!(ledger.statuses("paid"), vec![v3]);
    assert_eq!(ledger.statuses("all").len(), 3);
}

#[test]
fn split_bulk_payment_is_allocated_oldest_first() {
    let ledger = Ledger::new();
    let [v1, v2, _] = ledger.charges;
    let result = ledger
        .bulk(&[(v2, 50_000), (v1, 50_000)], &[("cash", 50_000), ("card", 50_000)])
        .expect("bulk");
    assert_eq!(result.payment_ids.len(), 2);
    assert_eq!(result.summary.outstanding_paise, 0);
    let payments = list_payments(&ledger.path, 1).expect("payments");
    let new: Vec<_> = payments.iter().rev().take(2).map(|p| (p.payment.charge_id, p.payment.method.clone())).collect();
    assert_eq!(new, vec![(v2, "card".to_owned()), (v1, "cash".to_owned())]);
    assert!(ledger.statuses("unpaid").is_empty());
}

#[test]
fn bulk_rejects_mismatches_overpayment_and_bad_amounts() {
    let ledger = Ledger::new();
    let [v1, v2, v3] = ledger.charges;
    let code = |result: Result<BulkCollectResult, AppError>| result.err().map_or("OK", |e| e.code());
    assert_eq!(code(ledger.bulk(&[(v1, 50_000)], &[("cash", 40_000)])), "BULK_TOTAL_MISMATCH");
    assert_eq!(code(ledger.bulk(&[(v2, 60_000)], &[("cash", 60_000)])), "AMOUNT_EXCEEDS_BALANCE");
    assert_eq!(code(ledger.bulk(&[(v3, 100)], &[("cash", 100)])), "AMOUNT_EXCEEDS_BALANCE");
    assert_eq!(code(ledger.bulk(&[(v1, -5)], &[("cash", -5)])), "VALIDATION_ERROR");
    assert_eq!(code(ledger.bulk(&[(v1, 100), (v1, 100)], &[("cash", 200)])), "VALIDATION_ERROR");
    assert_eq!(code(ledger.bulk(&[(999, 100)], &[("cash", 100)])), "CHARGE_NOT_FOR_PATIENT");
    // A failed split rolls back the whole collection.
    assert_eq!(code(ledger.bulk(&[(v1, 50_000), (v2, 50_000)], &[("cash", 50_000), ("card_x", 50_000)])), "VALIDATION_ERROR");
    assert_eq!(get_summary(&ledger.path, 1).expect("summary").outstanding_paise, 100_000);
}

#[test]
fn reversal_puts_the_balance_back() {
    let ledger = Ledger::new();
    let paid = list_payments(&ledger.path, 1).expect("payments")[0].payment.id;
    payment_service::reverse_payment(&ledger.path, paid, "Wrong patient", "desk").expect("reverse");
    assert_eq!(get_summary(&ledger.path, 1).expect("summary").outstanding_paise, 130_000);
}

#[test]
fn allocate_spills_splits_across_charges() {
    let targets = [(1, 300), (2, 700)];
    let rows = allocate(&targets, &[split("cash", 500), split("card", 500)]);
    assert_eq!(rows, vec![(1, 0, 300), (2, 0, 200), (2, 1, 500)]);
}

#[test]
fn statement_has_totals_and_page_footer() {
    let ledger = Ledger::new();
    let range = StatementRange { patient_id: 1, from_date: "2026-11-01".into(), to_date: "2026-11-30".into() };
    let bytes = statement::build(&ledger.path, &range).expect("pdf").into_bytes().expect("bytes");
    crate::reports::pdf::keep_sample("patient_statement_a4", &bytes);
    let mut pdf = statement::build(&ledger.path, &range).expect("pdf");
    pdf.finish_for_test();
    let text = pdf.captured_text().join("\n");
    assert!(text.contains("35202-1234567-1"), "{text}");
    assert!(text.contains("Rs. 1,500.00") && text.contains("Rs. 1,000.00"), "{text}");
    assert!(text.contains("Page 1 of 1"), "{text}");
}

#[test]
fn bulk_needs_the_actors_running_shift() {
    let ledger = Ledger::new();
    db::open(&ledger.path)
        .expect("open")
        .execute(
            "INSERT INTO users (id, username, display_name, password_hash, role)              VALUES (8, 'desk2', 'Desk Two', 'hash', 'reception')",
            [],
        )
        .expect("user");
    let result = ledger.bulk_as("desk2", &[(ledger.charges[0], 100)], &[("cash", 100)]);
    assert_eq!(result.err().map(|e| e.code()), Some("NO_ACTIVE_SHIFT"));
}

#[test]
fn statement_data_groups_charges_by_visit_with_their_payments() {
    let ledger = Ledger::new();
    let range = StatementRange { patient_id: 1, from_date: "2026-11-01".into(), to_date: "2026-11-30".into() };
    let data = statement_data(&ledger.path, &range).expect("data");
    assert_eq!((data.total_billed_paise, data.outstanding_paise), (150_000, 100_000));
    assert_eq!(data.visits.len(), 3);
    assert_eq!(data.visits[1].balance_paise, 50_000);
    assert_eq!(data.payments.len(), 2);
    assert_eq!(data.payments[0].method, "Cash");
    let outside = StatementRange { from_date: "2026-12-01".into(), to_date: "2026-12-31".into(), ..range };
    assert!(statement_data(&ledger.path, &outside).expect("empty").visits.is_empty());
}
