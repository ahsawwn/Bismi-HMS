use super::*;
use crate::services::audit_service;

use test_support::test_db_path;

#[test]
fn seeded_definitions_are_listed_in_sort_order() {
    let path = test_db_path("seed");
    let definitions = list(&path).expect("list");
    let codes: Vec<_> = definitions.iter().map(|item| item.code.as_str()).collect();
    assert_eq!(codes, vec!["morning", "evening", "night"]);
    assert!(definitions.iter().all(|item| item.active));
    std::fs::remove_file(path).ok();
}

#[test]
fn create_validates_code_and_writes_audit() {
    let path = test_db_path("create");
    let error = create(
        &path,
        CreateShiftDefinition {
            code: "Bad Code".into(),
            label: "Bad".into(),
            sort_order: 0,
        },
        "admin",
    )
    .expect_err("invalid code");
    assert!(matches!(error, AppError::Validation(_)));

    let created = create(
        &path,
        CreateShiftDefinition {
            code: "weekend".into(),
            label: "  Weekend  ".into(),
            sort_order: 3,
        },
        "admin",
    )
    .expect("created");
    assert_eq!(created.label, "Weekend");

    let duplicate = create(
        &path,
        CreateShiftDefinition {
            code: "weekend".into(),
            label: "Weekend".into(),
            sort_order: 4,
        },
        "admin",
    )
    .expect_err("duplicate code");
    assert!(matches!(
        duplicate,
        AppError::Domain {
            code: "SHIFT_DEFINITION_EXISTS",
            ..
        }
    ));

    let audited = audit_service::list(&path)
        .expect("audit")
        .iter()
        .any(|entry| {
            entry.event_type == "shift_definition.created"
                && entry.actor.as_deref() == Some("admin")
        });
    assert!(audited);
    std::fs::remove_file(path).ok();
}

#[test]
fn update_edits_label_and_guards_the_last_active_definition() {
    let path = test_db_path("update");
    let night = list(&path)
        .expect("list")
        .into_iter()
        .find(|item| item.code == "night")
        .expect("night");
    let updated = update(
        &path,
        night.id,
        UpdateShiftDefinition {
            label: "Overnight".into(),
            active: false,
            sort_order: 9,
        },
        "admin",
    )
    .expect("updated");
    assert_eq!(updated.label, "Overnight");
    assert!(!updated.active);
    assert_eq!(updated.sort_order, 9);

    let morning = list(&path)
        .expect("list")
        .into_iter()
        .find(|item| item.code == "morning")
        .expect("morning");
    update(
        &path,
        morning.id,
        UpdateShiftDefinition {
            label: morning.label.clone(),
            active: false,
            sort_order: morning.sort_order,
        },
        "admin",
    )
    .expect("second deactivation");

    let evening = list(&path)
        .expect("list")
        .into_iter()
        .find(|item| item.code == "evening")
        .expect("evening");
    let error = update(
        &path,
        evening.id,
        UpdateShiftDefinition {
            label: evening.label,
            active: false,
            sort_order: evening.sort_order,
        },
        "admin",
    )
    .expect_err("last active definition");
    assert!(matches!(
        error,
        AppError::Domain {
            code: "SHIFT_DEFINITION_LAST_ACTIVE",
            ..
        }
    ));
    std::fs::remove_file(path).ok();
}
