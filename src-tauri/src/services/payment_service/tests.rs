use std::path::PathBuf;

use super::*;
use crate::models::daily_record::FinalizeDailyRecord;
use crate::models::expense::CreateExpense;
use crate::models::patient::CreatePatient;
use crate::models::shift::{CloseShift, OpenShift};
use crate::models::user::{Role, SessionUser};
use crate::models::visit::{CreateVisit, CreateVisitCharge, SetVisitStatus};
use crate::services::{
    backup_service, daily_record_service, expense_service, lan_guard, patient_service,
    shift_service,
};

const DAY: &str = "2026-11-26";
const NEXT: &str = "2026-11-27";

struct Desk {
    path: PathBuf,
    shift: i64,
    visit: i64,
}

impl Drop for Desk {
    fn drop(&mut self) {
        std::fs::remove_file(&self.path).ok();
    }
}

impl Desk {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("bismi-ledger-{}.db", uuid::Uuid::new_v4()));
        db::run_migrations(&path).expect("migrations");
        db::open(&path)
            .expect("open")
            .execute(
                "INSERT INTO users (id, username, display_name, password_hash, role) \
                 VALUES (7, 'desk', 'Desk One', 'hash', 'reception')",
                [],
            )
            .expect("user");
        let mut desk = Self { path, shift: 0, visit: 0 };
        desk.open_shift(DAY, 10_000);
        let patient = CreatePatient {
            name: "Ayesha".into(),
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
        };
        let visit = CreateVisit {
            shift_id: desk.shift,
            patient_id: patient_service::create_or_find(&desk.path, patient)
                .expect("patient")
                .id,
            doctor_id: None,
            notes: None,
        };
        desk.visit = visit_service::create(&desk.path, visit).expect("visit").id;
        desk
    }

    fn open_shift(&mut self, date: &str, opening: i64) {
        let input = OpenShift {
            shift_type: "morning".into(),
            business_date: date.into(),
            opened_by: Some("desk".into()),
            opening_cash_paise: opening,
        };
        self.shift = shift_service::open(&self.path, input).expect("shift").id;
    }

    fn close_shift(&self, counted: i64) -> Shift {
        let input = CloseShift {
            shift_id: self.shift,
            actual_cash_paise: counted,
            notes: None,
            otp_code: None,
            qr_code: None,
        };
        let admin = SessionUser::test(Role::Admin, None);
        shift_service::close(&self.path, input, &admin, lan_guard::loopback()).expect("close")
    }

    fn complete_visit(&self) {
        let input = SetVisitStatus { status: "completed".into() };
        visit_service::set_status(&self.path, self.visit, input, Some("desk")).expect("invoice");
    }

    fn add(&self, amount: i64, method: Option<&str>, reference: Option<&str>) -> Result<i64, AppError> {
        let input = CreateVisitCharge {
            visit_id: self.visit,
            category: "other".into(),
            description: "Consultation".into(),
            amount_paise: amount,
            paid_method: method.map(str::to_owned),
            paid_reference: reference.map(str::to_owned),
        };
        visit_service::add_charge(&self.path, input, "desk").map(|charge| charge.id)
    }

    fn charge(&self, amount: i64) -> i64 {
        self.add(amount, None, None).expect("charge")
    }

    fn pay(&self, charge: i64, amount: i64, method: &str, reference: Option<&str>) -> Result<ChargeState, AppError> {
        let input = RecordPayment {
            charge_id: charge,
            amount_paise: amount,
            method: method.into(),
            reference: reference.map(str::to_owned),
            notes: None,
        };
        record_payment(&self.path, input, "desk")
    }

    fn void(&self, charge: i64, refund: Option<VoidRefund>, method: Option<&str>) -> Result<ChargeState, AppError> {
        let input = VoidCharge {
            reason: "Wrong item".into(),
            refund,
            refund_method: method.map(str::to_owned),
        };
        void_charge(&self.path, charge, input, "desk")
    }

    fn state(&self, charge: i64) -> (i64, i64, &'static str) {
        let state = get_charge_state(&self.path, charge).expect("state");
        (state.paid_paise, state.balance_paise, state.status)
    }

    /// Day-book income, checking its invariant on the way.
    fn income(&self, date: &str) -> i64 {
        let day = daily_record_service::detail(&self.path, date).expect("day").record;
        assert_eq!(
            day.opening_balance_paise + day.total_income_paise
                - day.total_expense_paise
                - day.total_payroll_paise,
            day.closing_balance_paise
        );
        day.total_income_paise
    }

    fn method(&self, date: &str, method: &str) -> i64 {
        payments_summary_for_date(&self.path, date).expect("summary").by_method.get(method)
    }
}

