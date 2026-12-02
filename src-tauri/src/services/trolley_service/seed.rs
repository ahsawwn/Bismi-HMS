//! Standard crash-cart list. Seeding skips names already on the list, so the
//! button is safe to press twice.

use std::path::Path;

use crate::db::{self, repositories::trolley_repo};
use crate::errors::AppError;
use crate::models::trolley::SaveTrolleyItem;
use crate::services::audit_service;

/// (name, generic, form, strength, unit, min, max)
type SeedRow = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    i64,
    i64,
);

#[rustfmt::skip]
pub const COMMON_ITEMS: [SeedRow; 12] = [
    ("Adrenaline", "Epinephrine", "injection", "1 mg/mL", "ampoule", 2, 5),
    ("Atropine", "Atropine sulfate", "injection", "0.6 mg/mL", "ampoule", 2, 5),
    ("Dextrose 25%", "Dextrose", "injection", "25% 25 mL", "vial", 2, 4),
    ("Dextrose 5%", "Dextrose", "solution", "5% 500 mL", "bag", 2, 4),
    ("Normal Saline", "Sodium chloride 0.9%", "solution", "500 mL", "bag", 2, 4),
    ("Hydrocortisone", "Hydrocortisone sodium succinate", "injection", "100 mg", "vial", 2, 4),
    ("Dexamethasone", "Dexamethasone", "injection", "4 mg", "ampoule", 2, 4),
    ("Salbutamol inhaler", "Salbutamol", "inhaler", "100 mcg/dose", "inhaler", 1, 2),
    ("Naloxone", "Naloxone", "injection", "0.4 mg/mL", "ampoule", 2, 4),
    ("Diazepam", "Diazepam", "injection", "10 mg", "ampoule", 2, 3),
    ("Amiodarone", "Amiodarone", "injection", "150 mg", "ampoule", 1, 2),
    ("Frusemide", "Furosemide", "injection", "20 mg/2 mL", "ampoule", 2, 4),
];

/// Returns how many items were added.
pub fn seed_common_items(db_path: &Path, actor: &str) -> Result<i64, AppError> {
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let mut added = 0;
    for (name, generic, form, strength, unit, min_qty, max_qty) in COMMON_ITEMS {
        if trolley_repo::name_taken(&transaction, name, 0)? {
            continue;
        }
        trolley_repo::insert_item(
            &transaction,
            &SaveTrolleyItem {
                name: name.into(),
                generic_name: Some(generic.into()),
                form: Some(form.into()),
                strength: Some(strength.into()),
                unit: unit.into(),
                min_qty,
                max_qty,
                active: true,
            },
        )?;
        added += 1;
    }
    if added > 0 {
        audit_service::record_in(
            &transaction,
            "trolley.seed",
            "trolley_item",
            None,
            &format!("Seeded {added} common trolley items"),
            Some(actor),
        )?;
    }
    transaction.commit()?;
    Ok(added)
}
