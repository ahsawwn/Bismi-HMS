use std::path::Path;

use chrono::NaiveDate;
use rusqlite::{Connection, TransactionBehavior};

use crate::db::{
    self,
    repositories::{daily_record_repo, payment_repo, settings_repo, shift_repo, visit_repo},
};
use crate::errors::AppError;
use crate::models::payment::{
    is_method, method_label, ChargeState, Payment, PaymentFilter, PaymentPreferences, PaymentRow,
    PaymentsSummary, RecordPayment, ShiftCloseSummary, VoidCharge, VoidRefund, CASH,
};
use crate::models::shift::Shift;
use crate::models::visit::VisitCharge;
use crate::services::{audit_service, shift_service, visit_service};

#[cfg(test)]
mod tests;

/// Takes money against one charge. A balance can be paid after the visit's
/// invoice or shift is closed; it belongs to the shift that is open now.
pub fn record_payment(
    db_path: &Path,
    input: RecordPayment,
    actor: &str,
) -> Result<ChargeState, AppError> {
    let mut connection = db::open(db_path)?;
    // Immediate: two desks collecting one balance must not both pass the check.
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let charge_id = input.charge_id;
    record_in(&transaction, input, actor)?;
    let state = charge_state(&transaction, charge_id)?;
    transaction.commit()?;
    Ok(state)
}

/// Transaction-safe primitive shared with "add charge, paid now".
pub fn record_in(
    connection: &Connection,
    mut input: RecordPayment,
    actor: &str,
) -> Result<i64, AppError> {
    let charge = require_charge(connection, input.charge_id)?;
    if charge.voided_at.is_some() {
        return Err(domain("CHARGE_VOIDED", "This charge was voided"));
    }
    if visit_repo::status(connection, charge.visit_id)?.as_deref() == Some("cancelled") {
        return Err(domain(
            "VISIT_CANCELLED",
            "Payments cannot be taken on a cancelled visit",
        ));
    }
    if input.amount_paise <= 0 {
        return Err(AppError::Validation(
            "amount must be greater than zero".into(),
        ));
    }
    if input.amount_paise > charge.balance_paise {
        return Err(domain("AMOUNT_EXCEEDS_BALANCE", "Amount exceeds balance"));
    }
    require_method(&input.method)?;
    input.reference = clean(input.reference, 100, "reference")?;
    input.notes = clean(input.notes, 300, "notes")?;
    if input.method != CASH
        && input.reference.is_none()
        && flag(connection, "payments.require_reference_for_non_cash", true)?
    {
        return Err(domain(
            "PAYMENT_REFERENCE_REQUIRED",
            &format!(
                "Enter the reference for this {} payment",
                method_label(&input.method)
            ),
        ));
    }
    let shift = open_shift(connection, actor)?;
    let id = payment_repo::insert(connection, &input, shift.id, actor, None)?;
    audit_service::record_in(
        connection,
        "payment.record",
        "payment",
        Some(&id.to_string()),
        &format!(
            "Received {} paisa by {} for charge {} on visit {}",
            input.amount_paise, input.method, charge.id, charge.visit_id
        ),
        Some(actor),
    )?;
    Ok(id)
}

/// Corrections never edit a payment: a negative row is added in today's shift,
/// so the original day keeps the total it was closed with.
pub fn reverse_payment(
    db_path: &Path,
    payment_id: i64,
    reason: &str,
    actor: &str,
) -> Result<ChargeState, AppError> {
    let reason = require_reason(reason)?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let payment = payment_repo::find(&transaction, payment_id)?
        .ok_or_else(|| AppError::NotFound(format!("payment {payment_id}")))?;
    reverse_in(&transaction, &payment, &payment.method, &reason, actor)?;
    let state = charge_state(&transaction, payment.charge_id)?;
    transaction.commit()?;
    Ok(state)
}

fn reverse_in(
    connection: &Connection,
    payment: &Payment,
    method: &str,
    reason: &str,
    actor: &str,
) -> Result<(), AppError> {
    if payment.reversal_of_payment_id.is_some() {
        return Err(domain(
            "PAYMENT_IS_REVERSAL",
            "A reversal cannot be reversed; record a new payment instead",
        ));
    }
    let shift = open_shift(connection, actor)?;
    if !payment_repo::mark_reversed(connection, payment.id, reason)? {
        return Err(domain(
            "PAYMENT_ALREADY_REVERSED",
            "This payment is already reversed",
        ));
    }
    let input = RecordPayment {
        charge_id: payment.charge_id,
        amount_paise: -payment.amount_paise,
        method: method.to_owned(),
        reference: None,
        notes: Some(reason.to_owned()),
    };
    let id = payment_repo::insert(connection, &input, shift.id, actor, Some(payment.id))?;
    audit_service::record_in(
        connection,
        "payment.reverse",
        "payment",
        Some(&payment.id.to_string()),
        &format!(
            "Reversed {} paisa received by {} (returned by {method}, entry {id}): {reason}",
            payment.amount_paise, payment.method
        ),
        Some(actor),
    )
}

