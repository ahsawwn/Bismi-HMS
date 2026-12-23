use std::path::Path;

use rusqlite::Connection;

use crate::db::{
    self,
    repositories::{lab_repo, visit_repo},
};
use crate::errors::AppError;
use crate::models::lab::{
    CreateLabOrder, CreateLabProfile, CreateLabTest, LabOrder, LabOrderItem, LabOrderSummary,
    LabProfile, LabTest, RecordLabResult, RefuseLabItem, SetLabOrderStatus, SetLabTestPrice,
    UpdateLabProfile, UpdateLabTest,
};
use crate::models::user::{Role, SessionUser};
use crate::models::visit::CreateVisitCharge;
use crate::services::events::EventBus;
pub use crate::services::lab_catalog::{bulk_update as bulk_update_tests, delete_test, seed_common};
pub use crate::services::lab_history::get_lab_history_for_report;
use crate::services::lab_test_rules::{self, TestDefinition};
use crate::services::{audit_service, doctor_scope, lab_notifications, lab_ranges, visit_service};

const STATUSES: [&str; 4] = ["ordered", "in_progress", "completed", "cancelled"];

pub fn list_tests(db_path: &Path, active_only: bool) -> Result<Vec<LabTest>, AppError> {
    let connection = db::open(db_path)?;
    lab_test_rules::with_ranges_all(&connection, lab_repo::list_tests(&connection, active_only)?)
}

/// Doctors and lab staff work on tests and results, never on billing amounts.
fn hides_prices(actor: &SessionUser) -> bool {
    matches!(actor.role, Role::Doctor | Role::Lab | Role::Nurse | Role::Cleaner)
}

/// Referral (`lab_only`) tests are the lab's to add: reception and doctors
/// never see them in a picker. Admin and lab read the whole catalogue.
fn sees_lab_only(actor: &SessionUser) -> bool {
    matches!(actor.role, Role::Admin | Role::Lab)
}

pub const LAB_ONLY: &str = "lab_only";

fn redact_test(mut test: LabTest, actor: &SessionUser) -> LabTest {
    if hides_prices(actor) {
        test.price_paise = None;
    }
    test
}

fn redact_item(mut item: LabOrderItem, actor: &SessionUser) -> LabOrderItem {
    if hides_prices(actor) {
        item.price_paise = None;
    }
    item
}

fn redact_order(mut order: LabOrder, actor: &SessionUser) -> LabOrder {
    if hides_prices(actor) {
        for item in &mut order.items {
            item.price_paise = None;
        }
    }
    order
}

pub fn list_tests_for(
    db_path: &Path,
    active_only: bool,
    actor: &SessionUser,
) -> Result<Vec<LabTest>, AppError> {
    Ok(list_tests(db_path, active_only)?
        .into_iter()
        .filter(|test| sees_lab_only(actor) || test.visibility != LAB_ONLY)
        .map(|test| redact_test(test, actor))
        .collect())
}

pub fn list_visit_orders_for(
    db_path: &Path,
    visit_id: i64,
    actor: &SessionUser,
) -> Result<Vec<LabOrder>, AppError> {
    doctor_scope::ensure_visit_access(&db::open(db_path)?, actor, visit_id)?;
    Ok(list_visit_orders(db_path, visit_id)?
        .into_iter()
        .map(|order| redact_order(order, actor))
        .collect())
}

pub fn list_patient_orders_for(
    db_path: &Path,
    patient_id: i64,
    actor: &SessionUser,
) -> Result<Vec<LabOrder>, AppError> {
    let conn = db::open(db_path)?;
    doctor_scope::ensure_patient_read(&conn, actor, patient_id)?;
    let visits = match doctor_scope::read_scope(&conn, actor)? {
        Some(id) => Some(doctor_scope::doctor_visit_ids(&conn, id)?),
        None => None,
    };
    Ok(list_patient_orders(db_path, patient_id)?
        .into_iter()
        .filter(|order| {
            visits
                .as_ref()
                .is_none_or(|ids| ids.contains(&order.visit_id))
        })
        .map(|order| redact_order(order, actor))
        .collect())
}

pub fn get_order_for(db_path: &Path, id: i64, actor: &SessionUser) -> Result<LabOrder, AppError> {
    let order = get_order(db_path, id)?;
    doctor_scope::ensure_visit_access(&db::open(db_path)?, actor, order.visit_id)?;
    Ok(redact_order(order, actor))
}

pub fn list_orders_for(
    db_path: &Path,
    actor: &SessionUser,
) -> Result<Vec<LabOrderSummary>, AppError> {
    let conn = db::open(db_path)?;
    let orders = lab_repo::list_orders(&conn, 500)?;
    let Some(doctor_id) = doctor_scope::scope(actor) else {
        return Ok(orders);
    };
    let visits = doctor_scope::doctor_visit_ids(&conn, doctor_id)?;
    Ok(orders
        .into_iter()
        .filter(|o| visits.contains(&o.visit_id))
        .collect())
}

/// The lab hears about every committed order from here, not from a screen.
pub fn create_order_for(
    db_path: &Path,
    events: &EventBus,
    input: CreateLabOrder,
    actor: &SessionUser,
) -> Result<LabOrder, AppError> {
    doctor_scope::ensure_visit_access(&db::open(db_path)?, actor, input.visit_id)?;
    let order = create_order(db_path, input)?;
    lab_notifications::order_created(db_path, events, &order, actor);
    Ok(redact_order(order, actor))
}

/// Runs a lab write and, when it made the order's report ready (the status flip,
/// or the last result of an order already completed), notifies reception and the
/// visit's doctor.
fn notifying_when_ready<T>(
    db_path: &Path,
    events: &EventBus,
    order_id: i64,
    actor: &SessionUser,
    write: impl FnOnce() -> Result<T, AppError>,
) -> Result<T, AppError> {
    let was_ready = lab_notifications::find_ready(db_path, order_id)?.is_some();
    let written = write()?;
    if !was_ready {
        match lab_notifications::find_ready(db_path, order_id) {
            Ok(Some(mut order)) => {
                lab_notifications::report_ready(db_path, events, &order, actor);
                lab_notifications::results_ready_for_doctor(db_path, events, &order, actor);
                // `find_ready`'s order is unenriched; critical detection needs
                // `is_critical`, resolved the same way result-entry reads do.
                match db::open(db_path).and_then(|conn| {
                    crate::services::lab_results::enrich_order(&conn, &mut order)
                }) {
                    Ok(()) => lab_notifications::critical_values_for_doctor(
                        db_path, events, &order, actor,
                    ),
                    Err(error) => lab_notifications::log(Err(error)),
                }
            }
            Ok(None) => {}
            // The write is committed; failing it now would make the client retry.
            Err(error) => lab_notifications::log(Err(error)),
        }
    }
    Ok(written)
}

fn order_of_item(db_path: &Path, item_id: i64) -> Result<i64, AppError> {
    lab_repo::order_id_for_item(&db::open(db_path)?, item_id)?
        .ok_or_else(|| AppError::NotFound(format!("lab order item {item_id}")))
}

pub fn set_order_status_for(
    db_path: &Path,
    events: &EventBus,
    id: i64,
    input: SetLabOrderStatus,
    actor: &SessionUser,
) -> Result<LabOrder, AppError> {
    let order = notifying_when_ready(db_path, events, id, actor, || {
        set_order_status(db_path, id, input)
    })?;
    if matches!(order.status.as_str(), "completed" | "cancelled") {
        lab_notifications::order_closed(db_path, id);
    }
    Ok(redact_order(order, actor))
}

pub fn record_result_for(
    db_path: &Path,
    events: &EventBus,
    id: i64,
    input: RecordLabResult,
    actor: &SessionUser,
) -> Result<LabOrderItem, AppError> {
    let order_id = order_of_item(db_path, id)?;
    let item = notifying_when_ready(db_path, events, order_id, actor, || {
        record_result(db_path, id, input, actor)
    })?;
    Ok(redact_item(item, actor))
}

/// Reverts a manually overridden item back to the formula engine's control.
pub fn clear_result_override_for(
    db_path: &Path,
    events: &EventBus,
    id: i64,
    actor: &SessionUser,
) -> Result<LabOrderItem, AppError> {
    let order_id = order_of_item(db_path, id)?;
    let item = notifying_when_ready(db_path, events, order_id, actor, || {
        clear_result_override(db_path, id, actor)
    })?;
    Ok(redact_item(item, actor))
}

