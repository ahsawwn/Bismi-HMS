use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::db::repositories::token_repo;
use crate::errors::AppError;
use crate::models::lab::{
    CreateLabOrder, CreateLabProfile, CreateLabTest, LabOrder, LabOrderItem, LabOrderSummary,
    LabProfile, LabTest, RecordLabResult, RefuseLabItem, UpdateLabProfile, UpdateLabTest,
};

const TEST_COLUMNS: &str = "id, name, category, sample_type, price_paise, reference_range, \
     unit, active, created_at, code, formula, result_type, visibility, is_external, \
     (SELECT COUNT(*) FROM lab_order_items u WHERE u.lab_test_id = lab_tests.id), \
     (SELECT COUNT(*) FROM lab_order_items u WHERE u.lab_test_id = lab_tests.id \
        AND TRIM(COALESCE(u.result_value, '')) <> '')";

fn map_test(row: &Row<'_>) -> rusqlite::Result<LabTest> {
    Ok(LabTest {
        id: row.get(0)?,
        name: row.get(1)?,
        category: row.get(2)?,
        sample_type: row.get(3)?,
        price_paise: Some(row.get(4)?),
        reference_range: row.get(5)?,
        unit: row.get(6)?,
        active: row.get::<_, i64>(7)? != 0,
        created_at: row.get(8)?,
        code: row.get(9)?,
        formula: row.get(10)?,
        result_type: row.get(11)?,
        visibility: row.get(12)?,
        is_external: row.get::<_, i64>(13)? != 0,
        order_count: row.get(14)?,
        result_count: row.get(15)?,
        ranges: Vec::new(),
    })
}