/// Voids a charge. If money is on it the caller must say what happens to it.
pub fn void_charge(
    db_path: &Path,
    charge_id: i64,
    input: VoidCharge,
    actor: &str,
) -> Result<ChargeState, AppError> {
    let reason = require_reason(&input.reason)?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    // Voiding moves money off the books, so it needs a running session too.
    shift_service::require_active_session_named(&transaction, actor)?;
    let charge = require_charge(&transaction, charge_id)?;
    if charge.voided_at.is_some() {
        return Err(domain("CHARGE_VOIDED", "This charge was already voided"));
    }
    visit_service::assert_money_mutable_on(&transaction, charge.visit_id)?;
    let outcome = if charge.paid_paise == 0 {
        "no money received".to_owned()
    } else {
        settle_before_void(&transaction, &charge, &input, &reason, actor)?
    };
    visit_repo::void_charge(&transaction, charge_id, &reason)?;
    audit_service::record_in(
        &transaction,
        "visit_charge.void",
        "visit_charge",
        Some(&charge_id.to_string()),
        &format!(
            "Voided {} charge of {} paisa on visit {} ({outcome}): {reason}",
            charge.category, charge.amount_paise, charge.visit_id
        ),
        Some(actor),
    )?;
    let state = charge_state(&transaction, charge_id)?;
    transaction.commit()?;
    Ok(state)
}

fn settle_before_void(
    connection: &Connection,
    charge: &VisitCharge,
    input: &VoidCharge,
    reason: &str,
    actor: &str,
) -> Result<String, AppError> {
    let different = match (&input.refund, input.refund_method.as_deref()) {
        (None, _) => {
            return Err(domain(
                "REFUND_CHOICE_REQUIRED",
                "This charge has payments. Choose how to handle the money before voiding it",
            ));
        }
        (Some(VoidRefund::Keep), _) => return Ok(format!("{} paisa kept", charge.paid_paise)),
        (Some(VoidRefund::DifferentMethod), None) => {
            return Err(AppError::Validation("choose the refund method".into()));
        }
        (Some(VoidRefund::DifferentMethod), Some(method)) => {
            require_method(method)?;
            Some(method)
        }
        (Some(VoidRefund::SameMethod), _) => None,
    };
    for payment in payment_repo::for_charge(connection, charge.id)? {
        if payment.reversal_of_payment_id.is_none() && payment.reversed_at.is_none() {
            let method = different.unwrap_or(&payment.method);
            reverse_in(connection, &payment, method, reason, actor)?;
        }
    }
    Ok(format!("{} paisa refunded", charge.paid_paise))
}

pub fn get_charge_state(db_path: &Path, charge_id: i64) -> Result<ChargeState, AppError> {
    charge_state(&db::open(db_path)?, charge_id)
}

fn charge_state(connection: &Connection, charge_id: i64) -> Result<ChargeState, AppError> {
    let charge = require_charge(connection, charge_id)?;
    Ok(ChargeState {
        charge_id: charge.id,
        visit_id: charge.visit_id,
        amount_paise: charge.amount_paise,
        paid_paise: charge.paid_paise,
        balance_paise: charge.balance_paise,
        status: charge.status,
        payments: payment_repo::for_charge(connection, charge_id)?,
    })
}

/// Every payment and reversal on one charge, oldest first.
pub fn payments_for_charge_history(
    db_path: &Path,
    charge_id: i64,
) -> Result<Vec<Payment>, AppError> {
    let connection = db::open(db_path)?;
    require_charge(&connection, charge_id)?;
    payment_repo::for_charge(&connection, charge_id)
}

pub fn list_payments_for_visit(db_path: &Path, visit_id: i64) -> Result<Vec<Payment>, AppError> {
    payment_repo::for_visit(&db::open(db_path)?, visit_id)
}

