use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::pharmacy::{
    CreatePharmacyItem, CreatePharmacyMovement, PharmacyItem, PharmacyMovement, UpdatePharmacyItem,
};

const ITEM_COLUMNS: &str =
    "id, name, form, strength, unit, stock_qty, reorder_level, purchase_price_paise, \
     sale_price_paise, batch_no, expiry_on, active, created_at";

fn map_item(row: &Row<'_>) -> rusqlite::Result<PharmacyItem> {
    Ok(PharmacyItem {
        id: row.get(0)?,
        name: row.get(1)?,
        form: row.get(2)?,
        strength: row.get(3)?,
        unit: row.get(4)?,
        stock_qty: row.get(5)?,
        reorder_level: row.get(6)?,
        purchase_price_paise: row.get(7)?,
        sale_price_paise: row.get(8)?,
        batch_no: row.get(9)?,
        expiry_on: row.get(10)?,
        active: row.get::<_, i64>(11)? != 0,
        created_at: row.get(12)?,
    })
}

pub fn list_items(
    connection: &Connection,
    include_inactive: bool,
) -> Result<Vec<PharmacyItem>, AppError> {
    let sql = format!(
        "SELECT {ITEM_COLUMNS} FROM pharmacy_items {WHERE} ORDER BY name COLLATE NOCASE",
        WHERE = if include_inactive {
            ""
        } else {
            "WHERE active = 1"
        }
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], map_item)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn find_item(connection: &Connection, id: i64) -> Result<Option<PharmacyItem>, AppError> {
    let sql = format!("SELECT {ITEM_COLUMNS} FROM pharmacy_items WHERE id = ?1");
    Ok(connection
        .query_row(&sql, params![id], map_item)
        .optional()?)
}

pub fn low_stock_count(connection: &Connection) -> Result<i64, AppError> {
    Ok(connection.query_row(
        "SELECT COUNT(*) FROM pharmacy_items WHERE active = 1 AND stock_qty <= reorder_level",
        [],
        |row| row.get(0),
    )?)
}

pub fn create_item(
    connection: &Connection,
    input: &CreatePharmacyItem,
) -> Result<PharmacyItem, AppError> {
    connection.execute(
        "INSERT INTO pharmacy_items \
         (name, form, strength, unit, stock_qty, reorder_level, purchase_price_paise, \
          sale_price_paise, batch_no, expiry_on) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            input.name.trim(),
            normalized(input.form.as_deref()),
            normalized(input.strength.as_deref()),
            input.unit.trim(),
            input.opening_stock,
            input.reorder_level,
            input.purchase_price_paise,
            input.sale_price_paise,
            normalized(input.batch_no.as_deref()),
            normalized(input.expiry_on.as_deref()),
        ],
    )?;
    find_item(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("created pharmacy item".into()))
}

pub fn update_item(
    connection: &Connection,
    id: i64,
    input: &UpdatePharmacyItem,
) -> Result<PharmacyItem, AppError> {
    connection.execute(
        "UPDATE pharmacy_items SET name = ?2, form = ?3, strength = ?4, unit = ?5, \
         reorder_level = ?6, purchase_price_paise = ?7, sale_price_paise = ?8, \
         batch_no = ?9, expiry_on = ?10, active = ?11 WHERE id = ?1",
        params![
            id,
            input.name.trim(),
            normalized(input.form.as_deref()),
            normalized(input.strength.as_deref()),
            input.unit.trim(),
            input.reorder_level,
            input.purchase_price_paise,
            input.sale_price_paise,
            normalized(input.batch_no.as_deref()),
            normalized(input.expiry_on.as_deref()),
            i64::from(input.active),
        ],
    )?;
    find_item(connection, id)?.ok_or_else(|| AppError::NotFound(format!("pharmacy item {id}")))
}

pub fn adjust_stock(connection: &Connection, id: i64, change: i64) -> Result<(), AppError> {
    // The stock guard is part of the UPDATE so concurrent last-unit sales cannot
    // both succeed between a read and this write.
    let updated = connection.execute(
        "UPDATE pharmacy_items SET stock_qty = stock_qty + ?2 \
         WHERE id = ?1 AND stock_qty + ?2 >= 0",
        params![id, change],
    )?;
    if updated == 0 {
        if find_item(connection, id)?.is_none() {
            return Err(AppError::NotFound(format!("pharmacy item {id}")));
        }
        return Err(AppError::Domain {
            code: "INSUFFICIENT_STOCK",
            message: "Not enough stock for this movement".into(),
        });
    }
    Ok(())
}

const MOVEMENT_SELECT: &str =
    "SELECT m.id, m.item_id, i.name, m.kind, m.qty_change, m.unit_price_paise, \
     m.total_paise, m.visit_id, m.supplier, m.reason, m.created_at \
     FROM pharmacy_movements m JOIN pharmacy_items i ON i.id = m.item_id";

fn map_movement(row: &Row<'_>) -> rusqlite::Result<PharmacyMovement> {
    Ok(PharmacyMovement {
        id: row.get(0)?,
        item_id: row.get(1)?,
        item_name: row.get(2)?,
        kind: row.get(3)?,
        qty_change: row.get(4)?,
        unit_price_paise: row.get(5)?,
        total_paise: row.get(6)?,
        visit_id: row.get(7)?,
        supplier: row.get(8)?,
        reason: row.get(9)?,
        created_at: row.get(10)?,
    })
}

pub fn create_movement(
    connection: &Connection,
    item_id: i64,
    input: &CreatePharmacyMovement,
    total_paise: i64,
) -> Result<PharmacyMovement, AppError> {
    connection.execute(
        "INSERT INTO pharmacy_movements \
         (item_id, kind, qty_change, unit_price_paise, total_paise, visit_id, supplier, reason) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            item_id,
            input.kind,
            input.qty_change,
            input.unit_price_paise,
            total_paise,
            input.visit_id,
            normalized(input.supplier.as_deref()),
            normalized(input.reason.as_deref()),
        ],
    )?;
    let sql = format!("{MOVEMENT_SELECT} WHERE m.id = ?1");
    connection
        .query_row(&sql, params![connection.last_insert_rowid()], map_movement)
        .map_err(AppError::from)
}

pub fn list_movements(
    connection: &Connection,
    item_id: Option<i64>,
    limit: i64,
) -> Result<Vec<PharmacyMovement>, AppError> {
    let sql = match item_id {
        Some(_) => format!("{MOVEMENT_SELECT} WHERE m.item_id = ?1 ORDER BY m.id DESC LIMIT ?2"),
        None => format!("{MOVEMENT_SELECT} ORDER BY m.id DESC LIMIT ?1"),
    };
    let mut statement = connection.prepare(&sql)?;
    let rows = match item_id {
        Some(id) => statement.query_map(params![id, limit], map_movement)?,
        None => statement.query_map(params![limit], map_movement)?,
    };
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn normalized(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}
