//! Surgery money: OT, surgery and anesthesia charges plus priced consumables
//! become visit charges (categories `ot_charges`, `surgery`, `anesthesia`).
//! Only the desk prices. A charge with money on it is never changed or
//! voided here: the desk refunds it through a payment reversal first.

use std::path::Path;

use rusqlite::Connection;

use super::schedule::MAX_CHARGE_PAISE;
use super::{can_price, clean, detail_in, domain, ensure_enabled, ensure_unsigned, ensure_write, find};
use crate::db::{
    self,
    repositories::{ot_extra_repo, ot_repo, ot_repo::ChargeKind, visit_repo},
};
use crate::errors::AppError;
use crate::models::ot::{ConsumableInput, Surgery, SurgeryChargesInput, SurgeryDetail};
use crate::models::user::SessionUser;
use crate::models::visit::CreateVisitCharge;
use crate::services::{audit_service, visit_service};

fn add_charge_in(
    connection: &Connection,
    visit_id: i64,
    category: &str,
    description: String,
    amount: i64,
    actor: &str,
) -> Result<i64, AppError> {
    let input = CreateVisitCharge {
        visit_id,
        category: category.into(),
        description,
        amount_paise: amount,
        paid_method: None,
        paid_reference: None,
    };
    let charge = visit_repo::add_charge(connection, &input)?;
    audit_service::record_in(connection, "visit_charge.create", "visit_charge", Some(&charge.id.to_string()),
        &format!("{category} charge of {amount} paisa on visit {visit_id}: {}", input.description), Some(actor))?;
    Ok(charge.id)
}

/// Voids an unpaid charge; a charge with money on it is refused.
fn void_charge_in(connection: &Connection, charge_id: i64, reason: &str, actor: &str) -> Result<(), AppError> {
    let Some(charge) = visit_repo::find_charge(connection, charge_id)? else { return Ok(()) };
    if charge.voided_at.is_some() {
        return Ok(());
    }
    if charge.paid_paise != 0 {
        return Err(domain("CHARGE_ALREADY_PAID",
            format!("“{}” has payments; reverse them at the desk before changing it", charge.description)));
    }
    visit_service::assert_day_mutable(connection, charge.visit_id)?;
    visit_repo::void_charge(connection, charge_id, reason)?;
    audit_service::record_in(connection, "visit_charge.void", "visit_charge", Some(&charge_id.to_string()),
        &format!("Voided {} charge of {} paisa on visit {} (no money received): {reason}",
            charge.category, charge.amount_paise, charge.visit_id), Some(actor))?;
    Ok(())
}

fn description(kind: ChargeKind, surgery: &Surgery) -> String {
    format!("{} — {}", kind.label(), surgery.procedure_name).chars().take(200).collect()
}

/// At scheduling: books the non-zero charges, or warns when the visit's
/// money is frozen (closed shift, invoice issued, finalized day).
pub(super) fn book_charges(connection: &Connection, surgery: &Surgery, amounts: [i64; 3], actor: &str) -> Result<Vec<String>, AppError> {
    let mut warnings = Vec::new();
    if amounts.iter().all(|amount| *amount == 0) {
        return Ok(warnings);
    }
    if let Err(error) = visit_service::assert_money_mutable_on(connection, surgery.visit_id) {
        warnings.push(format!("Charges were not added ({error}); add them later from the surgery's Billing section"));
        return Ok(warnings);
    }
    for kind in ChargeKind::ALL {
        let mut amount = amounts[kind.index()];
        if kind == ChargeKind::Anesthesia && surgery.anesthetist_id.is_none() && amount > 0 {
            warnings.push("Anesthesia charge skipped: no anesthetist assigned".into());
            amount = 0;
        }
        if amount > 0 {
            let id = add_charge_in(connection, surgery.visit_id, kind.category(), description(kind, surgery), amount, actor)?;
            ot_repo::set_charge(connection, surgery.id, kind, amount, Some(id))?;
        }
    }
    Ok(warnings)
}