fn code<T>(result: Result<T, AppError>) -> &'static str {
    result.err().map_or("OK", |error| error.code())
}

#[test]
fn cash_in_full_is_paid_and_counts_as_income() {
    let desk = Desk::new();
    let charge = desk.charge(50_000);
    assert_eq!(desk.state(charge), (0, 50_000, "unpaid"));
    let state = desk.pay(charge, 50_000, "cash", None).expect("pay");
    assert_eq!(state.status, "paid");
    assert_eq!(state.payments[0].received_by, Some(7));
    assert_eq!(state.payments[0].received_by_name.as_deref(), Some("Desk One"));
    assert_eq!(desk.income(DAY), 50_000);
}

#[test]
fn split_payment_goes_partial_then_paid() {
    let desk = Desk::new();
    let charge = desk.charge(50_000);
    desk.pay(charge, 20_000, "cash", None).expect("cash");
    assert_eq!(desk.state(charge), (20_000, 30_000, "partial"));
    assert_eq!(desk.income(DAY), 20_000);
    desk.pay(charge, 30_000, "card", Some("APPR-9")).expect("card");
    assert_eq!(desk.state(charge), (50_000, 0, "paid"));
    assert_eq!(desk.method(DAY, "cash"), 20_000);
    assert_eq!(desk.method(DAY, "card"), 30_000);
    let detail = visit_service::get(&desk.path, desk.visit).expect("visit");
    assert_eq!(detail.charges[0].payment_label(), "Cash + Card");
}

#[test]
fn rejects_overpayment_bad_amounts_and_missing_references() {
    let desk = Desk::new();
    let charge = desk.charge(50_000);
    desk.pay(charge, 30_000, "cash", None).expect("part");
    let error = desk.pay(charge, 20_001, "cash", None).expect_err("over");
    assert_eq!(error.code(), "AMOUNT_EXCEEDS_BALANCE");
    assert_eq!(error.to_string(), "Amount exceeds balance");
    for amount in [0, -5] {
        assert_eq!(code(desk.pay(charge, amount, "cash", None)), "VALIDATION_ERROR");
    }
    assert_eq!(code(desk.pay(charge, 100, "bitcoin", None)), "VALIDATION_ERROR");
    for reference in [None, Some("  ")] {
        assert_eq!(
            code(desk.pay(charge, 100, "raast", reference)),
            "PAYMENT_REFERENCE_REQUIRED"
        );
    }
    backup_service::set_setting(
        &desk.path,
        "payments.require_reference_for_non_cash",
        "false",
        None,
    )
    .expect("setting");
    desk.pay(charge, 100, "raast", None).expect("reference optional now");
    assert_eq!(desk.state(charge).0, 30_100);
}

#[test]
fn raast_payment_keeps_its_reference() {
    let desk = Desk::new();
    let charge = desk.charge(150_000);
    let state = desk.pay(charge, 150_000, "raast", Some(" TX-77 ")).expect("raast");
    assert_eq!(state.payments[0].method, "raast");
    assert_eq!(state.payments[0].reference.as_deref(), Some("TX-77"));
}

#[test]
fn add_charge_paid_now_is_one_transaction() {
    let desk = Desk::new();
    let charge = desk.add(40_000, Some("cash"), None).expect("paid charge");
    assert_eq!(desk.state(charge), (40_000, 0, "paid"));
    // A rejected payment leaves no charge behind.
    assert_eq!(code(desk.add(9_000, Some("card"), None)), "PAYMENT_REFERENCE_REQUIRED");
    let detail = visit_service::get(&desk.path, desk.visit).expect("visit");
    assert_eq!(detail.charges.len(), 1);
    // A free item is paid by definition and has no ledger row.
    let free = desk.add(0, Some("cash"), None).expect("free");
    assert_eq!(desk.state(free), (0, 0, "paid"));
    assert!(payments_for_charge_history(&desk.path, free).expect("history").is_empty());
}