pub fn refuse_item_for(
    db_path: &Path,
    events: &EventBus,
    id: i64,
    input: RefuseLabItem,
    actor: &SessionUser,
) -> Result<LabOrderItem, AppError> {
    let order_id = order_of_item(db_path, id)?;
    let item = notifying_when_ready(db_path, events, order_id, actor, || {
        refuse_item(db_path, id, input, &actor.username)
    })?;
    Ok(redact_item(item, actor))
}

pub fn create_test(db_path: &Path, input: CreateLabTest) -> Result<LabTest, AppError> {
    validate_test(&input.name, input.price_paise, input.category.as_deref())?;
    validate_visibility(&input.visibility)?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    lab_test_rules::validate(
        &transaction,
        &definition_of(
            &input.code,
            &input.formula,
            &input.result_type,
            &input.ranges,
        ),
    )?;
    let test = lab_repo::create_test(&transaction, &input)?;
    lab_ranges::replace_ranges(&transaction, test.id, &input.ranges)?;
    let test = lab_test_rules::with_ranges(&transaction, test)?;
    transaction.commit()?;
    Ok(test)
}

pub fn update_test(db_path: &Path, id: i64, input: UpdateLabTest) -> Result<LabTest, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    validate_test(&input.name, input.price_paise, input.category.as_deref())?;
    if let Some(visibility) = &input.visibility {
        validate_visibility(visibility)?;
    }
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    lab_test_rules::validate(
        &transaction,
        &definition_of(
            &input.code,
            &input.formula,
            &input.result_type,
            &input.ranges,
        ),
    )?;
    crate::services::lab_catalog::check_update(&transaction, id, &input)?;
    let test = lab_repo::update_test(&transaction, id, &input)?;
    lab_ranges::replace_ranges(&transaction, test.id, &input.ranges)?;
    let test = lab_test_rules::with_ranges(&transaction, test)?;
    transaction.commit()?;
    Ok(test)
}

/// Lab staff may manage test metadata but never billing amounts: their writes
/// force the price to zero on create and preserve the stored price on update.
pub fn create_test_for(
    db_path: &Path,
    mut input: CreateLabTest,
    actor: &SessionUser,
) -> Result<LabTest, AppError> {
    if hides_prices(actor) {
        input.price_paise = 0;
    }
    Ok(redact_test(create_test(db_path, input)?, actor))
}

pub fn update_test_for(
    db_path: &Path,
    id: i64,
    mut input: UpdateLabTest,
    actor: &SessionUser,
) -> Result<LabTest, AppError> {
    if hides_prices(actor) {
        let connection = db::open(db_path)?;
        let existing = lab_repo::find_test(&connection, id)?
            .ok_or_else(|| AppError::NotFound(format!("lab test {id}")))?;
        input.price_paise = existing.price_paise.unwrap_or(0);
    }
    Ok(redact_test(update_test(db_path, id, input)?, actor))
}

/// Prices are an admin-only concern and travel through their own command.
pub fn set_price(db_path: &Path, id: i64, input: SetLabTestPrice) -> Result<LabTest, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    validate_test("priced test", input.price_paise, None)?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let test = lab_repo::set_price(&transaction, id, input.price_paise)?;
    transaction.commit()?;
    Ok(test)
}

fn redact_profile(mut profile: LabProfile, actor: &SessionUser) -> LabProfile {
    if hides_prices(actor) {
        profile.price_paise = None;
    }
    profile
}

pub fn list_profiles_for(db_path: &Path, actor: &SessionUser) -> Result<Vec<LabProfile>, AppError> {
    Ok(lab_repo::list_profiles(&db::open(db_path)?, false)?
        .into_iter()
        .map(|profile| redact_profile(profile, actor))
        .collect())
}

pub fn get_profile_for(
    db_path: &Path,
    id: i64,
    actor: &SessionUser,
) -> Result<LabProfile, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    let profile = lab_repo::find_profile(&db::open(db_path)?, id)?
        .ok_or_else(|| AppError::NotFound(format!("lab profile {id}")))?;
    Ok(redact_profile(profile, actor))
}

fn audit_profile(
    connection: &rusqlite::Connection,
    event: &str,
    profile: &LabProfile,
    actor: &SessionUser,
) -> Result<(), AppError> {
    audit_service::record_in(
        connection,
        event,
        "lab_profile",
        Some(&profile.id.to_string()),
        &format!(
            "{} ({} tests, bundle price {} paise)",
            profile.name,
            profile.test_count,
            profile.price_paise.unwrap_or(0)
        ),
        Some(&actor.username),
    )
}

fn validate_profile(name: &str, test_ids: &[i64], price_paise: i64) -> Result<(), AppError> {
    if price_paise < 0 {
        return Err(AppError::Validation(
            "bundle price cannot be negative".into(),
        ));
    }
    let name = name.trim();
    if name.is_empty() || name.len() > 100 {
        return Err(AppError::Validation(
            "profile name must be 1-100 characters".into(),
        ));
    }
    let mut unique = test_ids.to_vec();
    unique.sort_unstable();
    unique.dedup();
    if unique.len() < 2 {
        return Err(AppError::Validation(
            "a profile needs at least two different tests".into(),
        ));
    }
    if test_ids.len() > 100 {
        return Err(AppError::Validation("at most 100 tests per profile".into()));
    }
    Ok(())
}

fn assert_profile_tests(
    connection: &rusqlite::Connection,
    test_ids: &[i64],
) -> Result<(), AppError> {
    for test_id in test_ids {
        if *test_id <= 0 {
            return Err(AppError::Validation("testId must be positive".into()));
        }
        let test = lab_repo::find_test(connection, *test_id)?
            .ok_or_else(|| AppError::NotFound(format!("lab test {test_id}")))?;
        if !test.active {
            return Err(AppError::Validation(format!(
                "lab test {} is inactive",
                test.name
            )));
        }
    }
    Ok(())
}

pub fn create_profile_for(
    db_path: &Path,
    mut input: CreateLabProfile,
    actor: &SessionUser,
) -> Result<LabProfile, AppError> {
    validate_profile(&input.name, &input.test_ids, input.price_paise)?;
    if actor.role != Role::Admin {
        input.price_paise = 0;
    }
    let mut connection = db::open(db_path)?;
    assert_profile_tests(&connection, &input.test_ids)?;
    input.test_ids.dedup();
    let transaction = connection.transaction()?;
    let profile = lab_repo::create_profile(&transaction, &input)?;
    audit_profile(&transaction, "LAB_PROFILE_CREATED", &profile, actor)?;
    transaction.commit()?;
    Ok(redact_profile(profile, actor))
}

pub fn update_profile_for(
    db_path: &Path,
    id: i64,
    mut input: UpdateLabProfile,
    actor: &SessionUser,
) -> Result<LabProfile, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    validate_profile(&input.name, &input.test_ids, input.price_paise)?;
    let mut connection = db::open(db_path)?;
    if actor.role != Role::Admin {
        let existing = lab_repo::find_profile(&connection, id)?
            .ok_or_else(|| AppError::NotFound(format!("lab profile {id}")))?;
        input.price_paise = existing.price_paise.unwrap_or(0);
    }
    assert_profile_tests(&connection, &input.test_ids)?;
    input.test_ids.dedup();
    let transaction = connection.transaction()?;
    let profile = lab_repo::update_profile(&transaction, id, &input)?;
    audit_profile(&transaction, "LAB_PROFILE_UPDATED", &profile, actor)?;
    transaction.commit()?;
    Ok(redact_profile(profile, actor))
}

pub fn list_visit_orders(db_path: &Path, visit_id: i64) -> Result<Vec<LabOrder>, AppError> {
    if visit_id <= 0 {
        return Err(AppError::Validation("visitId must be positive".into()));
    }
    let conn = db::open(db_path)?;
    let mut orders = lab_repo::list_visit_orders(&conn, visit_id)?;
    crate::services::lab_results::enrich_orders(&conn, &mut orders)?;
    Ok(orders)
}

pub fn list_patient_orders(db_path: &Path, patient_id: i64) -> Result<Vec<LabOrder>, AppError> {
    if patient_id <= 0 {
        return Err(AppError::Validation("patientId must be positive".into()));
    }
    let conn = db::open(db_path)?;
    let mut orders = lab_repo::list_patient_orders(&conn, patient_id)?;
    crate::services::lab_results::enrich_orders(&conn, &mut orders)?;
    Ok(orders)
}

pub fn get_order(db_path: &Path, id: i64) -> Result<LabOrder, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    let conn = db::open(db_path)?;
    let mut order = lab_repo::find_order(&conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("lab order {id}")))?;
    crate::services::lab_results::enrich_order(&conn, &mut order)?;
    Ok(order)
}