/// Desk: sets the three charges. Changed unpaid charges are voided and rebooked.
pub fn set_charges(db_path: &Path, actor: &SessionUser, surgery_id: i64, input: SurgeryChargesInput) -> Result<SurgeryDetail, AppError> {
    if !can_price(actor) {
        return Err(domain("FORBIDDEN", "Only the desk sets surgery charges"));
    }
    let amounts = [input.ot_charge_paise, input.surgery_charge_paise, input.anesthesia_charge_paise];
    if amounts.iter().any(|amount| !(0..=MAX_CHARGE_PAISE).contains(amount)) {
        return Err(AppError::Validation("Charges must be zero or more".into()));
    }
    let mut connection = db::open(db_path)?;
    ensure_enabled(&connection)?;
    let surgery = find(&connection, surgery_id)?;
    if surgery.status == "cancelled" {
        return Err(domain("SURGERY_CANCELLED", "This surgery was cancelled"));
    }
    let existing = ot_repo::charge_ids(&connection, surgery_id)?;
    let transaction = connection.transaction()?;
    let mut warnings = Vec::new();
    for kind in ChargeKind::ALL {
        let mut amount = amounts[kind.index()];
        if kind == ChargeKind::Anesthesia && surgery.anesthetist_id.is_none() && amount > 0 {
            warnings.push("Anesthesia charge skipped: no anesthetist assigned".to_owned());
            amount = 0;
        }
        let current = match existing[kind.index()] {
            Some(id) => visit_repo::find_charge(&transaction, id)?.filter(|charge| charge.voided_at.is_none()),
            None => None,
        };
        if current.as_ref().map_or(0, |charge| charge.amount_paise) == amount {
            continue;
        }
        visit_service::assert_money_mutable_on(&transaction, surgery.visit_id)?;
        if let Some(charge) = &current {
            void_charge_in(&transaction, charge.id, "Surgery charge changed", &actor.username)?;
        }
        let id = if amount > 0 {
            Some(add_charge_in(&transaction, surgery.visit_id, kind.category(), description(kind, &surgery), amount, &actor.username)?)
        } else {
            None
        };
        ot_repo::set_charge(&transaction, surgery_id, kind, amount, id)?;
    }
    audit_service::record_in(&transaction, "ot.surgery.charges", "surgery", Some(&surgery_id.to_string()),
        &format!("Surgery {surgery_id} charges set: OT {} / surgery {} / anesthesia {} paisa", amounts[0], amounts[1], amounts[2]),
        Some(&actor.username))?;
    transaction.commit()?;
    detail_in(&connection, actor, surgery_id, warnings)
}

/// Clears an anesthesia charge once the anesthetist is removed (if unpaid).
pub(super) fn drop_anesthesia_without_anesthetist(connection: &Connection, surgery: &Surgery, actor: &str) -> Result<Vec<String>, AppError> {
    let Some(charge_id) = ot_repo::charge_ids(connection, surgery.id)?[ChargeKind::Anesthesia.index()] else { return Ok(Vec::new()) };
    match void_charge_in(connection, charge_id, "Anesthetist removed from surgery", actor) {
        Ok(()) => {
            ot_repo::set_charge(connection, surgery.id, ChargeKind::Anesthesia, 0, None)?;
            Ok(vec!["Anesthesia charge voided: no anesthetist assigned".into()])
        }
        Err(error) => Ok(vec![format!("Anesthesia charge kept: {error}")]),
    }
}

/// On cancel: voids every unpaid linked charge, keeps paid ones (warned).
pub(super) fn void_unpaid(connection: &Connection, surgery: &Surgery, reason: &str, actor: &str) -> Result<Vec<String>, AppError> {
    let mut ids: Vec<i64> = ot_repo::charge_ids(connection, surgery.id)?.into_iter().flatten().collect();
    ids.extend(ot_extra_repo::consumable_charge_ids(connection, surgery.id)?);
    let mut warnings = Vec::new();
    for id in ids {
        let Some(charge) = visit_repo::find_charge(connection, id)? else { continue };
        if charge.voided_at.is_some() {
            continue;
        }
        if charge.paid_paise != 0 {
            warnings.push(format!("“{}” has payments and was kept; refund it at the desk with a payment reversal", charge.description));
            continue;
        }
        if let Err(error) = visit_service::assert_day_mutable(connection, charge.visit_id) {
            warnings.push(format!("“{}” was kept: {error}", charge.description));
            continue;
        }
        void_charge_in(connection, id, reason, actor)?;
    }
    Ok(warnings)
}

// ===== Consumables =====

fn consumables_open(surgery: &Surgery) -> Result<(), AppError> {
    ensure_unsigned(surgery)?;
    if surgery.status == "cancelled" {
        return Err(domain("SURGERY_CANCELLED", "This surgery was cancelled"));
    }
    Ok(())
}