#[test]
fn reversal_the_same_day_returns_the_charge_to_unpaid() {
    let desk = Desk::new();
    let charge = desk.charge(50_000);
    let paid = desk.pay(charge, 50_000, "cash", None).expect("pay");
    let state = reverse_payment(&desk.path, paid.payments[0].id, "Wrong patient", "desk")
        .expect("reverse");
    assert_eq!((state.paid_paise, state.balance_paise, state.status), (0, 50_000, "unpaid"));
    assert_eq!(state.payments.len(), 2);
    assert_eq!(state.payments[0].reversed_reason.as_deref(), Some("Wrong patient"));
    assert!(state.payments[0].reversed_at.is_some());
    assert_eq!(state.payments[1].amount_paise, -50_000);
    assert_eq!(state.payments[1].reversal_of_payment_id, Some(paid.payments[0].id));
    assert_eq!(state.payments[1].received_by, Some(7));
    assert_eq!(desk.income(DAY), 0);
    // Once only, never the reversal itself, always with a reason.
    let first = paid.payments[0].id;
    assert_eq!(code(reverse_payment(&desk.path, first, "x", "desk")), "PAYMENT_ALREADY_REVERSED");
    let reversal = state.payments[1].id;
    assert_eq!(code(reverse_payment(&desk.path, reversal, "x", "desk")), "PAYMENT_IS_REVERSAL");
    assert_eq!(code(reverse_payment(&desk.path, first, " ", "desk")), "VALIDATION_ERROR");
    desk.pay(charge, 50_000, "cash", None).expect("can be paid again");
    assert_eq!(desk.income(DAY), 50_000);
}

#[test]
fn reversal_lands_on_its_own_day_and_leaves_the_finalized_day_alone() {
    let mut desk = Desk::new();
    let charge = desk.charge(50_000);
    let paid = desk.pay(charge, 50_000, "cash", None).expect("pay");
    desk.complete_visit();
    desk.close_shift(60_000);
    let input = FinalizeDailyRecord { finalized_by: "admin".into(), notes: None };
    daily_record_service::finalize(&desk.path, DAY, input, "admin").expect("finalize");

    assert_eq!(
        code(reverse_payment(&desk.path, paid.payments[0].id, "x", "desk")),
        "NO_ACTIVE_SHIFT"
    );
    desk.open_shift(NEXT, 100_000);
    reverse_payment(&desk.path, paid.payments[0].id, "Refunded", "desk").expect("reverse");
    assert_eq!(desk.income(DAY), 50_000);
    assert_eq!(desk.method(DAY, "cash"), 50_000);
    assert_eq!(desk.income(NEXT), -50_000);
    let summary = shift_close_summary(&desk.path, desk.shift).expect("summary");
    assert_eq!(summary.expected_cash_paise, 50_000);
}

#[test]
fn balance_of_an_invoiced_visit_is_collected_by_the_shift_that_takes_it() {
    let mut desk = Desk::new();
    let charge = desk.charge(50_000);
    desk.pay(charge, 20_000, "cash", None).expect("part");
    desk.complete_visit();
    desk.close_shift(30_000);
    desk.open_shift(NEXT, 0);
    desk.pay(charge, 30_000, "jazzcash", Some("JC-1")).expect("rest");
    assert_eq!(desk.state(charge).2, "paid");
    assert_eq!(desk.income(DAY), 20_000);
    assert_eq!(desk.income(NEXT), 30_000);
    let rows = list_payments(
        &desk.path,
        PaymentFilter {
            from: DAY.into(),
            to: NEXT.into(),
            method: Some("jazzcash".into()),
            patient: Some("ayes".into()),
        },
    )
    .expect("history");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].payment.business_date, NEXT);
}

#[test]
fn shift_close_counts_only_cash_and_lists_the_rest() {
    let desk = Desk::new();
    let charge = desk.charge(100_000);
    for (amount, method) in [
        (40_000, "cash"),
        (10_000, "card"),
        (10_000, "jazzcash"),
        (10_000, "easypaisa"),
        (10_000, "raast"),
        (10_000, "bank_transfer"),
        (5_000, "cheque"),
        (5_000, "other"),
    ] {
        desk.pay(charge, amount, method, Some("R")).expect(method);
    }
    let expense = CreateExpense {
        shift_id: Some(desk.shift),
        category: "supplies".into(),
        description: "Gloves".into(),
        amount_paise: 3_000,
        spent_on: DAY.into(),
        ..Default::default()
    };
    expense_service::create(&desk.path, expense, "desk").expect("expense");
    let summary = shift_close_summary(&desk.path, desk.shift).expect("summary");
    assert_eq!(summary.expected_cash_paise, 10_000 + 40_000 - 3_000);
    assert_eq!(summary.total, 100_000);
    assert_eq!(summary.by_method.get("raast"), 10_000);
    desk.complete_visit();
    let closed = desk.close_shift(47_000);
    assert_eq!(closed.closing_cash_expected_paise, Some(47_000));
    assert_eq!(closed.closing_cash_actual_paise, Some(47_000));
}