/// Creates an order with unpaid `lab` charges. A profile with a bundle price
/// gets one "{name} (Profile)" charge and its member items carry no charge of
/// their own (refusing one member never voids the bundle). A profile priced 0
/// falls back to one charge per test. A test already covered by an earlier
/// profile is never charged twice. Individually ordered tests keep their own
/// charge id so a refusal can void that exact unpaid charge. Cancelling an
/// order still never removes charges.
pub fn create_order(db_path: &Path, input: CreateLabOrder) -> Result<LabOrder, AppError> {
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let order = create_order_in(&transaction, input)?;
    transaction.commit()?;
    Ok(order)
}

/// Transaction-safe order creation shared with the lab intake flow. Refuses
/// referral (`lab_only`) tests: those go through `create_referral_order_in`.
pub(crate) fn create_order_in(
    connection: &Connection,
    input: CreateLabOrder,
) -> Result<LabOrder, AppError> {
    create_order_with(connection, input, false)
}

/// The lab's referral flow: the only path that may order `lab_only` tests.
pub(crate) fn create_referral_order_in(
    connection: &Connection,
    input: CreateLabOrder,
) -> Result<LabOrder, AppError> {
    create_order_with(connection, input, true)
}

fn create_order_with(
    connection: &Connection,
    input: CreateLabOrder,
    allow_lab_only: bool,
) -> Result<LabOrder, AppError> {
    if input.visit_id <= 0 {
        return Err(AppError::Validation("visitId must be positive".into()));
    }
    validate_optional(&input.notes, 500, "notes")?;
    visit_service::assert_mutable_on(connection, input.visit_id)?;

    let mut items: Vec<lab_repo::NewOrderItem> = Vec::new();
    let covered = |items: &[lab_repo::NewOrderItem], id: i64| items.iter().any(|i| i.test_id == id);
    // Profiles are expanded server-side so prices, active flags and test
    // membership are always checked against the database, not the client.
    let mut seen_profiles: Vec<i64> = Vec::new();
    for profile_id in &input.profile_ids {
        if seen_profiles.contains(profile_id) {
            continue;
        }
        seen_profiles.push(*profile_id);
        let profile = lab_repo::find_profile(connection, *profile_id)?
            .ok_or_else(|| AppError::NotFound(format!("lab profile {profile_id}")))?;
        let member_ids = lab_repo::expand_profiles(connection, &[*profile_id])?;
        let bundle_price = profile.price_paise.unwrap_or(0);
        let bundled = bundle_price > 0;
        if bundled {
            let description = profile_charge_description(connection, &profile.name, &member_ids, bundle_price)?;
            add_lab_charge(connection, input.visit_id, description, bundle_price)?;
        }
        for test_id in member_ids {
            if covered(&items, test_id) {
                continue;
            }
            let charge_id = if bundled {
                None
            } else {
                Some(charge_for_test(connection, input.visit_id, test_id)?)
            };
            items.push(lab_repo::NewOrderItem {
                test_id,
                charge_id,
                profile_id: Some(*profile_id),
            });
        }
    }
    for test_id in &input.test_ids {
        if *test_id <= 0 {
            return Err(AppError::Validation("testId must be positive".into()));
        }
        if covered(&items, *test_id) {
            continue;
        }
        let charge_id = Some(charge_for_test(connection, input.visit_id, *test_id)?);
        items.push(lab_repo::NewOrderItem {
            test_id: *test_id,
            charge_id,
            profile_id: None,
        });
    }
    if items.is_empty() {
        return Err(AppError::Validation("select at least one lab test".into()));
    }
    if items.len() > 100 {
        return Err(AppError::Validation("at most 100 tests per order".into()));
    }
    if !allow_lab_only {
        for item in &items {
            let test = lab_repo::find_test(connection, item.test_id)?
                .ok_or_else(|| AppError::NotFound(format!("lab test {}", item.test_id)))?;
            if test.visibility == LAB_ONLY {
                return Err(AppError::Domain {
                    code: "LAB_ONLY_TEST",
                    message: format!("{} is a referral test; the lab orders it from Referral Tests", test.name),
                });
            }
        }
    }
    lab_repo::create_order(connection, &input, &items)
}

/// "Iron Studies (Profile) · individual total Rs 2,300.00" — the individual
/// total only when it differs from the bundle price.
fn profile_charge_description(
    connection: &Connection,
    name: &str,
    member_ids: &[i64],
    bundle_price: i64,
) -> Result<String, AppError> {
    let mut individual = 0;
    for id in member_ids {
        if let Some(test) = lab_repo::find_test(connection, *id)? {
            individual += test.price_paise.unwrap_or(0);
        }
    }
    Ok(if individual > 0 && individual != bundle_price {
        format!(
            "{name} (Profile) · individual total {}",
            crate::reports::pdf::format_pkr(individual)
        )
    } else {
        format!("{name} (Profile)")
    })
}

fn add_lab_charge(
    connection: &rusqlite::Connection,
    visit_id: i64,
    description: String,
    amount_paise: i64,
) -> Result<i64, AppError> {
    let charge = visit_repo::add_charge(
        connection,
        &CreateVisitCharge {
            visit_id,
            category: "lab".into(),
            description,
            amount_paise,
            paid_method: None,
            paid_reference: None,
        },
    )?;
    Ok(charge.id)
}

/// Validates an active test and books its own unpaid charge.
fn charge_for_test(
    connection: &rusqlite::Connection,
    visit_id: i64,
    test_id: i64,
) -> Result<i64, AppError> {
    let test = lab_repo::find_test(connection, test_id)?
        .ok_or_else(|| AppError::NotFound(format!("lab test {test_id}")))?;
    if !test.active {
        return Err(AppError::Validation(format!(
            "lab test {} is inactive",
            test.name
        )));
    }
    add_lab_charge(
        connection,
        visit_id,
        test.name,
        test.price_paise.unwrap_or(0),
    )
}

pub fn set_order_status(
    db_path: &Path,
    id: i64,
    input: SetLabOrderStatus,
) -> Result<LabOrder, AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    if !STATUSES.contains(&input.status.as_str()) {
        return Err(AppError::Validation("invalid lab order status".into()));
    }
    let mut connection = db::open(db_path)?;
    let visit_id = lab_repo::visit_id_for(&connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("lab order {id}")))?;
    visit_service::assert_not_cancelled_on(&connection, visit_id)?;
    let transaction = connection.transaction()?;
    let order = lab_repo::set_status(&transaction, id, &input.status)?;
    transaction.commit()?;
    Ok(order)
}

pub fn record_result(
    db_path: &Path,
    item_id: i64,
    input: RecordLabResult,
    actor: &SessionUser,
) -> Result<LabOrderItem, AppError> {
    if item_id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    validate_optional(&input.result_value, 1000, "resultValue")?;
    validate_optional(&input.result_notes, 1000, "resultNotes")?;
    let mut connection = db::open(db_path)?;
    let order_id = lab_repo::order_id_for_item(&connection, item_id)?
        .ok_or_else(|| AppError::NotFound(format!("lab order item {item_id}")))?;
    let visit_id = lab_repo::visit_id_for(&connection, order_id)?
        .ok_or_else(|| AppError::NotFound(format!("lab order {order_id}")))?;
    visit_service::assert_not_cancelled_on(&connection, visit_id)?;
    let existing = lab_repo::find_item(&connection, item_id)?
        .ok_or_else(|| AppError::NotFound(format!("lab order item {item_id}")))?;
    if existing.refused_at.is_some() {
        return Err(AppError::Domain {
            code: "LAB_ITEM_REFUSED",
            message: format!(
                "Test {} was refused: {}",
                existing.test_name,
                existing
                    .refused_reason
                    .as_deref()
                    .unwrap_or("no reason recorded")
            ),
        });
    }
    if existing.auto_computed || existing.is_calculated {
        if !input.manual_override {
            return Err(AppError::Domain {
                code: "LAB_AUTO_COMPUTED",
                message: format!("{} is calculated automatically", existing.test_name),
            });
        }
        let reason = input
            .manual_reason
            .as_deref()
            .map(str::trim)
            .unwrap_or_default();
        if reason.chars().count() < 10 {
            return Err(AppError::Validation(
                "manualReason must be at least 10 characters".into(),
            ));
        }
        let transaction = connection.transaction()?;
        let item = lab_repo::record_override_result(
            &transaction,
            item_id,
            input.result_value.as_deref(),
            reason,
            actor.id,
        )?;
        audit_service::record_in(
            &transaction,
            "lab_result.manual_override",
            "lab_order_item",
            Some(&item_id.to_string()),
            &format!(
                "Overrode calculated test {} on order {order_id}: {reason}",
                existing.test_name
            ),
            Some(&actor.username),
        )?;
        transaction.commit()?;
        return crate::services::lab_results::enrich_item(&connection, item);
    }
    let transaction = connection.transaction()?;
    let item = lab_repo::record_result(&transaction, item_id, &input)?;
    crate::services::lab_formula::compute_calculated_results(order_id, &transaction)?;
    transaction.commit()?;
    crate::services::lab_results::enrich_item(&connection, item)
}