pub fn list_tests(connection: &Connection, active_only: bool) -> Result<Vec<LabTest>, AppError> {
    let sql = format!(
        "SELECT {TEST_COLUMNS} FROM lab_tests {WHERE} ORDER BY name COLLATE NOCASE",
        WHERE = if active_only { "WHERE active = 1" } else { "" }
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map([], map_test)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn find_test(connection: &Connection, id: i64) -> Result<Option<LabTest>, AppError> {
    let sql = format!("SELECT {TEST_COLUMNS} FROM lab_tests WHERE id = ?1");
    Ok(connection
        .query_row(&sql, params![id], map_test)
        .optional()?)
}

pub fn create_test(connection: &Connection, input: &CreateLabTest) -> Result<LabTest, AppError> {
    connection.execute(
        "INSERT INTO lab_tests (name, category, sample_type, price_paise, reference_range, unit, \
         code, formula, result_type, visibility, is_external) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            input.name.trim(),
            normalized(input.category.as_deref()),
            normalized(input.sample_type.as_deref()),
            input.price_paise,
            normalized(input.reference_range.as_deref()),
            normalized(input.unit.as_deref()),
            normalized_code(input.code.as_deref()),
            normalized(input.formula.as_deref()),
            input.result_type,
            input.visibility,
            i64::from(input.is_external),
        ],
    )?;
    find_test(connection, connection.last_insert_rowid())?
        .ok_or_else(|| AppError::NotFound("created lab test".into()))
}

pub fn update_test(
    connection: &Connection,
    id: i64,
    input: &UpdateLabTest,
) -> Result<LabTest, AppError> {
    connection.execute(
        "UPDATE lab_tests SET name = ?2, category = ?3, sample_type = ?4, price_paise = ?5, \
         reference_range = ?6, unit = ?7, active = ?8, code = ?9, formula = ?10, \
         result_type = ?11, visibility = COALESCE(?12, visibility), is_external = ?13 WHERE id = ?1",
        params![
            id,
            input.name.trim(),
            normalized(input.category.as_deref()),
            normalized(input.sample_type.as_deref()),
            input.price_paise,
            normalized(input.reference_range.as_deref()),
            normalized(input.unit.as_deref()),
            i64::from(input.active),
            normalized_code(input.code.as_deref()),
            normalized(input.formula.as_deref()),
            input.result_type,
            input.visibility,
            i64::from(input.is_external),
        ],
    )?;
    find_test(connection, id)?.ok_or_else(|| AppError::NotFound(format!("lab test {id}")))
}

/// Formulas reference codes case-insensitively; store them upper-case.
fn normalized_code(value: Option<&str>) -> Option<String> {
    normalized(value).map(|code| code.to_uppercase())
}

/// Returns the id of the test owning `code`, if any.
pub fn find_test_id_by_code(connection: &Connection, code: &str) -> Result<Option<i64>, AppError> {
    Ok(connection
        .query_row(
            "SELECT id FROM lab_tests WHERE code = ?1 COLLATE NOCASE",
            params![code],
            |row| row.get(0),
        )
        .optional()?)
}

pub fn set_price(connection: &Connection, id: i64, price_paise: i64) -> Result<LabTest, AppError> {
    connection.execute(
        "UPDATE lab_tests SET price_paise = ?2 WHERE id = ?1",
        params![id, price_paise],
    )?;
    find_test(connection, id)?.ok_or_else(|| AppError::NotFound(format!("lab test {id}")))
}

const PROFILE_COLUMNS: &str =
    "id, name, description, category, sample_type, active, created_at, code, price_paise";

fn profile_test_ids(connection: &Connection, profile_id: i64) -> Result<Vec<i64>, AppError> {
    let mut statement = connection
        .prepare("SELECT lab_test_id FROM lab_profile_items WHERE profile_id = ?1 ORDER BY id")?;
    let ids = statement
        .query_map(params![profile_id], |row| row.get::<_, i64>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ids)
}

/// Maps a `PROFILE_COLUMNS` row; member test ids are filled in afterwards.
fn profile_from_row(row: &Row<'_>) -> rusqlite::Result<LabProfile> {
    Ok(LabProfile {
        id: row.get(0)?,
        name: row.get(1)?,
        description: row.get(2)?,
        category: row.get(3)?,
        sample_type: row.get(4)?,
        active: row.get::<_, i64>(5)? != 0,
        created_at: row.get(6)?,
        code: row.get(7)?,
        price_paise: Some(row.get(8)?),
        test_ids: Vec::new(),
        test_count: 0,
    })
}

fn with_tests(connection: &Connection, mut profile: LabProfile) -> Result<LabProfile, AppError> {
    profile.test_ids = profile_test_ids(connection, profile.id)?;
    profile.test_count = profile.test_ids.len();
    Ok(profile)
}

pub fn list_profiles(
    connection: &Connection,
    active_only: bool,
) -> Result<Vec<LabProfile>, AppError> {
    let sql = format!(
        "SELECT {PROFILE_COLUMNS} FROM lab_profiles {WHERE} ORDER BY name COLLATE NOCASE",
        WHERE = if active_only { "WHERE active = 1" } else { "" }
    );
    let mut statement = connection.prepare(&sql)?;
    let rows = statement
        .query_map([], profile_from_row)?
        .collect::<Result<Vec<_>, _>>()?;
    rows.into_iter()
        .map(|p| with_tests(connection, p))
        .collect()
}

pub fn find_profile(connection: &Connection, id: i64) -> Result<Option<LabProfile>, AppError> {
    let sql = format!("SELECT {PROFILE_COLUMNS} FROM lab_profiles WHERE id = ?1");
    let raw = connection
        .query_row(&sql, params![id], profile_from_row)
        .optional()?;
    raw.map(|p| with_tests(connection, p)).transpose()
}

fn set_profile_items(
    connection: &Connection,
    profile_id: i64,
    test_ids: &[i64],
) -> Result<(), AppError> {
    connection.execute(
        "DELETE FROM lab_profile_items WHERE profile_id = ?1",
        params![profile_id],
    )?;
    let mut statement = connection.prepare(
        "INSERT OR IGNORE INTO lab_profile_items (profile_id, lab_test_id) VALUES (?1, ?2)",
    )?;
    for test_id in test_ids {
        statement.execute(params![profile_id, test_id])?;
    }
    Ok(())
}

pub fn create_profile(
    connection: &Connection,
    input: &CreateLabProfile,
) -> Result<LabProfile, AppError> {
    connection.execute(
        "INSERT INTO lab_profiles (name, description, category, sample_type, code, price_paise)          VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            input.name.trim(),
            normalized(input.description.as_deref()),
            normalized(input.category.as_deref()),
            normalized(input.sample_type.as_deref()),
            normalized_code(input.code.as_deref()),
            input.price_paise,
        ],
    )?;
    let id = connection.last_insert_rowid();
    set_profile_items(connection, id, &input.test_ids)?;
    find_profile(connection, id)?.ok_or_else(|| AppError::NotFound("created lab profile".into()))
}

