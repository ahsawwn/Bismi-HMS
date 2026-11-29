use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::services::shift_service;

fn test_db_path() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    std::env::temp_dir().join(format!("bismi-shift-type-delete-{nanos}.db"))
}

#[test]
fn admin_deletes_an_unused_shift_type() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let created = create(
        &path,
        CreateShiftDefinition {
            code: "extra".into(),
            label: "Extra".into(),
            sort_order: 9,
        },
        "admin",
    )
    .expect("created");

    assert!(delete(&path, created.id, "admin").expect("delete"));
    assert!(
        shift_definition_repo::find_by_id(&db::open(&path).expect("open"), created.id)
            .expect("lookup")
            .is_none()
    );
    std::fs::remove_file(path).ok();
}

#[test]
fn shift_type_used_by_a_shift_is_kept() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    shift_service::open(
        &path,
        crate::models::shift::OpenShift {
            shift_type: "morning".into(),
            business_date: "2026-11-29".into(),
            opened_by: Some("admin".into()),
            opening_cash_paise: 0,
        },
    )
    .expect("shift");
    let morning = list(&path)
        .expect("list")
        .into_iter()
        .find(|item| item.code == "morning")
        .expect("morning type");

    assert_eq!(
        delete(&path, morning.id, "admin")
            .err()
            .map(|error| error.code()),
        Some("SHIFT_DEFINITION_IN_USE")
    );
    std::fs::remove_file(path).ok();
}
