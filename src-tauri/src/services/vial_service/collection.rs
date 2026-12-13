//! Drawing tubes for a visit: what to draw (from each ordered test's tubes),
//! recording barcodes, and the lab rejecting a tube for a redraw.

use std::collections::btree_map::Entry;
use std::collections::BTreeMap;
use std::path::Path;

use rusqlite::{Connection, TransactionBehavior};

use crate::db::{self, repositories::{settings_repo, vial_repo, visit_repo, visit_vial_repo}};
use crate::errors::AppError;
use crate::models::user::SessionUser;
use crate::models::vial::{CollectionRequirements, RecordCollection, VialRequirement, VisitVial};
use crate::services::{audit_service, visit_service};

/// Tube groups keyed by (tube type, referral), with the order items each serves.
type Groups = BTreeMap<(i64, bool), (VialRequirement, Vec<i64>)>;

fn groups(conn: &Connection, visit_id: i64) -> Result<(Groups, Vec<String>), AppError> {
    let mut groups = Groups::new();
    let mut unconfigured = Vec::new();
    for item in visit_vial_repo::live_items(conn, visit_id)? {
        let tubes = vial_repo::test_vials(conn, item.lab_test_id)?;
        if tubes.is_empty() {
            unconfigured.push(item.test_name.clone());
        }
        for tube in tubes {
            let key = (tube.vial_type_id, item.referral);
            let (need, items) = match groups.entry(key) {
                Entry::Occupied(entry) => entry.into_mut(),
                Entry::Vacant(entry) => {
                    let kind = vial_repo::find(conn, tube.vial_type_id)?
                        .ok_or_else(|| AppError::NotFound(format!("vial type {}", tube.vial_type_id)))?;
                    let empty = VialRequirement {
                        vial_type: kind,
                        referral: item.referral,
                        quantity: 0,
                        volume_ml: 0.0,
                        test_names: Vec::new(),
                        collected: 0,
                    };
                    entry.insert((empty, Vec::new()))
                }
            };
            need.quantity = need.quantity.max(tube.quantity);
            need.volume_ml = need.volume_ml.max(tube.volume_ml);
            if !need.test_names.contains(&item.test_name) {
                need.test_names.push(item.test_name.clone());
            }
            items.push(item.item_id);
        }
    }
    Ok((groups, unconfigured))
}

fn requirements_in(conn: &Connection, visit_id: i64) -> Result<CollectionRequirements, AppError> {
    let (groups, unconfigured_tests) = groups(conn, visit_id)?;
    let collected = visit_vial_repo::for_visit(conn, visit_id)?;
    let required = groups
        .into_values()
        .map(|(mut need, _)| {
            let live = |vial: &&VisitVial| {
                vial.status != "rejected" && vial.vial_type_id == need.vial_type.id && vial.referral == need.referral
            };
            need.collected = collected.iter().filter(live).count() as i64;
            need
        })
        .collect();
    let barcode_required = settings_repo::get(conn, "lab.vial_barcode_required")?.as_deref() != Some("false");
    Ok(CollectionRequirements { visit_id, barcode_required, required, collected, unconfigured_tests })
}

fn ensure_visit(conn: &Connection, visit_id: i64) -> Result<(), AppError> {
    if visit_repo::find_summary(conn, visit_id)?.is_none() {
        return Err(AppError::NotFound(format!("visit {visit_id}")));
    }
    Ok(())
}

pub fn requirements(db_path: &Path, visit_id: i64) -> Result<CollectionRequirements, AppError> {
    let conn = db::open(db_path)?;
    ensure_visit(&conn, visit_id)?;
    requirements_in(&conn, visit_id)
}