/// Reverts an overridden item; the next result save on any input it depends
/// on will recompute it.
pub fn clear_result_override(
    db_path: &Path,
    item_id: i64,
    actor: &SessionUser,
) -> Result<LabOrderItem, AppError> {
    if item_id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    let mut connection = db::open(db_path)?;
    let order_id = lab_repo::order_id_for_item(&connection, item_id)?
        .ok_or_else(|| AppError::NotFound(format!("lab order item {item_id}")))?;
    let existing = lab_repo::find_item(&connection, item_id)?
        .ok_or_else(|| AppError::NotFound(format!("lab order item {item_id}")))?;
    if existing.manual_override_reason.is_none() {
        return Err(AppError::Validation(
            "item has no manual override to revert".into(),
        ));
    }
    let transaction = connection.transaction()?;
    let item = lab_repo::clear_override(&transaction, item_id)?;
    crate::services::lab_formula::compute_calculated_results(order_id, &transaction)?;
    audit_service::record_in(
        &transaction,
        "lab_result.override_reverted",
        "lab_order_item",
        Some(&item_id.to_string()),
        &format!("Reverted manual override on test {}", existing.test_name),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    crate::services::lab_results::enrich_item(&connection, item)
}

/// Refusing one test never deletes it: the item is marked refused and its
/// linked charge is voided in the same transaction only when still unpaid.
/// Paid charges remain on the invoice and the whole action is audited.
pub fn refuse_item(
    db_path: &Path,
    item_id: i64,
    input: RefuseLabItem,
    actor: &str,
) -> Result<LabOrderItem, AppError> {
    if item_id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    if input.reason.trim().is_empty() || input.reason.len() > 500 {
        return Err(AppError::Validation(
            "reason must be 1-500 characters".into(),
        ));
    }
    let mut connection = db::open(db_path)?;
    let order_id = lab_repo::order_id_for_item(&connection, item_id)?
        .ok_or_else(|| AppError::NotFound(format!("lab order item {item_id}")))?;
    let visit_id = lab_repo::visit_id_for(&connection, order_id)?
        .ok_or_else(|| AppError::NotFound(format!("lab order {order_id}")))?;
    visit_service::assert_not_cancelled_on(&connection, visit_id)?;
    // A refusal is clinical and allowed like a result; only voiding an unpaid
    // charge is money, and that still needs an unfrozen visit and day.
    let mut frozen = visit_service::assert_day_mutable(&connection, visit_id).err();
    let item = lab_repo::find_item(&connection, item_id)?
        .ok_or_else(|| AppError::NotFound(format!("lab order item {item_id}")))?;
    if item.refused_at.is_some() {
        return Err(AppError::Domain {
            code: "LAB_ALREADY_REFUSED",
            message: format!("Test {} was already refused", item.test_name),
        });
    }
    if item.completed_at.is_some() {
        return Err(AppError::Domain {
            code: "LAB_RESULT_RECORDED",
            message: format!(
                "Test {} already has a recorded result and cannot be refused",
                item.test_name
            ),
        });
    }

    let transaction = connection.transaction()?;
    if !lab_repo::refuse_item(&transaction, item_id, &input)? {
        return Err(AppError::Domain {
            code: "LAB_ALREADY_REFUSED",
            message: format!("Test {} was already refused", item.test_name),
        });
    }
    let mut paid_charge_retained = false;
    if let Some(charge_id) = lab_repo::charge_id_for_item(&transaction, item_id)? {
        match visit_repo::find_charge(&transaction, charge_id)? {
            // Reception decides what happens to money, so it stays with the charge.
            Some(charge) if charge.paid_paise > 0 => {
                paid_charge_retained = true;
            }
            Some(charge) => {
                if let Some(error) = frozen.take() {
                    return Err(error);
                }
                if !visit_repo::void_charge(&transaction, charge_id, &input.reason)? {
                    return Err(AppError::Domain {
                        code: "CHARGE_ALREADY_CHANGED",
                        message: "The linked charge was changed by someone else".into(),
                    });
                }
                audit_service::record_in(
                    &transaction,
                    "visit_charge.void",
                    "visit_charge",
                    Some(&charge_id.to_string()),
                    &format!(
                        "Voided {} charge of {} paisa for refused {}: {}",
                        charge.category, charge.amount_paise, item.test_name, input.reason
                    ),
                    Some(actor),
                )?;
            }
            None => {}
        }
    }
    audit_service::record_in(
        &transaction,
        "LAB_RESULT_REFUSED",
        "lab_order_item",
        Some(&item_id.to_string()),
        &format!(
            "Refused {} for visit {}{}",
            item.test_name,
            visit_id,
            if paid_charge_retained {
                "; paid charge retained"
            } else {
                "; unpaid charge voided"
            }
        ),
        Some(actor),
    )?;
    transaction.commit()?;
    lab_repo::find_item(&connection, item_id)?
        .ok_or_else(|| AppError::NotFound(format!("lab order item {item_id}")))
}

fn definition_of<'a>(
    code: &'a Option<String>,
    formula: &'a Option<String>,
    result_type: &'a str,
    ranges: &'a [crate::models::lab::LabReferenceRange],
) -> TestDefinition<'a> {
    TestDefinition {
        code: code.as_deref(),
        formula: formula.as_deref(),
        result_type,
        ranges,
    }
}

fn validate_visibility(value: &str) -> Result<(), AppError> {
    if matches!(value, "all" | LAB_ONLY) {
        Ok(())
    } else {
        Err(AppError::Validation("visibility must be all or lab_only".into()))
    }
}

fn validate_test(name: &str, price_paise: i64, category: Option<&str>) -> Result<(), AppError> {
    let name = name.trim();
    if name.is_empty() || name.len() > 100 {
        return Err(AppError::Validation("name must be 1-100 characters".into()));
    }
    if !(0..=10_000_000).contains(&price_paise) {
        return Err(AppError::Validation("pricePaise must be 0-10000000".into()));
    }
    validate_optional(&category.map(str::to_owned), 100, "category")
}

