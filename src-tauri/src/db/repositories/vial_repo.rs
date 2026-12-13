//! Tube catalogue (`vial_types`) and the tubes each test needs (`lab_test_vials`).

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::errors::AppError;
use crate::models::vial::{SaveVialType, TestVial, VialType};

pub const COLUMNS: &str = "vt.id, vt.code, vt.name, vt.cap_color, vt.default_volume_ml, \
     vt.common_uses, vt.active, vt.sort_order";

pub fn map_type(row: &Row<'_>) -> rusqlite::Result<VialType> {
    Ok(VialType {
        id: row.get(0)?,
        code: row.get(1)?,
        name: row.get(2)?,
        cap_color: row.get(3)?,
        default_volume_ml: row.get(4)?,
        common_uses: row.get(5)?,
        active: row.get::<_, i64>(6)? != 0,
        sort_order: row.get(7)?,
    })
}

pub fn list(connection: &Connection, include_inactive: bool) -> Result<Vec<VialType>, AppError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM vial_types vt WHERE ?1 OR vt.active = 1 \
         ORDER BY vt.active DESC, vt.sort_order, vt.name"
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![include_inactive], map_type)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn find(connection: &Connection, id: i64) -> Result<Option<VialType>, AppError> {
    let sql = format!("SELECT {COLUMNS} FROM vial_types vt WHERE vt.id = ?1");
    Ok(connection.query_row(&sql, params![id], map_type).optional()?)
}

pub fn code_taken(connection: &Connection, code: &str, except_id: Option<i64>) -> Result<bool, AppError> {
    Ok(connection.query_row(
        "SELECT EXISTS(SELECT 1 FROM vial_types WHERE code = ?1 COLLATE NOCASE AND id IS NOT ?2)",
        params![code, except_id],
        |row| row.get(0),
    )?)
}

pub fn insert(connection: &Connection, input: &SaveVialType) -> Result<i64, AppError> {
    connection.execute(
        "INSERT INTO vial_types (code, name, cap_color, default_volume_ml, common_uses, active, sort_order) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            input.code,
            input.name,
            input.cap_color,
            input.default_volume_ml,
            input.common_uses,
            input.active,
            input.sort_order
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

pub fn update(connection: &Connection, id: i64, input: &SaveVialType) -> Result<bool, AppError> {
    let changed = connection.execute(
        "UPDATE vial_types SET code = ?2, name = ?3, cap_color = ?4, default_volume_ml = ?5, \
         common_uses = ?6, active = ?7, sort_order = ?8 WHERE id = ?1",
        params![
            id,
            input.code,
            input.name,
            input.cap_color,
            input.default_volume_ml,
            input.common_uses,
            input.active,
            input.sort_order
        ],
    )?;
    Ok(changed > 0)
}

pub fn test_vials(connection: &Connection, lab_test_id: i64) -> Result<Vec<TestVial>, AppError> {
    let mut statement = connection.prepare(
        "SELECT ltv.vial_type_id, vt.name, vt.cap_color, ltv.volume_ml, ltv.quantity, ltv.notes \
         FROM lab_test_vials ltv JOIN vial_types vt ON vt.id = ltv.vial_type_id \
         WHERE ltv.lab_test_id = ?1 ORDER BY vt.sort_order, ltv.id",
    )?;
    let rows = statement.query_map(params![lab_test_id], |row| {
        Ok(TestVial {
            vial_type_id: row.get(0)?,
            vial_type_name: row.get(1)?,
            cap_color: row.get(2)?,
            volume_ml: row.get(3)?,
            quantity: row.get(4)?,
            notes: row.get(5)?,
        })
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn replace_test_vials(connection: &Connection, lab_test_id: i64, vials: &[TestVial]) -> Result<(), AppError> {
    connection.execute("DELETE FROM lab_test_vials WHERE lab_test_id = ?1", params![lab_test_id])?;
    for vial in vials {
        connection.execute(
            "INSERT INTO lab_test_vials (lab_test_id, vial_type_id, volume_ml, quantity, notes) \
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![lab_test_id, vial.vial_type_id, vial.volume_ml, vial.quantity, vial.notes],
        )?;
    }
    Ok(())
}