pub fn update_profile(
    connection: &Connection,
    id: i64,
    input: &UpdateLabProfile,
) -> Result<LabProfile, AppError> {
    connection.execute(
        "UPDATE lab_profiles SET name = ?2, description = ?3, category = ?4,          sample_type = ?5, active = ?6, code = ?7, price_paise = ?8 WHERE id = ?1",
        params![
            id,
            input.name.trim(),
            normalized(input.description.as_deref()),
            normalized(input.category.as_deref()),
            normalized(input.sample_type.as_deref()),
            i64::from(input.active),
            normalized_code(input.code.as_deref()),
            input.price_paise,
        ],
    )?;
    set_profile_items(connection, id, &input.test_ids)?;
    find_profile(connection, id)?.ok_or_else(|| AppError::NotFound(format!("lab profile {id}")))
}

/// Expand profiles into active test ids. The service validates every test
/// before charging, so an inactive or unknown id can never create a charge.
pub fn expand_profiles(connection: &Connection, profile_ids: &[i64]) -> Result<Vec<i64>, AppError> {
    if profile_ids.is_empty() {
        return Ok(Vec::new());
    }
    let mut expanded = Vec::new();
    for profile_id in profile_ids {
        let sql = "SELECT t.id FROM lab_profile_items i \
                   JOIN lab_tests t ON t.id = i.lab_test_id \
                   JOIN lab_profiles p ON p.id = i.profile_id \
                   WHERE i.profile_id = ?1 AND p.active = 1 AND t.active = 1 ORDER BY i.id";
        let mut statement = connection.prepare(sql)?;
        let ids = statement
            .query_map(params![profile_id], |row| row.get::<_, i64>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        if ids.is_empty() {
            return Err(AppError::Validation(format!(
                "profile {profile_id} has no active tests"
            )));
        }
        for id in ids {
            if !expanded.contains(&id) {
                expanded.push(id);
            }
        }
    }
    Ok(expanded)
}

fn order_select() -> String {
    format!(
        "SELECT o.id, o.visit_id, v.patient_id, p.name, o.status, o.ordered_at, \
         o.completed_at, o.notes, d.name, {}, p.cnic, o.is_referral, o.referral_shared_at \
         FROM lab_orders o \
         JOIN visits v ON v.id = o.visit_id \
         LEFT JOIN patients p ON p.id = v.patient_id \
         LEFT JOIN doctors d ON d.id = v.doctor_id",
        token_repo::VISIT_TOKEN_NUMBER
    )
}

fn map_order_summary(row: &Row<'_>) -> rusqlite::Result<LabOrderSummary> {
    Ok(LabOrderSummary {
        id: row.get(0)?,
        visit_id: row.get(1)?,
        patient_id: row.get(2)?,
        patient_name: row.get(3)?,
        status: row.get(4)?,
        ordered_at: row.get(5)?,
        completed_at: row.get(6)?,
        doctor_name: row.get(8)?,
        token_label: row.get::<_, Option<i64>>(9)?.map(token_repo::label),
        patient_cnic: row.get(10)?,
        test_count: 0,
        is_referral: row.get::<_, i64>(11)? != 0,
    })
}

const ITEM_SELECT: &str =
    "SELECT i.id, i.lab_order_id, i.lab_test_id, t.name, t.price_paise, \
     i.result_value, i.result_notes, i.completed_at, i.refused_at, i.refused_reason, i.ordered_via_profile_id, \
     i.auto_computed, COALESCE(t.result_type, 'numeric'), UPPER(t.code), t.formula, \
     i.manual_override_reason, i.manual_override_by, u.username, i.manual_override_at \
     FROM lab_order_items i JOIN lab_tests t ON t.id = i.lab_test_id \
     LEFT JOIN users u ON u.id = i.manual_override_by";

fn map_item(row: &Row<'_>) -> rusqlite::Result<LabOrderItem> {
    Ok(LabOrderItem {
        id: row.get(0)?,
        lab_order_id: row.get(1)?,
        lab_test_id: row.get(2)?,
        test_name: row.get(3)?,
        price_paise: Some(row.get(4)?),
        result_value: row.get(5)?,
        result_notes: row.get(6)?,
        completed_at: row.get(7)?,
        refused_at: row.get(8)?,
        refused_reason: row.get(9)?,
        ordered_via_profile_id: row.get(10)?,
        auto_computed: row.get::<_, i64>(11)? != 0,
        result_type: row.get(12)?,
        test_code: row.get(13)?,
        is_calculated: row
            .get::<_, Option<String>>(14)?
            .is_some_and(|f| !f.trim().is_empty()),
        formula: row.get(14)?,
        reference_range: None,
        is_critical: false,
        pending_inputs: Vec::new(),
        manual_override_reason: row.get(15)?,
        manual_override_by: row.get(16)?,
        manual_override_by_name: row.get(17)?,
        manual_override_at: row.get(18)?,
    })
}

fn order_items(connection: &Connection, order_id: i64) -> Result<Vec<LabOrderItem>, AppError> {
    let sql = format!("{ITEM_SELECT} WHERE i.lab_order_id = ?1 ORDER BY i.id");
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![order_id], map_item)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn order_detail(connection: &Connection, id: i64) -> Result<Option<LabOrder>, AppError> {
    let sql = format!("{} WHERE o.id = ?1", order_select());
    let Some(mut summary) = connection
        .query_row(&sql, params![id], map_order_summary)
        .optional()?
    else {
        return Ok(None);
    };
    let items = order_items(connection, id)?;
    summary.test_count = items.len() as i64;
    let (notes, referral_shared_at): (Option<String>, Option<String>) = connection.query_row(
        "SELECT notes, referral_shared_at FROM lab_orders WHERE id = ?1",
        params![id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    Ok(Some(LabOrder {
        id: summary.id,
        visit_id: summary.visit_id,
        patient_id: summary.patient_id,
        patient_name: summary.patient_name,
        patient_cnic: summary.patient_cnic,
        doctor_name: summary.doctor_name,
        token_label: summary.token_label,
        status: summary.status,
        ordered_at: summary.ordered_at,
        completed_at: summary.completed_at,
        notes,
        is_referral: summary.is_referral,
        referral_shared_at,
        items,
    }))
}

pub fn list_orders(connection: &Connection, limit: i64) -> Result<Vec<LabOrderSummary>, AppError> {
    let sql = format!("{} ORDER BY o.id DESC LIMIT ?1", order_select());
    let mut statement = connection.prepare(&sql)?;
    let rows = statement.query_map(params![limit], |row| {
        let mut summary = map_order_summary(row)?;
        let count: i64 = connection.query_row(
            "SELECT COUNT(*) FROM lab_order_items WHERE lab_order_id = ?1",
            params![summary.id],
            |row| row.get(0),
        )?;
        summary.test_count = count;
        Ok(summary)
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn list_visit_orders(
    connection: &Connection,
    visit_id: i64,
) -> Result<Vec<LabOrder>, AppError> {
    let sql = format!("{} WHERE o.visit_id = ?1 ORDER BY o.id DESC", order_select());
    let mut statement = connection.prepare(&sql)?;
    let ids: Vec<i64> = statement
        .query_map(params![visit_id], |row| row.get::<_, i64>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    ids.into_iter()
        .filter_map(|id| order_detail(connection, id).transpose())
        .collect()
}

pub fn list_patient_orders(
    connection: &Connection,
    patient_id: i64,
) -> Result<Vec<LabOrder>, AppError> {
    let sql = format!("{} WHERE v.patient_id = ?1 ORDER BY o.id DESC", order_select());
    let mut statement = connection.prepare(&sql)?;
    let ids: Vec<i64> = statement
        .query_map(params![patient_id], |row| row.get::<_, i64>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    ids.into_iter()
        .filter_map(|id| order_detail(connection, id).transpose())
        .collect()
}

pub fn find_order(connection: &Connection, id: i64) -> Result<Option<LabOrder>, AppError> {
    order_detail(connection, id)
}

pub fn visit_id_for(connection: &Connection, id: i64) -> Result<Option<i64>, AppError> {
    Ok(connection
        .query_row(
            "SELECT visit_id FROM lab_orders WHERE id = ?1",
            params![id],
            |row| row.get(0),
        )
        .optional()?)
}

/// The doctor of the order's visit, if the visit has one.
pub fn visit_doctor_id_for(connection: &Connection, id: i64) -> Result<Option<i64>, AppError> {
    Ok(connection
        .query_row(
            "SELECT v.doctor_id FROM lab_orders o JOIN visits v ON v.id = o.visit_id WHERE o.id = ?1",
            params![id],
            |row| row.get::<_, Option<i64>>(0),
        )
        .optional()?
        .flatten())
}

/// One row for `lab_order_items`. `charge_id` is the item's own unpaid charge
/// (so a refusal can void exactly that charge); it is `None` for members of a
/// bundle-priced profile, which share the profile's single charge.
pub struct NewOrderItem {
    pub test_id: i64,
    pub charge_id: Option<i64>,
    pub profile_id: Option<i64>,
}

pub fn create_order(
    connection: &Connection,
    input: &CreateLabOrder,
    items: &[NewOrderItem],
) -> Result<LabOrder, AppError> {
    connection.execute(
        "INSERT INTO lab_orders (visit_id, notes) VALUES (?1, ?2)",
        params![input.visit_id, normalized(input.notes.as_deref())],
    )?;
    let id = connection.last_insert_rowid();
    for item in items {
        connection.execute(
            "INSERT INTO lab_order_items \
             (lab_order_id, lab_test_id, charge_id, ordered_via_profile_id) \
             VALUES (?1, ?2, ?3, ?4)",
            params![id, item.test_id, item.charge_id, item.profile_id],
        )?;
    }
    order_detail(connection, id)?.ok_or_else(|| AppError::NotFound("created lab order".into()))
}

pub fn set_status(connection: &Connection, id: i64, status: &str) -> Result<LabOrder, AppError> {
    let completed_at = if status == "completed" {
        Some(chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string())
    } else {
        None
    };
    connection.execute(
        "UPDATE lab_orders SET status = ?2, completed_at = ?3 WHERE id = ?1",
        params![id, status, completed_at],
    )?;
    order_detail(connection, id)?.ok_or_else(|| AppError::NotFound(format!("lab order {id}")))
}

pub fn find_item(connection: &Connection, item_id: i64) -> Result<Option<LabOrderItem>, AppError> {
    let sql = format!("{ITEM_SELECT} WHERE i.id = ?1");
    Ok(connection
        .query_row(&sql, params![item_id], map_item)
        .optional()?)
}

pub fn record_result(
    connection: &Connection,
    item_id: i64,
    input: &RecordLabResult,
) -> Result<LabOrderItem, AppError> {
    let completed_at = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    connection.execute(
        "UPDATE lab_order_items SET result_value = ?2, result_notes = ?3, completed_at = ?4 \
         WHERE id = ?1 AND refused_at IS NULL",
        params![
            item_id,
            normalized(input.result_value.as_deref()),
            normalized(input.result_notes.as_deref()),
            completed_at
        ],
    )?;
    let sql = format!("{ITEM_SELECT} WHERE i.id = ?1");
    connection
        .query_row(&sql, params![item_id], map_item)
        .map_err(AppError::from)
}

/// Writes a manual value over a calculated test's result, recording who
/// overrode it and why. `compute_calculated_results` will not touch this item
/// again until `clear_override` reverts it.
pub fn record_override_result(
    connection: &Connection,
    item_id: i64,
    result_value: Option<&str>,
    reason: &str,
    by_user_id: i64,
) -> Result<LabOrderItem, AppError> {
    let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    connection.execute(
        "UPDATE lab_order_items SET result_value = ?2, completed_at = ?3, auto_computed = 0, \
         manual_override_reason = ?4, manual_override_by = ?5, manual_override_at = ?3 \
         WHERE id = ?1 AND refused_at IS NULL",
        params![item_id, normalized(result_value), now, reason, by_user_id],
    )?;
    let sql = format!("{ITEM_SELECT} WHERE i.id = ?1");
    connection
        .query_row(&sql, params![item_id], map_item)
        .map_err(AppError::from)
}

/// Reverts an overridden item back to the formula engine's control. The next
/// `compute_calculated_results` pass will recompute its value.
pub fn clear_override(connection: &Connection, item_id: i64) -> Result<LabOrderItem, AppError> {
    connection.execute(
        "UPDATE lab_order_items SET result_value = NULL, completed_at = NULL, auto_computed = 0, \
         manual_override_reason = NULL, manual_override_by = NULL, manual_override_at = NULL \
         WHERE id = ?1 AND refused_at IS NULL",
        params![item_id],
    )?;
    let sql = format!("{ITEM_SELECT} WHERE i.id = ?1");
    connection
        .query_row(&sql, params![item_id], map_item)
        .map_err(AppError::from)
}

/// Marks one test as refused. The compare-and-set makes a double refusal a
/// domain conflict instead of overwriting the original reason.
pub fn refuse_item(
    connection: &Connection,
    item_id: i64,
    input: &RefuseLabItem,
) -> Result<bool, AppError> {
    let reason = normalized(Some(input.reason.as_str()))
        .ok_or_else(|| AppError::Validation("refusal reason must not be empty".into()))?;
    let refused_at = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    Ok(connection.execute(
        "UPDATE lab_order_items SET refused_at = ?2, refused_reason = ?3, \
         result_value = NULL, result_notes = NULL, completed_at = NULL \
         WHERE id = ?1 AND refused_at IS NULL",
        params![item_id, refused_at, reason],
    )? == 1)
}

pub fn charge_id_for_item(connection: &Connection, item_id: i64) -> Result<Option<i64>, AppError> {
    Ok(connection
        .query_row(
            "SELECT charge_id FROM lab_order_items WHERE id = ?1",
            params![item_id],
            // Profile tests share one charge, so their own charge_id is NULL.
            |row| row.get::<_, Option<i64>>(0),
        )
        .optional()?
        .flatten())
}

pub fn order_id_for_item(connection: &Connection, item_id: i64) -> Result<Option<i64>, AppError> {
    Ok(connection
        .query_row(
            "SELECT lab_order_id FROM lab_order_items WHERE id = ?1",
            params![item_id],
            |row| row.get(0),
        )
        .optional()?)
}

fn normalized(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}