pub fn list_payments(
    db_path: &Path,
    mut filter: PaymentFilter,
) -> Result<Vec<PaymentRow>, AppError> {
    require_date(&filter.from)?;
    require_date(&filter.to)?;
    if filter.from > filter.to {
        return Err(AppError::Validation(
            "from must not be later than to".into(),
        ));
    }
    filter.patient = clean(filter.patient, 100, "patient")?;
    filter.method = clean(filter.method, 20, "method")?;
    if let Some(method) = filter.method.as_deref() {
        require_method(method)?;
    }
    payment_repo::history(&db::open(db_path)?, &filter)
}

pub fn payments_summary_for_date(
    db_path: &Path,
    business_date: &str,
) -> Result<PaymentsSummary, AppError> {
    require_date(business_date)?;
    let by_method = payment_repo::totals_for_date(&db::open(db_path)?, business_date)?;
    Ok(PaymentsSummary {
        business_date: business_date.to_owned(),
        total: by_method.total(),
        by_method,
    })
}

pub fn shift_close_summary(db_path: &Path, shift_id: i64) -> Result<ShiftCloseSummary, AppError> {
    let connection = db::open(db_path)?;
    let shift = shift_repo::find_by_id(&connection, shift_id)?
        .ok_or_else(|| AppError::NotFound(format!("shift {shift_id}")))?;
    let by_method = payment_repo::totals_for_shift(&connection, shift_id)?;
    Ok(ShiftCloseSummary {
        shift_id,
        opening_cash_paise: shift.opening_cash_paise,
        cash_received_paise: by_method.get(CASH),
        expenses_paise: shift_repo::expenses_total(&connection, shift_id)?,
        expected_cash_paise: shift_repo::expected_cash(&connection, shift_id)?,
        total: by_method.total(),
        by_method,
    })
}

pub fn preferences(db_path: &Path) -> Result<PaymentPreferences, AppError> {
    let connection = db::open(db_path)?;
    let text = |key: &str| -> Result<String, AppError> {
        Ok(settings_repo::get(&connection, key)?.unwrap_or_default())
    };
    Ok(PaymentPreferences {
        raast_enabled: flag(&connection, "raast.enabled", false)?,
        jazzcash_enabled: flag(&connection, "payment.jazzcash_enabled", false)?,
        jazzcash_number: text("payment.jazzcash_number")?,
        easypaisa_enabled: flag(&connection, "payment.easypaisa_enabled", false)?,
        easypaisa_number: text("payment.easypaisa_number")?,
        require_reference_for_non_cash: flag(
            &connection,
            "payments.require_reference_for_non_cash",
            true,
        )?,
    })
}

fn flag(connection: &Connection, key: &str, fallback: bool) -> Result<bool, AppError> {
    Ok(settings_repo::get(connection, key)?
        .map(|value| value.eq_ignore_ascii_case("true"))
        .unwrap_or(fallback))
}

/// Money only moves through the actor's own running session, into that
/// session's shift, and only while its day is not frozen.
fn open_shift(connection: &Connection, actor: &str) -> Result<Shift, AppError> {
    let shift = shift_service::require_active_shift_named(connection, actor)?;
    daily_record_repo::assert_not_finalized(connection, &shift.business_date)?;
    Ok(shift)
}

fn require_charge(connection: &Connection, id: i64) -> Result<VisitCharge, AppError> {
    visit_repo::find_charge(connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("charge {id}")))
}

fn require_method(method: &str) -> Result<(), AppError> {
    if is_method(method) {
        Ok(())
    } else {
        Err(AppError::Validation("invalid payment method".into()))
    }
}

fn require_reason(reason: &str) -> Result<String, AppError> {
    clean(Some(reason.to_owned()), 300, "reason")?
        .ok_or_else(|| AppError::Validation("a reason is required".into()))
}

fn require_date(date: &str) -> Result<(), AppError> {
    if date.len() == 10 && NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok() {
        Ok(())
    } else {
        Err(AppError::Validation("date must be YYYY-MM-DD".into()))
    }
}

/// Trimmed text, with blank as `None`.
fn clean(value: Option<String>, max: usize, label: &str) -> Result<Option<String>, AppError> {
    let Some(value) = value.map(|value| value.trim().to_owned()) else {
        return Ok(None);
    };
    if value.chars().count() > max {
        return Err(AppError::Validation(format!(
            "{label} must be at most {max} characters"
        )));
    }
    Ok((!value.is_empty()).then_some(value))
}

fn domain(code: &'static str, message: &str) -> AppError {
    AppError::Domain {
        code,
        message: message.into(),
    }
}
