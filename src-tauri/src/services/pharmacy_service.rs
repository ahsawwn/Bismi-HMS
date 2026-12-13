use std::path::Path;

use chrono::{Local, NaiveDate};

use crate::db::{
    self,
    repositories::{
        daily_record_repo, expense_repo, income_repo, pharmacy_repo, shift_repo, shift_session_repo,
    },
};
use crate::errors::AppError;
use crate::models::expense::CreateExpense;
use crate::models::income::CreateIncome;
use crate::models::pharmacy::{
    CreatePharmacyItem, CreatePharmacyMovement, PharmacyItem, PharmacyMovement, UpdatePharmacyItem,
};
use crate::services::{audit_service, shift_service, visit_service};

const KINDS: [&str; 4] = ["purchase", "sale", "adjustment", "return"];

pub fn list_items(db_path: &Path, include_inactive: bool) -> Result<Vec<PharmacyItem>, AppError> {
    pharmacy_repo::list_items(&db::open(db_path)?, include_inactive)
}

pub fn low_stock_count(db_path: &Path) -> Result<i64, AppError> {
    pharmacy_repo::low_stock_count(&db::open(db_path)?)
}

pub fn create_item(db_path: &Path, input: CreatePharmacyItem) -> Result<PharmacyItem, AppError> {
    validate_item(
        &input.name,
        &input.unit,
        input.opening_stock,
        input.reorder_level,
        input.purchase_price_paise,
        input.sale_price_paise,
        input.expiry_on.as_deref(),
    )?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let item = pharmacy_repo::create_item(&transaction, &input)?;
    transaction.commit()?;
    Ok(item)
}

pub fn update_item(
    db_path: &Path,
    id: i64,
    input: UpdatePharmacyItem,
) -> Result<PharmacyItem, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    validate_item(
        &input.name,
        &input.unit,
        0,
        input.reorder_level,
        input.purchase_price_paise,
        input.sale_price_paise,
        input.expiry_on.as_deref(),
    )?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let item = pharmacy_repo::update_item(&transaction, id, &input)?;
    transaction.commit()?;
    Ok(item)
}

/// Records a stock movement. Purchases post an expense, sales post an income;
/// adjustments and returns only change stock. Finance rows use the open shift's
/// business date so they appear in that day's books.
pub fn record_movement(
    db_path: &Path,
    input: CreatePharmacyMovement,
    actor: &str,
) -> Result<PharmacyMovement, AppError> {
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    // Staff stock moves need a running session; the trolley and night worker
    // call record_movement_in directly under their own checks.
    shift_service::require_active_session_named(&transaction, actor)?;
    let movement = record_movement_in(&transaction, input, actor)?;
    transaction.commit()?;
    Ok(movement)
}

