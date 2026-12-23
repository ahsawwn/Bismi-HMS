use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::models::lab::{CreateLabTest, LabReferenceRange};
use crate::services::lab_service;

fn path() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-lab-catalog-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    path
}

fn admin() -> SessionUser {
    SessionUser::test(Role::Admin, None)
}

fn code_of(error: AppError) -> String {
    match error {
        AppError::Domain { code, .. } => code.to_string(),
        AppError::Validation(message) => format!("VALIDATION: {message}"),
        other => format!("{other:?}"),
    }
}

fn numeric(path: &Path, name: &str, code: &str, price: i64, formula: Option<&str>) -> i64 {
    lab_service::create_test(
        path,
        CreateLabTest {
            name: name.into(),
            price_paise: price,
            code: Some(code.into()),
            formula: formula.map(Into::into),
            result_type: "numeric".into(),
            ..Default::default()
        },
    )
    .expect("test")
    .id
}

fn update_of(path: &Path, id: i64) -> UpdateLabTest {
    let t = lab_repo::find_test(&db::open(path).expect("conn"), id).expect("q").expect("t");
    UpdateLabTest {
        name: t.name,
        category: t.category,
        sample_type: t.sample_type,
        price_paise: t.price_paise.unwrap_or(0),
        reference_range: t.reference_range,
        unit: t.unit,
        code: t.code,
        formula: t.formula,
        result_type: t.result_type,
        visibility: Some(t.visibility),
        is_external: t.is_external,
        ranges: Vec::<LabReferenceRange>::new(),
        active: t.active,
    }
}

fn fake_result(path: &Path, test_id: i64) {
    // A result row without the visit machinery: enough for the usage counts.
    let conn = db::open(path).expect("conn");
    conn.execute_batch("PRAGMA foreign_keys = OFF;").expect("fk off");
    conn.execute(
        "INSERT INTO lab_order_items (lab_order_id, lab_test_id, result_value) \
         VALUES (9999, ?1, '12')",
        [test_id],
    )
    .expect("item");
}

#[test]
fn code_and_result_type_lock_once_results_exist() {
    let path = path();
    let id = numeric(&path, "Serum Ferritin", "FERR", 150_000, None);
    let mut input = update_of(&path, id);
    input.code = Some("FER2".into());
    lab_service::update_test(&path, id, input).expect("no results yet: code may change");
    fake_result(&path, id);

    let mut input = update_of(&path, id);
    input.code = Some("FERR".into());
    assert_eq!(code_of(lab_service::update_test(&path, id, input).unwrap_err()), "LAB_CODE_LOCKED");
    let mut input = update_of(&path, id);
    input.result_type = "text".into();
    assert_eq!(
        code_of(lab_service::update_test(&path, id, input).unwrap_err()),
        "LAB_RESULT_TYPE_LOCKED"
    );
    let mut input = update_of(&path, id);
    input.name = "Ferritin".into();
    lab_service::update_test(&path, id, input).expect("other edits still allowed");
}

#[test]
fn formula_rejects_unknown_dependency_and_locks_referenced_code() {
    let path = path();
    numeric(&path, "Serum Ferritin", "FERR", 150_000, None);
    let tibc = numeric(&path, "TIBC", "TIBC", 80_000, None);
    let error = lab_service::create_test(
        &path,
        CreateLabTest {
            name: "Bad".into(),
            code: Some("BAD".into()),
            formula: Some("{{MISSING_TEST}} * 2".into()),
            result_type: "numeric".into(),
            ..Default::default()
        },
    )
    .unwrap_err();
    assert!(code_of(error).contains("Unknown dependency: MISSING_TEST"));
    numeric(&path, "Transferrin Saturation", "TSAT", 0, Some("({{FERR}} / {{TIBC}}) * 100"));

    let mut input = update_of(&path, tibc);
    input.code = Some("TIBC2".into());
    assert_eq!(code_of(lab_service::update_test(&path, tibc, input).unwrap_err()), "LAB_CODE_REFERENCED");
    assert_eq!(code_of(delete_test(&path, tibc, &admin()).unwrap_err()), "LAB_CODE_REFERENCED");
}

#[test]
fn delete_only_unused_tests() {
    let path = path();
    let unused = numeric(&path, "Unused", "UNUSED", 100, None);
    delete_test(&path, unused, &admin()).expect("delete");
    let used = numeric(&path, "Used", "USED", 100, None);
    fake_result(&path, used);
    assert_eq!(code_of(delete_test(&path, used, &admin()).unwrap_err()), "LAB_TEST_IN_USE");
}

#[test]
fn bulk_updates_prices_categories_and_active() {
    let path = path();
    let a = numeric(&path, "A", "A1", 100_000, None);
    let b = numeric(&path, "B", "B1", 33_300, None);
    let bulk = |action: &str, percent: Option<i64>, category: Option<&str>, who: &SessionUser| {
        bulk_update(
            &path,
            BulkLabTestUpdate {
                test_ids: vec![a, b, a],
                action: action.into(),
                price_paise: Some(50_000),
                percent,
                category: category.map(Into::into),
            },
            who,
        )
    };
    assert_eq!(bulk("adjust_price", Some(10), None, &admin()).expect("adjust").updated, 2);
    let conn = db::open(&path).expect("conn");
    let price = |id| lab_repo::find_test(&conn, id).unwrap().unwrap().price_paise.unwrap();
    assert_eq!((price(a), price(b)), (110_000, 36_600));
    let lab = SessionUser::test(Role::Lab, None);
    assert_eq!(code_of(bulk("set_price", None, None, &lab).unwrap_err()), "FORBIDDEN");
    bulk("set_category", None, Some("Hematology"), &lab).expect("category");
    bulk("deactivate", None, None, &lab).expect("deactivate");
    let test = lab_repo::find_test(&conn, a).unwrap().unwrap();
    assert_eq!(test.category.as_deref(), Some("Hematology"));
    assert!(!test.active);
}

#[test]
fn seed_skips_existing_codes_and_names() {
    let path = path();
    // Migrations already seed the panel, so a second seed adds nothing.
    let first = seed_common(&path, &admin()).expect("seed");
    assert_eq!(first.tests_added, 0);
    let again = seed_common(&path, &admin()).expect("seed again");
    assert_eq!((again.tests_added, again.profiles_added), (0, 0));

    // A fresh catalog with one test under another code and the same name.
    let conn = db::open(&path).expect("conn");
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF; DELETE FROM lab_profile_items; DELETE FROM lab_profiles; \
         DELETE FROM lab_reference_ranges; DELETE FROM lab_tests;",
    )
    .expect("wipe");
    numeric(&path, "Haemoglobin", "HB", 100, None);
    let fresh = seed_common(&path, &admin()).expect("fresh seed");
    assert!(fresh.tests_added > 30, "{fresh:?}");
    assert!(fresh.profiles_added >= 8, "{fresh:?}");
    // HGB (duplicate name) and the formulas that need it (MCH, MCHC) are skipped.
    assert_eq!(fresh.duplicates_skipped, 3, "{fresh:?}");
    let haemoglobins: i64 = conn
        .query_row("SELECT COUNT(*) FROM lab_tests WHERE LOWER(name) = 'haemoglobin'", [], |r| r.get(0))
        .expect("count");
    assert_eq!(haemoglobins, 1);
}