pub fn add_consumable(db_path: &Path, actor: &SessionUser, surgery_id: i64, input: ConsumableInput) -> Result<SurgeryDetail, AppError> {
    let name = input.name.trim();
    if name.is_empty() || name.chars().count() > 120 {
        return Err(AppError::Validation("Item name must be 1-120 characters".into()));
    }
    if !(1..=1000).contains(&input.quantity) {
        return Err(AppError::Validation("Quantity must be 1-1000".into()));
    }
    if input.is_implant && clean(input.lot_number.as_deref()).is_none() {
        return Err(domain("IMPLANT_LOT_REQUIRED", "An implant needs its lot number for traceability"));
    }
    let price = if can_price(actor) { input.unit_price_paise.unwrap_or(0) } else { 0 };
    if !(0..=MAX_CHARGE_PAISE).contains(&price) {
        return Err(AppError::Validation("Unit price must be zero or more".into()));
    }
    let mut connection = db::open(db_path)?;
    ensure_enabled(&connection)?;
    let surgery = find(&connection, surgery_id)?;
    ensure_write(&connection, actor, &surgery)?;
    consumables_open(&surgery)?;
    let transaction = connection.transaction()?;
    let id = ot_extra_repo::insert_consumable(&transaction, surgery_id, &input, price, actor.id)?;
    let mut warnings = Vec::new();
    if price > 0 {
        match visit_service::assert_money_mutable_on(&transaction, surgery.visit_id) {
            Ok(_) => {
                let label = format!("{} × {} — {}", input.quantity, name, surgery.procedure_name).chars().take(200).collect();
                let charge = add_charge_in(&transaction, surgery.visit_id, "ot_charges", label, price * input.quantity, &actor.username)?;
                ot_extra_repo::price_consumable(&transaction, id, price, Some(charge))?;
            }
            Err(error) => warnings.push(format!("No charge was added ({error})")),
        }
    }
    audit_service::record_in(&transaction, "ot.consumable.add", "surgery", Some(&surgery_id.to_string()),
        &format!("{} × {name}{} used in surgery {surgery_id}", input.quantity,
            if input.is_implant { format!(" (implant, lot {})", input.lot_number.as_deref().unwrap_or("").trim()) } else { String::new() }),
        Some(&actor.username))?;
    transaction.commit()?;
    detail_in(&connection, actor, surgery_id, warnings)
}

/// Desk: prices (or re-prices) a consumable; an unpaid old charge is voided.
pub fn price_consumable(db_path: &Path, actor: &SessionUser, consumable_id: i64, unit_price_paise: i64) -> Result<SurgeryDetail, AppError> {
    if !can_price(actor) {
        return Err(domain("FORBIDDEN", "Only the desk prices consumables"));
    }
    if !(0..=MAX_CHARGE_PAISE).contains(&unit_price_paise) {
        return Err(AppError::Validation("Unit price must be zero or more".into()));
    }
    let mut connection = db::open(db_path)?;
    let item = ot_extra_repo::find_consumable(&connection, consumable_id)?
        .ok_or_else(|| AppError::NotFound(format!("consumable {consumable_id}")))?;
    let surgery = find(&connection, item.surgery_id)?;
    if surgery.status == "cancelled" {
        return Err(domain("SURGERY_CANCELLED", "This surgery was cancelled"));
    }
    let transaction = connection.transaction()?;
    visit_service::assert_money_mutable_on(&transaction, surgery.visit_id)?;
    if let Some(old) = ot_extra_repo::consumable_charge(&transaction, consumable_id)? {
        void_charge_in(&transaction, old, "Consumable re-priced", &actor.username)?;
    }
    let charge = if unit_price_paise > 0 {
        let label = format!("{} × {} — {}", item.quantity, item.name, surgery.procedure_name).chars().take(200).collect();
        Some(add_charge_in(&transaction, surgery.visit_id, "ot_charges", label, unit_price_paise * item.quantity, &actor.username)?)
    } else {
        None
    };
    ot_extra_repo::price_consumable(&transaction, consumable_id, unit_price_paise, charge)?;
    transaction.commit()?;
    detail_in(&connection, actor, item.surgery_id, Vec::new())
}

/// Admin only (deletes are admin-only); its unpaid charge is voided.
pub fn remove_consumable(db_path: &Path, actor: &SessionUser, consumable_id: i64) -> Result<SurgeryDetail, AppError> {
    let mut connection = db::open(db_path)?;
    let item = ot_extra_repo::find_consumable(&connection, consumable_id)?
        .ok_or_else(|| AppError::NotFound(format!("consumable {consumable_id}")))?;
    let surgery = find(&connection, item.surgery_id)?;
    consumables_open(&surgery)?;
    let transaction = connection.transaction()?;
    if let Some(charge) = ot_extra_repo::consumable_charge(&transaction, consumable_id)? {
        void_charge_in(&transaction, charge, "Consumable removed", &actor.username)?;
    }
    ot_extra_repo::delete_consumable(&transaction, consumable_id)?;
    audit_service::record_in(&transaction, "ot.consumable.remove", "surgery", Some(&item.surgery_id.to_string()),
        &format!("{} × {} removed from surgery {}", item.quantity, item.name, item.surgery_id), Some(&actor.username))?;
    transaction.commit()?;
    detail_in(&connection, actor, item.surgery_id, Vec::new())
}