#[test]
fn voiding_with_money_needs_a_choice() {
    let desk = Desk::new();
    let charge = desk.charge(50_000);
    desk.pay(charge, 20_000, "cash", None).expect("cash");
    desk.pay(charge, 10_000, "card", Some("A")).expect("card");
    assert_eq!(code(desk.void(charge, None, None)), "REFUND_CHOICE_REQUIRED");
    assert_eq!(
        code(desk.void(charge, Some(VoidRefund::DifferentMethod), None)),
        "VALIDATION_ERROR"
    );
    assert_eq!(desk.state(charge).2, "partial", "a refused void changes nothing");

    let state = desk.void(charge, Some(VoidRefund::SameMethod), None).expect("void");
    assert_eq!((state.status, state.paid_paise), ("voided", 0));
    assert_eq!(desk.method(DAY, "cash"), 0);
    assert_eq!(desk.method(DAY, "card"), 0);
    assert_eq!(code(desk.pay(charge, 100, "cash", None)), "CHARGE_VOIDED");
    assert_eq!(code(desk.void(charge, None, None)), "CHARGE_VOIDED");
}

#[test]
fn void_can_refund_by_another_method_or_keep_the_money() {
    let desk = Desk::new();
    let first = desk.add(50_000, Some("card"), Some("A")).expect("card");
    desk.void(first, Some(VoidRefund::DifferentMethod), Some("cash")).expect("void");
    assert_eq!(desk.method(DAY, "card"), 50_000);
    assert_eq!(desk.method(DAY, "cash"), -50_000);
    assert_eq!(desk.income(DAY), 0);

    let second = desk.add(30_000, Some("cash"), None).expect("cash");
    let state = desk.void(second, Some(VoidRefund::Keep), None).expect("keep");
    assert_eq!((state.status, state.paid_paise), ("voided", 30_000));
    assert_eq!(desk.income(DAY), 30_000);

    let unpaid = desk.charge(1_000);
    assert_eq!(desk.void(unpaid, None, None).expect("void").status, "voided");
}

#[test]
fn money_on_record_blocks_deletion_and_stays_after_cancelling() {
    let desk = Desk::new();
    let charge = desk.charge(50_000);
    let paid = desk.pay(charge, 50_000, "cash", None).expect("pay");
    assert_eq!(code(visit_service::delete_charge(&desk.path, charge, "admin")), "CHARGE_ALREADY_PAID");
    assert_eq!(
        code(visit_service::delete_visit_as_admin(&desk.path, desk.visit, "admin")),
        "VISIT_HAS_PAYMENTS"
    );
    let input = SetVisitStatus { status: "cancelled".into() };
    visit_service::set_status(&desk.path, desk.visit, input, Some("desk")).expect("cancel");
    assert_eq!(desk.income(DAY), 50_000, "cancelling never loses money silently");
    let late = desk.pay(charge, 1, "cash", None);
    assert_eq!(code(late), "VISIT_CANCELLED");
    reverse_payment(&desk.path, paid.payments[0].id, "Visit cancelled", "desk").expect("refund");
    assert_eq!(desk.income(DAY), 0);
}

#[test]
fn raast_cannot_be_enabled_without_a_merchant() {
    let desk = Desk::new();
    let set = |key: &str, value: &str| backup_service::set_setting(&desk.path, key, value, None);
    assert_eq!(code(set("raast.enabled", "true")), "RAAST_NOT_CONFIGURED");
    set("raast.merchant_id", "PK36SCBL0000001123456702").expect("id");
    set("raast.merchant_name", "BISMI COMPLEX HOSPITAL").expect("name");
    set("raast.merchant_city", "KARACHI").expect("city");
    set("raast.enabled", "true").expect("enabled");
    assert_eq!(code(set("raast.merchant_id", "")), "RAAST_NOT_CONFIGURED");
    assert_eq!(code(set("raast.mcc", "80")), "VALIDATION_ERROR");
    assert_eq!(code(set("raast.merchant_name", "A name that is far too long")), "VALIDATION_ERROR");
    assert!(preferences(&desk.path).expect("preferences").raast_enabled);
}