fn validate_optional(value: &Option<String>, max: usize, label: &str) -> Result<(), AppError> {
    if value
        .as_deref()
        .is_some_and(|value| value.trim().len() > max)
    {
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
    use rusqlite::params;

    use crate::db::repositories::{daily_record_repo, dashboard_repo, patient_repo};
    use crate::models::patient::CreatePatient;
    use crate::models::shift::OpenShift;
    use crate::models::user::{Role, SessionUser};
    use crate::models::visit::CreateVisit;
    use crate::services::{shift_service, visit_service};

    fn test_db_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-lab-test-{nanos}.db"))
    }

    fn actor(role: Role) -> SessionUser {
        SessionUser::test(role, None)
    }

    /// Profiles need two tests; this is the filler member.
    fn second_test(path: &Path) -> i64 {
        let conn = db::open(path).expect("connection");
        let existing = lab_repo::list_tests(&conn, false)
            .expect("tests")
            .into_iter()
            .find(|t| t.name == "ESR");
        match existing {
            Some(test) => test.id,
            None => create_test(path, CreateLabTest { name: "ESR".into(), ..Default::default() })
                .expect("second test")
                .id,
        }
    }

    fn seed_visit(path: &Path) -> i64 {
        db::run_migrations(path).expect("migrations");
        let patient = patient_repo::create(
            &db::open(path).expect("connection"),
            &CreatePatient {
                name: "Patient".into(),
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
            },
        )
        .expect("patient");
        let shift = shift_service::open(
            path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: None,
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
        visit_service::create(
            path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: patient.id,
                doctor_id: None,
                notes: None,
            },
        )
        .expect("visit")
        .id
    }

    #[test]
    fn create_order_for_rejects_another_doctors_visit() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        let owner = doctor_scope::linked_doctor_for_visit(&path, visit_id);
        let other = SessionUser::test_as(
            2,
            "other",
            "Other",
            Role::Doctor,
            Some(owner.doctor_id.unwrap_or(1) + 1),
        );
        let cbc = create_test(
            &path,
            CreateLabTest {
                name: "CBC".into(),
                category: None,
                sample_type: None,
                price_paise: 25_000,
                reference_range: None,
                unit: None,
                ..Default::default()
            },
        )
        .expect("test");
        let input = || CreateLabOrder {
            visit_id,
            test_ids: vec![cbc.id],
            profile_ids: Vec::new(),
            notes: None,
        };

        assert_eq!(
            create_order_for(&path, &EventBus::new(), input(), &other)
                .err()
                .map(|error| error.code()),
            Some("FORBIDDEN")
        );
        assert_eq!(
            create_order_for(
                &path,
                &EventBus::new(),
                input(),
                &SessionUser::test(Role::Doctor, None)
            )
            .err()
            .map(|error| error.code()),
            Some("FORBIDDEN")
        );

        let connection = db::open(&path).expect("connection");
        assert!(lab_repo::list_visit_orders(&connection, visit_id)
            .expect("orders")
            .is_empty());
        let charges: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM visit_charges WHERE visit_id = ?1",
                params![visit_id],
                |row| row.get(0),
            )
            .expect("charge count");
        assert_eq!(charges, 0);
        drop(connection);

        let allowed =
            create_order_for(&path, &EventBus::new(), input(), &owner).expect("owner order");
        assert_eq!(allowed.items.len(), 1);
        assert!(allowed.items.iter().all(|item| item.price_paise.is_none()));
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn lab_order_creates_unpaid_charges_but_cancels_independently() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        let cbc = create_test(
            &path,
            CreateLabTest {
                name: "CBC".into(),
                category: Some("hematology".into()),
                sample_type: Some("blood".into()),
                price_paise: 25_000,
                reference_range: None,
                unit: None,
                ..Default::default()
            },
        )
        .expect("test");
        let order = create_order(
            &path,
            CreateLabOrder {
                visit_id,
                test_ids: vec![cbc.id],
                profile_ids: Vec::new(),
                notes: None,
            },
        )
        .expect("order");
        assert_eq!(order.status, "ordered");
        assert_eq!(order.items.len(), 1);

        let connection = db::open(&path).expect("connection");
        let charges: Vec<(String, i64, i64)> = {
            let mut statement = connection
                .prepare(
                    "SELECT category, amount_paise, (SELECT COUNT(*) FROM payments p \n                     WHERE p.charge_id = c.id) FROM visit_charges c WHERE visit_id = ?1",
                )
                .expect("prepare");
            statement
                .query_map(params![visit_id], |row| {
                    Ok((row.get(0)?, row.get(1)?, row.get(2)?))
                })
                .expect("query")
                .collect::<Result<Vec<_>, _>>()
                .expect("charges")
        };
        assert_eq!(charges.len(), 1);
        assert_eq!(charges[0].0, "lab");
        assert_eq!(charges[0].1, 25_000);
        assert_eq!(charges[0].2, 0);
        drop(connection);

        let cancelled = set_order_status(
            &path,
            order.id,
            SetLabOrderStatus {
                status: "cancelled".into(),
            },
        )
        .expect("cancel order");
        assert_eq!(cancelled.status, "cancelled");
        let detail = visit_service::get(&path, visit_id).expect("visit detail");
        assert_eq!(detail.charges.len(), 1);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn records_results_and_completes_order() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        let test = create_test(
            &path,
            CreateLabTest {
                name: "Hb".into(),
                category: None,
                sample_type: None,
                price_paise: 5_000,
                reference_range: Some("12-16".into()),
                unit: Some("g/dL".into()),
                ..Default::default()
            },
        )
        .expect("test");
        let order = create_order(
            &path,
            CreateLabOrder {
                visit_id,
                test_ids: vec![test.id],
                profile_ids: Vec::new(),
                notes: None,
            },
        )
        .expect("order");
        let item = record_result(
            &path,
            order.items[0].id,
            RecordLabResult {
                result_value: Some("13.2".into()),
                result_notes: None,
                manual_override: false,
                manual_reason: None,
            },
            &actor(Role::Lab),
        )
        .expect("result");
        assert_eq!(item.result_value.as_deref(), Some("13.2"));
        let completed = set_order_status(
            &path,
            order.id,
            SetLabOrderStatus {
                status: "completed".into(),
            },
        )
        .expect("complete");
        assert_eq!(completed.status, "completed");
        assert!(completed.completed_at.is_some());
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn refusal_voids_only_unpaid_linked_charge_and_audits_the_change() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        let glucose = create_test(
            &path,
            CreateLabTest {
                name: "Glucose".into(),
                category: None,
                sample_type: None,
                price_paise: 15_000,
                reference_range: None,
                unit: None,
                ..Default::default()
            },
        )
        .expect("glucose test");
        let lipid = create_test(
            &path,
            CreateLabTest {
                name: "Lipid profile".into(),
                category: None,
                sample_type: None,
                price_paise: 40_000,
                reference_range: None,
                unit: None,
                ..Default::default()
            },
        )
        .expect("lipid test");
        let order = create_order(
            &path,
            CreateLabOrder {
                visit_id,
                test_ids: vec![glucose.id, lipid.id],
                profile_ids: Vec::new(),
                notes: None,
            },
        )
        .expect("order");

        let connection = db::open(&path).expect("connection");
        let glucose_charge = lab_repo::charge_id_for_item(&connection, order.items[0].id)
            .expect("charge id")
            .expect("linked charge");
        let lipid_charge = lab_repo::charge_id_for_item(&connection, order.items[1].id)
            .expect("charge id")
            .expect("linked charge");
        // A settled charge must never be voided by a later refusal.
        drop(connection);
        crate::services::payment_service::record_payment(
            &path,
            crate::models::payment::RecordPayment {
                charge_id: glucose_charge,
                amount_paise: 15_000,
                method: "cash".into(),
                reference: None,
                notes: None,
            },
            "reception",
        )
        .expect("mark paid");

        let refused = refuse_item(
            &path,
            order.items[0].id,
            RefuseLabItem {
                reason: "Patient declined the test".into(),
            },
            "lab-tech",
        )
        .expect("refuse paid item");
        assert!(refused.refused_at.is_some());
        assert_eq!(
            refused.refused_reason.as_deref(),
            Some("Patient declined the test")
        );

        let connection = db::open(&path).expect("connection");
        let paid = visit_repo::find_charge(&connection, glucose_charge)
            .expect("paid charge")
            .expect("charge");
        assert_eq!((paid.paid_paise, paid.status), (15_000, "paid"));
        assert_eq!(paid.voided_at, None);
        drop(connection);

        let refused_unpaid = refuse_item(
            &path,
            order.items[1].id,
            RefuseLabItem {
                reason: "Sample not collected".into(),
            },
            "lab-tech",
        )
        .expect("refuse unpaid item");
        assert!(refused_unpaid.refused_at.is_some());
        let connection = db::open(&path).expect("connection");
        let voided: Option<String> = connection
            .query_row(
                "SELECT voided_at FROM visit_charges WHERE id = ?1",
                params![lipid_charge],
                |row| row.get(0),
            )
            .expect("unpaid charge");
        assert!(voided.is_some());
        let charge_count: i64 = connection
            .query_row("SELECT COUNT(*) FROM visit_charges", [], |row| row.get(0))
            .expect("count");
        assert_eq!(charge_count, 2);
        let audit_count: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM audit_log WHERE event_type = 'LAB_RESULT_REFUSED'",
                [],
                |row| row.get(0),
            )
            .expect("audit count");
        assert_eq!(audit_count, 2);

        // The voided unpaid charge disappears from every financial total.
        let (_, _, visit_total, cash_total) =
            dashboard_repo::visit_totals(&connection, "2026-11-26").expect("dashboard totals");
        assert_eq!(visit_total, 15_000);
        assert_eq!(cash_total, 15_000);
        assert_eq!(
            daily_record_repo::charge_income_total(&connection, "2026-11-26").expect("day income"),
            15_000
        );
        let patients = patient_repo::list(&connection).expect("patients");
        assert_eq!(patients[0].total_billed_paise, 15_000);
        drop(connection);

        let detail = visit_service::get(&path, visit_id).expect("detail");
        assert_eq!(detail.charges.len(), 1);
        assert_eq!(detail.charges[0].id, glucose_charge);
        assert_eq!(detail.visit.total_paise, 15_000);
        assert_eq!(
            record_result(
                &path,
                order.items[0].id,
                RecordLabResult {
                    result_value: Some("99".into()),
                    result_notes: None,
                    manual_override: false,
                    manual_reason: None,
                },
                &actor(Role::Lab),
            )
            .err()
            .map(|error| error.code()),
            Some("LAB_ITEM_REFUSED")
        );
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn refusing_a_test_on_an_invoiced_visit_is_rejected() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        let test = create_test(
            &path,
            CreateLabTest {
                name: "Glucose".into(),
                category: None,
                sample_type: None,
                price_paise: 15_000,
                reference_range: None,
                unit: None,
                ..Default::default()
            },
        )
        .expect("test");
        let order = create_order(
            &path,
            CreateLabOrder {
                visit_id,
                test_ids: vec![test.id],
                profile_ids: Vec::new(),
                notes: None,
            },
        )
        .expect("order");
        visit_service::set_status(
            &path,
            visit_id,
            crate::models::visit::SetVisitStatus {
                status: "completed".into(),
            },
            Some("cashier"),
        )
        .expect("invoice");

        let error = refuse_item(
            &path,
            order.items[0].id,
            RefuseLabItem {
                reason: "Patient declined the test".into(),
            },
            "lab-tech",
        )
        .expect_err("invoiced visit is frozen");
        assert_eq!(error.code(), "INVOICE_ALREADY_ISSUED");
        let connection = db::open(&path).expect("connection");
        let item: Option<String> = connection
            .query_row(
                "SELECT refused_at FROM lab_order_items WHERE id = ?1",
                params![order.items[0].id],
                |row| row.get(0),
            )
            .expect("item");
        assert_eq!(item, None);
        let voided: i64 = connection
            .query_row(
                "SELECT COUNT(*) FROM visit_charges WHERE voided_at IS NOT NULL",
                [],
                |row| row.get(0),
            )
            .expect("void count");
        assert_eq!(voided, 0);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn a_profile_test_on_an_invoiced_visit_can_still_be_refused() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        let test = |name: &str| {
            create_test(
                &path,
                CreateLabTest { name: name.into(), price_paise: 10_000, ..Default::default() },
            )
            .expect("test")
            .id
        };
        let test_ids = vec![test("Hb"), test("Platelets")];
        let profile = create_profile_for(
            &path,
            CreateLabProfile {
                name: "Blood panel".into(),
                description: None,
                category: None,
                sample_type: None,
                test_ids,
                code: None,
                price_paise: 40_000,
            },
            &actor(Role::Admin),
        )
        .expect("profile");
        let order = create_order(
            &path,
            CreateLabOrder { visit_id, test_ids: Vec::new(), profile_ids: vec![profile.id], notes: None },
        )
        .expect("order");
        visit_service::set_status(
            &path,
            visit_id,
            crate::models::visit::SetVisitStatus { status: "completed".into() },
            Some("cashier"),
        )
        .expect("invoice");

        let item = refuse_item(
            &path,
            order.items[1].id,
            RefuseLabItem { reason: "Sample clotted".into() },
            "lab-tech",
        )
        .expect("a refusal that moves no money is allowed");
        assert_eq!(item.refused_reason.as_deref(), Some("Sample clotted"));
        let voided: i64 = db::open(&path)
            .expect("connection")
            .query_row("SELECT COUNT(*) FROM visit_charges WHERE voided_at IS NOT NULL", [], |row| {
                row.get(0)
            })
            .expect("void count");
        assert_eq!(voided, 0);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn refusing_a_test_on_a_finalized_day_is_rejected() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        let test = create_test(
            &path,
            CreateLabTest {
                name: "Glucose".into(),
                category: None,
                sample_type: None,
                price_paise: 15_000,
                reference_range: None,
                unit: None,
                ..Default::default()
            },
        )
        .expect("test");
        let order = create_order(
            &path,
            CreateLabOrder {
                visit_id,
                test_ids: vec![test.id],
                profile_ids: Vec::new(),
                notes: None,
            },
        )
        .expect("order");

        let connection = db::open(&path).expect("connection");
        let shift_id: i64 = connection
            .query_row(
                "SELECT id FROM shifts WHERE business_date = '2026-11-26'",
                [],
                |row| row.get(0),
            )
            .expect("shift id");
        drop(connection);
        // Close at the repository level so the visit/order stay open for the guard.
        let connection = db::open(&path).expect("connection for close");
        connection
            .execute(
                "UPDATE shifts SET closed_at = datetime('now') WHERE id = ?1",
                [shift_id],
            )
            .expect("close shift");
        drop(connection);
        crate::services::daily_record_service::finalize(
            &path,
            "2026-11-26",
            crate::models::daily_record::FinalizeDailyRecord {
                finalized_by: "manager".into(),
                notes: None,
            },
            "admin",
        )
        .expect("finalize day");

        let error = refuse_item(
            &path,
            order.items[0].id,
            RefuseLabItem {
                reason: "Patient declined the test".into(),
            },
            "lab-tech",
        )
        .expect_err("finalized day is frozen");
        assert_eq!(error.code(), "DAY_FINALIZED");
        let connection = db::open(&path).expect("connection again");
        let item: Option<String> = connection
            .query_row(
                "SELECT refused_at FROM lab_order_items WHERE id = ?1",
                params![order.items[0].id],
                |row| row.get(0),
            )
            .expect("item");
        assert_eq!(item, None);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn refusing_a_recorded_result_is_rejected_without_erasing_it() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        let test = create_test(
            &path,
            CreateLabTest {
                name: "Hb".into(),
                category: None,
                sample_type: None,
                price_paise: 5_000,
                reference_range: None,
                unit: None,
                ..Default::default()
            },
        )
        .expect("test");
        let order = create_order(
            &path,
            CreateLabOrder {
                visit_id,
                test_ids: vec![test.id],
                profile_ids: Vec::new(),
                notes: None,
            },
        )
        .expect("order");
        let item_id = order.items[0].id;
        record_result(
            &path,
            item_id,
            RecordLabResult {
                result_value: Some("13.2".into()),
                result_notes: None,
                manual_override: false,
                manual_reason: None,
            },
            &actor(Role::Lab),
        )
        .expect("result");

        assert_eq!(
            refuse_item(
                &path,
                item_id,
                RefuseLabItem {
                    reason: "Changed my mind".into(),
                },
                "lab-tech",
            )
            .err()
            .map(|error| error.code()),
            Some("LAB_RESULT_RECORDED")
        );
        let item = lab_repo::find_item(&db::open(&path).expect("connection"), item_id)
            .expect("item")
            .expect("item exists");
        assert_eq!(item.result_value.as_deref(), Some("13.2"));
        assert!(item.refused_at.is_none());
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn profile_expands_into_individual_tests_and_charges() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        let admin = actor(Role::Admin);
        let cbc = create_test(
            &path,
            CreateLabTest {
                name: "CBC".into(),
                category: None,
                sample_type: None,
                price_paise: 25_000,
                reference_range: None,
                unit: None,
                ..Default::default()
            },
        )
        .expect("CBC test");
        let hb = create_test(
            &path,
            CreateLabTest {
                name: "Hb".into(),
                category: None,
                sample_type: None,
                price_paise: 15_000,
                reference_range: None,
                unit: None,
                ..Default::default()
            },
        )
        .expect("Hb test");
        let profile = create_profile_for(
            &path,
            CreateLabProfile {
                name: "Blood panel".into(),
                description: Some("Routine blood work".into()),
                category: None,
                sample_type: Some("Blood".into()),
                test_ids: vec![cbc.id, hb.id],
                code: None,
                price_paise: 40_000,
            },
            &admin,
        )
        .expect("profile");
        assert_eq!(profile.test_count, 2);
        assert_eq!(profile.price_paise, Some(40_000));

        let order = create_order(
            &path,
            CreateLabOrder {
                visit_id,
                test_ids: Vec::new(),
                profile_ids: vec![profile.id],
                notes: None,
            },
        )
        .expect("order");
        assert_eq!(
            order
                .items
                .iter()
                .map(|item| item.lab_test_id)
                .collect::<Vec<_>>(),
            vec![cbc.id, hb.id]
        );

        let connection = db::open(&path).expect("connection");
        let amounts: Vec<i64> = {
            let mut statement = connection
                .prepare("SELECT amount_paise FROM visit_charges WHERE visit_id = ?1 ORDER BY id")
                .expect("prepare charges");
            statement
                .query_map(params![visit_id], |row| row.get(0))
                .expect("query charges")
                .collect::<Result<Vec<_>, _>>()
                .expect("charge amounts")
        };
        assert_eq!(amounts, vec![40_000]);
        assert!(order
            .items
            .iter()
            .all(|item| item.ordered_via_profile_id == Some(profile.id)));
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn the_seeded_urine_ce_profile_bills_once_not_per_component() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        let connection = db::open(&path).expect("connection");
        let profile = lab_repo::list_profiles(&connection, false)
            .expect("list profiles")
            .into_iter()
            .find(|p| p.code.as_deref() == Some("URINE-CE"))
            .expect("URINE-CE seeded by migrations 072/073");
        let member_count = lab_repo::expand_profiles(&connection, &[profile.id]).expect("members").len();
        assert!(member_count >= 20, "expected ~20 Urine C/E components, got {member_count}");
        drop(connection);

        let order = create_order(
            &path,
            CreateLabOrder { visit_id, test_ids: Vec::new(), profile_ids: vec![profile.id], notes: None },
        )
        .expect("order");
        assert_eq!(order.items.len(), member_count, "every component is recorded for result entry");

        let connection = db::open(&path).expect("connection");
        let charge_count: i64 = connection
            .query_row("SELECT COUNT(*) FROM visit_charges WHERE visit_id = ?1", params![visit_id], |row| row.get(0))
            .expect("charge count");
        assert_eq!(charge_count, 1, "the bundle must be ONE invoice line, not {member_count}");
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn clinical_roles_never_receive_prices_in_lab_payloads() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        let admin = actor(Role::Admin);
        let test = create_test(
            &path,
            CreateLabTest {
                name: "CBC".into(),
                category: None,
                sample_type: None,
                price_paise: 25_000,
                reference_range: None,
                unit: None,
                ..Default::default()
            },
        )
        .expect("test");
        let profile = create_profile_for(
            &path,
            CreateLabProfile {
                name: "Blood panel".into(),
                description: None,
                category: None,
                sample_type: None,
                test_ids: vec![test.id, second_test(&path)],
                code: None,
                price_paise: 0,
            },
            &admin,
        )
        .expect("profile");
        let order = create_order(
            &path,
            CreateLabOrder {
                visit_id,
                test_ids: Vec::new(),
                profile_ids: vec![profile.id],
                notes: None,
            },
        )
        .expect("order");

        assert_eq!(
            list_tests_for(&path, false, &admin)
                .expect("admin tests")
                .into_iter()
                .find(|row| row.id == test.id)
                .expect("created test")
                .price_paise,
            Some(25_000)
        );

        let doctor = doctor_scope::linked_doctor_for_visit(&path, visit_id);
        for actor in [doctor, actor(Role::Lab)] {
            let tests = list_tests_for(&path, false, &actor).expect("tests");
            assert!(tests.iter().all(|test| test.price_paise.is_none()));
            assert!(serde_json::to_value(&tests[0])
                .expect("serialized test")
                .get("pricePaise")
                .is_none());

            let profile = get_profile_for(&path, profile.id, &actor).expect("profile");
            assert!(profile.price_paise.is_none());
            assert!(serde_json::to_value(&profile)
                .expect("serialized profile")
                .get("pricePaise")
                .is_none());

            let detail = get_order_for(&path, order.id, &actor).expect("order detail");
            assert!(detail.items.iter().all(|item| item.price_paise.is_none()));
            let payload = serde_json::to_value(&detail).expect("serialized order");
            assert!(payload["items"][0].get("pricePaise").is_none());
        }
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn lab_staff_can_edit_metadata_without_prices() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let lab = actor(Role::Lab);
        let test = create_test(
            &path,
            CreateLabTest {
                name: "CBC".into(),
                category: None,
                sample_type: None,
                price_paise: 25_000,
                reference_range: None,
                unit: None,
                ..Default::default()
            },
        )
        .expect("test");

        let created = create_test_for(
            &path,
            CreateLabTest {
                name: "New test".into(),
                category: None,
                sample_type: None,
                price_paise: 99_000,
                reference_range: None,
                unit: None,
                ..Default::default()
            },
            &lab,
        )
        .expect("created by lab");
        assert!(created.price_paise.is_none());
        let connection = db::open(&path).expect("connection");
        let created_price: i64 = connection
            .query_row(
                "SELECT price_paise FROM lab_tests WHERE id = ?1",
                params![created.id],
                |row| row.get(0),
            )
            .expect("created price");
        assert_eq!(created_price, 0);
        drop(connection);

        let updated = update_test_for(
            &path,
            test.id,
            UpdateLabTest {
                name: "CBC revised".into(),
                category: None,
                sample_type: None,
                price_paise: 0,
                reference_range: None,
                unit: None,
                active: true,
                ..Default::default()
            },
            &lab,
        )
        .expect("updated by lab");
        assert!(updated.price_paise.is_none());
        let connection = db::open(&path).expect("connection");
        let preserved: (String, i64) = connection
            .query_row(
                "SELECT name, price_paise FROM lab_tests WHERE id = ?1",
                params![test.id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("preserved test");
        assert_eq!(preserved.0, "CBC revised");
        assert_eq!(preserved.1, 25_000);
        drop(connection);

        let priced = set_price(
            &path,
            test.id,
            SetLabTestPrice {
                price_paise: 30_000,
            },
        )
        .expect("admin price");
        assert_eq!(priced.price_paise, Some(30_000));

        let profile = create_profile_for(
            &path,
            CreateLabProfile {
                name: "Lab-made panel".into(),
                description: None,
                category: None,
                sample_type: None,
                test_ids: vec![test.id, second_test(&path)],
                code: None,
                price_paise: 0,
            },
            &lab,
        )
        .expect("profile by lab");
        assert!(profile.price_paise.is_none());
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn profiles_reject_unknown_and_inactive_tests() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let admin = actor(Role::Admin);
        let test = create_test(
            &path,
            CreateLabTest {
                name: "CBC".into(),
                category: None,
                sample_type: None,
                price_paise: 25_000,
                reference_range: None,
                unit: None,
                ..Default::default()
            },
        )
        .expect("test");
        let profile = create_profile_for(
            &path,
            CreateLabProfile {
                name: "Blood panel".into(),
                description: None,
                category: None,
                sample_type: None,
                test_ids: vec![test.id, second_test(&path)],
                code: None,
                price_paise: 0,
            },
            &admin,
        )
        .expect("profile");
        update_test(
            &path,
            test.id,
            UpdateLabTest {
                name: test.name.clone(),
                category: test.category.clone(),
                sample_type: test.sample_type.clone(),
                price_paise: 25_000,
                reference_range: test.reference_range.clone(),
                unit: test.unit.clone(),
                active: false,
                ..Default::default()
            },
        )
        .expect("deactivate test");

        let error = create_profile_for(
            &path,
            CreateLabProfile {
                name: "Inactive panel".into(),
                description: None,
                category: None,
                sample_type: None,
                test_ids: vec![test.id, second_test(&path)],
                code: None,
                price_paise: 0,
            },
            &admin,
        )
        .expect_err("inactive tests must be rejected");
        assert_eq!(error.code(), "VALIDATION_ERROR");

        let error = create_profile_for(
            &path,
            CreateLabProfile {
                name: "Missing panel".into(),
                description: None,
                category: None,
                sample_type: None,
                test_ids: vec![9_999, second_test(&path)],
                code: None,
                price_paise: 0,
            },
            &admin,
        )
        .expect_err("unknown tests must be rejected");
        assert_eq!(error.code(), "NOT_FOUND");
        let esr = second_test(&path);
        crate::db::repositories::lab_catalog_repo::set_active(&db::open(&path).expect("conn"), esr, false)
            .expect("deactivate filler");

        let visit_id = seed_visit(&path);
        let error = create_order(
            &path,
            CreateLabOrder {
                visit_id,
                test_ids: Vec::new(),
                profile_ids: vec![profile.id],
                notes: None,
            },
        )
        .expect_err("a profile with no active tests must not be orderable");
        assert_eq!(error.code(), "VALIDATION_ERROR");
        std::fs::remove_file(path).ok();
    }

    fn range(gender: &str, min: f64, max: f64) -> crate::models::lab::LabReferenceRange {
        crate::models::lab::LabReferenceRange {
            id: 0,
            lab_test_id: 0,
            gender: Some(gender.into()),
            age_min_months: Some(216),
            age_max_months: None,
            min_value: Some(min),
            max_value: Some(max),
            critical_low: None,
            critical_high: None,
            text_range: None,
            unit: Some("ng/mL".into()),
            notes: None,
            sort_order: 0,
        }
    }

    /// Acceptance walk-through: FERR + TIBC + calculated TSAT, ordered as the
    /// "Iron Studies" profile for one bundle charge.
    #[test]
    fn iron_studies_profile_bills_once_and_computes_saturation() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        db::open(&path)
            .expect("connection")
            .execute("UPDATE patients SET gender = 'male', age_years = 40", [])
            .expect("male adult");
        let admin = actor(Role::Admin);
        let numeric = |name: &str, code: &str, price: i64, formula: Option<&str>, ranges| {
            create_test(
                &path,
                CreateLabTest {
                    name: name.into(),
                    category: Some("Biochemistry".into()),
                    sample_type: Some("Blood".into()),
                    price_paise: price,
                    code: Some(code.into()),
                    formula: formula.map(Into::into),
                    result_type: "numeric".into(),
                    ranges,
                    ..Default::default()
                },
            )
            .expect("test")
        };
        let ferr = numeric(
            "Serum Ferritin",
            "FERR",
            150_000,
            None,
            vec![range("male", 20.0, 250.0), range("female", 15.0, 150.0)],
        );
        let tibc = numeric("TIBC", "TIBC", 80_000, None, Vec::new());
        let tsat = numeric("Transferrin Saturation", "TSAT", 0, Some("({{FERR}} / {{TIBC}}) * 100"), Vec::new());
        let profile = create_profile_for(
            &path,
            CreateLabProfile {
                name: "Iron Studies".into(),
                code: Some("IRON".into()),
                description: None,
                category: None,
                sample_type: None,
                test_ids: vec![ferr.id, tibc.id, tsat.id],
                price_paise: 180_000,
            },
            &admin,
        )
        .expect("profile");
        let order = create_order(
            &path,
            CreateLabOrder {
                visit_id,
                test_ids: Vec::new(),
                profile_ids: vec![profile.id],
                notes: None,
            },
        )
        .expect("order");
        assert_eq!(order.items.len(), 3);
        let conn = db::open(&path).expect("connection");
        let charges: Vec<(String, i64)> = conn
            .prepare("SELECT description, amount_paise FROM visit_charges WHERE visit_id = ?1")
            .expect("prepare")
            .query_map([visit_id], |row| Ok((row.get(0)?, row.get(1)?)))
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("rows");
        assert_eq!(
            charges,
            vec![("Iron Studies (Profile) · individual total Rs 2,300.00".to_string(), 180_000)]
        );

        let item = |test_id: i64| order.items.iter().find(|i| i.lab_test_id == test_id).expect("item").id;
        let value = |v: &str| RecordLabResult {
            result_value: Some(v.into()),
            result_notes: None,
            manual_override: false,
            manual_reason: None,
        };
        let ferr_item =
            record_result(&path, item(ferr.id), value("180"), &actor(Role::Lab)).expect("ferritin");
        let male = ferr_item.reference_range.expect("resolved range");
        assert_eq!((male.min_value, male.max_value), (Some(20.0), Some(250.0)));
        record_result(&path, item(tibc.id), value("300"), &actor(Role::Lab)).expect("tibc");
        let refused =
            record_result(&path, item(tsat.id), value("99"), &actor(Role::Lab)).expect_err("calculated");
        assert_eq!(refused.code(), "LAB_AUTO_COMPUTED");
        let tsat_value: String = conn
            .query_row(
                "SELECT result_value FROM lab_order_items WHERE id = ?1",
                [item(tsat.id)],
                |row| row.get(0),
            )
            .expect("tsat");
        assert_eq!(tsat_value.parse::<f64>().expect("number"), 60.0);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn manual_override_bypasses_and_survives_recompute_while_a_short_reason_is_rejected() {
        let path = test_db_path();
        let visit_id = seed_visit(&path);
        let conn = db::open(&path).expect("connection");
        let (cbc_wbc, cbc_neut, cbc_anc): (i64, i64, i64) = conn
            .query_row(
                "SELECT (SELECT id FROM lab_tests WHERE code = 'WBC'), \
                 (SELECT id FROM lab_tests WHERE code = 'NEUT_PCT'), \
                 (SELECT id FROM lab_tests WHERE code = 'ANC_CBC')",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .expect("cbc test ids");
        drop(conn);
        let order = create_order(
            &path,
            CreateLabOrder {
                visit_id,
                test_ids: vec![cbc_wbc, cbc_neut, cbc_anc],
                profile_ids: Vec::new(),
                notes: None,
            },
        )
        .expect("order");
        let item = |test_id: i64| order.items.iter().find(|i| i.lab_test_id == test_id).expect("item").id;

        // A plain edit on a calculated test, with no override flag, is still rejected.
        let plain = record_result(
            &path,
            item(cbc_anc),
            RecordLabResult {
                result_value: Some("5000".into()),
                result_notes: None,
                manual_override: false,
                manual_reason: None,
            },
            &actor(Role::Lab),
        )
        .expect_err("calculated");
        assert_eq!(plain.code(), "LAB_AUTO_COMPUTED");

        // An override with too short a reason is rejected (paper-trail requirement).
        let short_reason = record_result(
            &path,
            item(cbc_anc),
            RecordLabResult {
                result_value: Some("5000".into()),
                result_notes: None,
                manual_override: true,
                manual_reason: Some("too short".into()),
            },
            &actor(Role::Lab),
        )
        .expect_err("short reason");
        assert_eq!(short_reason.code(), "VALIDATION_ERROR");

        // Auto-compute ANC from WBC/NEUT_PCT first, to confirm it is live before overriding it.
        record_result(
            &path,
            item(cbc_wbc),
            RecordLabResult {
                result_value: Some("8000".into()),
                result_notes: None,
                manual_override: false,
                manual_reason: None,
            },
            &actor(Role::Lab),
        )
        .expect("wbc");
        record_result(
            &path,
            item(cbc_neut),
            RecordLabResult {
                result_value: Some("65".into()),
                result_notes: None,
                manual_override: false,
                manual_reason: None,
            },
            &actor(Role::Lab),
        )
        .expect("neut pct");
        let conn = db::open(&path).expect("connection");
        let auto_value: String = conn
            .query_row(
                "SELECT result_value FROM lab_order_items WHERE id = ?1",
                [item(cbc_anc)],
                |row| row.get(0),
            )
            .expect("anc auto value");
        assert_eq!(auto_value, "5200.0");
        drop(conn);

        // A valid override is accepted, logged, and takes over the stored value.
        let overridden = record_result(
            &path,
            item(cbc_anc),
            RecordLabResult {
                result_value: Some("5000".into()),
                result_notes: None,
                manual_override: true,
                manual_reason: Some("Manual recount by senior tech".into()),
            },
            &actor(Role::Lab),
        )
        .expect("override accepted");
        assert_eq!(overridden.result_value.as_deref(), Some("5000"));
        assert_eq!(
            overridden.manual_override_reason.as_deref(),
            Some("Manual recount by senior tech")
        );
        assert!(overridden.manual_override_by.is_some());

        let conn = db::open(&path).expect("connection");
        let audit_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM audit_log WHERE event_type = 'lab_result.manual_override'",
                [],
                |row| row.get(0),
            )
            .expect("audit count");
        assert_eq!(audit_count, 1);
        drop(conn);

        // Recomputing the order (another WBC save) must not wipe the override.
        record_result(
            &path,
            item(cbc_wbc),
            RecordLabResult {
                result_value: Some("8100".into()),
                result_notes: None,
                manual_override: false,
                manual_reason: None,
            },
            &actor(Role::Lab),
        )
        .expect("wbc re-save");
        let conn = db::open(&path).expect("connection");
        let still_overridden: String = conn
            .query_row(
                "SELECT result_value FROM lab_order_items WHERE id = ?1",
                [item(cbc_anc)],
                |row| row.get(0),
            )
            .expect("anc still overridden");
        assert_eq!(still_overridden, "5000");
        drop(conn);

        // Reverting restores formula-engine control; the next input save recomputes it.
        let reverted = clear_result_override(&path, item(cbc_anc), &actor(Role::Lab)).expect("revert");
        assert!(reverted.manual_override_reason.is_none());
        record_result(
            &path,
            item(cbc_neut),
            RecordLabResult {
                result_value: Some("65".into()),
                result_notes: None,
                manual_override: false,
                manual_reason: None,
            },
            &actor(Role::Lab),
        )
        .expect("neut pct re-save");
        let conn = db::open(&path).expect("connection");
        let recomputed: String = conn
            .query_row(
                "SELECT result_value FROM lab_order_items WHERE id = ?1",
                [item(cbc_anc)],
                |row| row.get(0),
            )
            .expect("anc recomputed");
        assert_eq!(recomputed, "5265.0");
        drop(conn);
        std::fs::remove_file(path).ok();
    }
}