/// The one stock path for main pharmacy items, run inside the caller's
/// transaction. The emergency trolley restocks through it (an adjustment).
pub fn record_movement_in(
    connection: &rusqlite::Connection,
    input: CreatePharmacyMovement,
    actor: &str,
) -> Result<PharmacyMovement, AppError> {
    if input.item_id <= 0 {
        return Err(AppError::Validation("itemId must be positive".into()));
    }
    if !KINDS.contains(&input.kind.as_str()) {
        return Err(AppError::Validation("unknown movement kind".into()));
    }
    if input.qty_change == 0 {
        return Err(AppError::Validation("quantity cannot be zero".into()));
    }
    if (input.kind == "purchase" || input.kind == "return") && input.qty_change < 0 {
        return Err(AppError::Validation(
            "purchases and returns must increase stock".into(),
        ));
    }
    if input.kind == "sale" && input.qty_change > 0 {
        return Err(AppError::Validation("sales must decrease stock".into()));
    }
    if input.unit_price_paise < 0 || input.unit_price_paise > 10_000_000 {
        return Err(AppError::Validation(
            "unitPricePaise must be 0-10000000".into(),
        ));
    }
    if let Some(visit_id) = input.visit_id {
        if visit_id <= 0 {
            return Err(AppError::Validation("visitId must be positive".into()));
        }
    }
    validate_optional(input.supplier.as_deref(), 100, "supplier")?;
    validate_optional(input.reason.as_deref(), 300, "reason")?;

    if let Some(visit_id) = input.visit_id {
        visit_service::assert_not_cancelled_on(connection, visit_id)?;
    }
    let item = pharmacy_repo::find_item(connection, input.item_id)?
        .ok_or_else(|| AppError::NotFound(format!("pharmacy item {}", input.item_id)))?;
    if !item.active {
        return Err(AppError::Validation(format!("{} is inactive", item.name)));
    }
    // The actor's own shift when they have one (staff); the newest open shift's
    // date otherwise (the night worker), else today.
    let own_shift = match shift_session_repo::user_id_for(connection, actor)? {
        Some(user_id) => shift_repo::open_for_user(connection, user_id)?,
        None => None,
    };
    let business_date = match &own_shift {
        Some(shift) => shift.business_date.clone(),
        None => shift_repo::open_business_date(connection)?
            .unwrap_or_else(|| Local::now().format("%Y-%m-%d").to_string()),
    };
    daily_record_repo::assert_not_finalized(connection, &business_date)?;
    let active_shift_id = own_shift.map(|shift| shift.id);
    let total_paise = input.qty_change.unsigned_abs() as i64 * input.unit_price_paise;

    pharmacy_repo::adjust_stock(connection, input.item_id, input.qty_change)?;
    let movement =
        pharmacy_repo::create_movement(connection, input.item_id, &input, total_paise)?;
    match input.kind.as_str() {
        "purchase" => {
            let expense = expense_repo::create(
                connection,
                &CreateExpense {
                    shift_id: active_shift_id,
                    category: "supplies".into(),
                    description: format!("Pharmacy purchase: {}", item.name),
                    amount_paise: total_paise,
                    spent_on: business_date.clone(),
                    ..Default::default()
                },
            )?;
            audit_service::record_in(
                connection,
                "expense.create",
                "expense",
                Some(&expense.id.to_string()),
                &format!(
                    "Pharmacy purchase of {} for {} paisa on {}",
                    item.name, total_paise, business_date
                ),
                Some(actor),
            )?;
        }
        "sale" => {
            let income = income_repo::create(
                connection,
                &CreateIncome {
                    source: "pharmacy".into(),
                    description: format!("Pharmacy sale: {}", item.name),
                    amount_paise: total_paise,
                    payment_method: "cash".into(),
                    received_on: business_date.clone(),
                },
            )?;
            audit_service::record_in(
                connection,
                "income.create",
                "income",
                Some(&income.id.to_string()),
                &format!(
                    "Pharmacy sale of {} for {} paisa on {}",
                    item.name, total_paise, business_date
                ),
                Some(actor),
            )?;
        }
        _ => {}
    }
    audit_service::record_in(
        connection,
        "pharmacy.movement",
        "pharmacy_movement",
        Some(&movement.id.to_string()),
        &format!(
            "{} {} units of {} for {} paisa on {}",
            input.kind, input.qty_change, item.name, total_paise, business_date
        ),
        Some(actor),
    )?;
    Ok(movement)
}

pub fn list_movements(
    db_path: &Path,
    item_id: Option<i64>,
) -> Result<Vec<PharmacyMovement>, AppError> {
    if item_id.is_some_and(|id| id <= 0) {
        return Err(AppError::Validation("itemId must be positive".into()));
    }
    pharmacy_repo::list_movements(&db::open(db_path)?, item_id, 500)
}

fn validate_item(
    name: &str,
    unit: &str,
    opening_stock: i64,
    reorder_level: i64,
    purchase_price_paise: i64,
    sale_price_paise: i64,
    expiry_on: Option<&str>,
) -> Result<(), AppError> {
    let name = name.trim();
    if name.is_empty() || name.len() > 100 {
        return Err(AppError::Validation("name must be 1-100 characters".into()));
    }
    let unit = unit.trim();
    if unit.is_empty() || unit.len() > 20 {
        return Err(AppError::Validation("unit must be 1-20 characters".into()));
    }
    if !(0..=1_000_000).contains(&opening_stock) {
        return Err(AppError::Validation(
            "openingStock must be 0-1000000".into(),
        ));
    }
    if !(0..=1_000_000).contains(&reorder_level) {
        return Err(AppError::Validation(
            "reorderLevel must be 0-1000000".into(),
        ));
    }
    if !(0..=10_000_000).contains(&purchase_price_paise)
        || !(0..=10_000_000).contains(&sale_price_paise)
    {
        return Err(AppError::Validation(
            "prices must be 0-10000000 paisa".into(),
        ));
    }
    if expiry_on.is_some_and(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").is_err()) {
        return Err(AppError::Validation("expiryOn must be YYYY-MM-DD".into()));
    }
    Ok(())
}