fn clean_barcode(conn: &Connection, raw: Option<&str>, required: bool, visit_id: i64, n: usize) -> Result<String, AppError> {
    let typed = raw.map(str::trim).filter(|code| !code.is_empty());
    let code = match typed {
        Some(code) => code.to_uppercase(),
        None if required => return Err(AppError::Validation("scan or type the barcode on every tube".into())),
        None => format!("V{visit_id}-{}", visit_vial_repo::for_visit(conn, visit_id)?.len() + n + 1),
    };
    if !(3..=40).contains(&code.len()) || !code.chars().all(|c| c.is_ascii_graphic()) {
        return Err(AppError::Validation(format!("{code} is not a valid barcode (3-40 letters/digits)")));
    }
    if let Some(owner) = visit_vial_repo::barcode_owner(conn, &code)? {
        return Err(AppError::Domain { code: "VIAL_BARCODE_TAKEN", message: format!("Barcode {code} is already on visit #{owner}") });
    }
    Ok(code)
}

/// Records drawn tubes; each serves every ordered test of its group.
pub fn record(db_path: &Path, actor: &SessionUser, input: RecordCollection) -> Result<CollectionRequirements, AppError> {
    if input.vials.is_empty() || input.vials.len() > 20 {
        return Err(AppError::Validation("record 1-20 tubes at a time".into()));
    }
    let mut conn = db::open(db_path)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    ensure_visit(&tx, input.visit_id)?;
    visit_service::assert_not_cancelled_on(&tx, input.visit_id)?;
    let (groups, _) = groups(&tx, input.visit_id)?;
    let required = requirements_in(&tx, input.visit_id)?.barcode_required;
    let mut barcodes = Vec::new();
    for (n, vial) in input.vials.iter().enumerate() {
        let (need, items) = groups.get(&(vial.vial_type_id, vial.referral)).ok_or_else(|| {
            AppError::Validation("no ordered test on this visit needs that tube".into())
        })?;
        let barcode = clean_barcode(&tx, vial.barcode.as_deref(), required, input.visit_id, n)?;
        if barcodes.contains(&barcode) {
            return Err(AppError::Validation(format!("barcode {barcode} is listed twice")));
        }
        let volume = vial.volume_ml.or(Some(need.volume_ml)).filter(|ml| *ml > 0.0);
        let id = visit_vial_repo::insert(&tx, input.visit_id, vial.vial_type_id, &barcode, volume, actor.id)?;
        for item in items {
            visit_vial_repo::assign(&tx, *item, id)?;
        }
        barcodes.push(barcode);
    }
    let summary = format!("Visit {}: {}", input.visit_id, barcodes.join(", "));
    audit_service::record_in(&tx, "lab.vials.collect", "visit", Some(&input.visit_id.to_string()), &summary, Some(&actor.username))?;
    let result = requirements_in(&tx, input.visit_id)?;
    tx.commit()?;
    Ok(result)
}

/// The lab refuses a tube (clotted, haemolysed, too little): it needs a redraw.
pub fn reject(db_path: &Path, actor: &SessionUser, vial_id: i64, reason: &str) -> Result<VisitVial, AppError> {
    let reason = reason.trim();
    if reason.is_empty() || reason.len() > 200 {
        return Err(AppError::Validation("give a reason (1-200 characters)".into()));
    }
    let mut conn = db::open(db_path)?;
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let rejected = visit_vial_repo::set_status(&tx, vial_id, "collected", "rejected", Some(reason))?
        || visit_vial_repo::set_status(&tx, vial_id, "received_lab", "rejected", Some(reason))?;
    if !rejected {
        return Err(AppError::Domain { code: "VIAL_NOT_REJECTABLE", message: "Only a tube in the hospital can be rejected".into() });
    }
    audit_service::record_in(&tx, "lab.vial.reject", "visit_vial", Some(&vial_id.to_string()), reason, Some(&actor.username))?;
    let vial = visit_vial_repo::find(&tx, vial_id)?.ok_or_else(|| AppError::NotFound(format!("vial {vial_id}")))?;
    tx.commit()?;
    Ok(vial)
}

pub fn for_order(db_path: &Path, lab_order_id: i64) -> Result<Vec<VisitVial>, AppError> {
    visit_vial_repo::for_order(&db::open(db_path)?, lab_order_id)
}