fn validate_optional(value: Option<&str>, max: usize, label: &str) -> Result<(), AppError> {
    if value.is_some_and(|value| value.trim().len() > max) {
        Err(AppError::Validation(format!(
            "{label} must be at most {max} characters"
        )))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::models::shift::OpenShift;
    use crate::services::shift_service;

    fn test_db_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-pharmacy-test-{nanos}.db"))
    }

    fn item_input() -> CreatePharmacyItem {
        CreatePharmacyItem {
            name: "Paracetamol 500mg".into(),
            form: Some("tablet".into()),
            strength: Some("500 mg".into()),
            unit: "pcs".into(),
            opening_stock: 10,
            reorder_level: 5,
            purchase_price_paise: 300,
            sale_price_paise: 500,
            batch_no: None,
            expiry_on: None,
        }
    }

    #[test]
    fn purchase_and_sale_post_finance_rows_and_move_stock() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        shift_service::open(
            &path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: Some("pharmacist".into()),
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
        let item = create_item(&path, item_input()).expect("item");

        let purchase = record_movement(
            &path,
            CreatePharmacyMovement {
                item_id: item.id,
                kind: "purchase".into(),
                qty_change: 20,
                unit_price_paise: 300,
                visit_id: None,
                supplier: Some("Supplier".into()),
                reason: None,
            },
            "pharmacist",
        )
        .expect("purchase");
        assert_eq!(purchase.total_paise, 6000);
        assert_eq!(
            expense_repo::by_date(&db::open(&path).expect("connection"), "2026-11-26")
                .expect("expenses")
                .len(),
            1
        );

        let sale = record_movement(
            &path,
            CreatePharmacyMovement {
                item_id: item.id,
                kind: "sale".into(),
                qty_change: -3,
                unit_price_paise: 500,
                visit_id: None,
                supplier: None,
                reason: None,
            },
            "pharmacist",
        )
        .expect("sale");
        assert_eq!(sale.total_paise, 1500);
        let connection = db::open(&path).expect("connection");
        assert_eq!(
            pharmacy_repo::find_item(&connection, item.id)
                .expect("item")
                .expect("item exists")
                .stock_qty,
            27
        );
        assert_eq!(
            income_repo::by_date(&connection, "2026-11-26")
                .expect("income")
                .len(),
            1
        );
        let count = |event: &str| -> i64 {
            connection
                .query_row(
                    "SELECT COUNT(*) FROM audit_log WHERE event_type = ?1 AND actor = 'pharmacist'",
                    [event],
                    |row| row.get(0),
                )
                .expect("audit count")
        };
        assert_eq!(count("pharmacy.movement"), 2);
        assert_eq!(count("expense.create"), 1);
        assert_eq!(count("income.create"), 1);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn sale_cannot_oversell_and_adjustment_posts_no_finance_row() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        crate::services::shift_service::open_for_test(&path, "pharmacist");
        let item = create_item(&path, item_input()).expect("item");
        let error = record_movement(
            &path,
            CreatePharmacyMovement {
                item_id: item.id,
                kind: "sale".into(),
                qty_change: -11,
                unit_price_paise: 500,
                visit_id: None,
                supplier: None,
                reason: None,
            },
            "pharmacist",
        )
        .expect_err("oversell");
        match error {
            AppError::Domain { code, .. } => assert_eq!(code, "INSUFFICIENT_STOCK"),
            other => panic!("unexpected error: {other:?}"),
        }
        record_movement(
            &path,
            CreatePharmacyMovement {
                item_id: item.id,
                kind: "adjustment".into(),
                qty_change: -2,
                unit_price_paise: 0,
                visit_id: None,
                supplier: None,
                reason: Some("Damage".into()),
            },
            "pharmacist",
        )
        .expect("adjustment");
        let connection = db::open(&path).expect("connection");
        assert_eq!(income_repo::list(&connection).expect("income").len(), 0);
        assert_eq!(expense_repo::list_filtered(&connection, &Default::default()).expect("expenses").len(), 0);
        drop(connection);
        std::fs::remove_file(path).ok();
    }
}
