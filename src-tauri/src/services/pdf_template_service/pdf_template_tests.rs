use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::models::pdf_template::{CreatePdfTemplate, DuplicatePdfTemplate, SavePdfTemplate};

fn test_db_path() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    std::env::temp_dir().join(format!("bismi-pdf-template-{nanos}.db"))
}

#[test]
fn ensure_builtin_rows_seeds_every_kind_once() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");

    let first = list(&path).expect("list");
    assert_eq!(first.len(), KINDS.len());
    assert!(first.iter().all(|item| item.is_builtin));
    assert!(first.iter().all(|item| item.is_active));

    let second = list(&path).expect("list again");
    assert_eq!(second.len(), first.len());
    let mut first_ids: Vec<i64> = first.iter().map(|item| item.id).collect();
    let mut second_ids: Vec<i64> = second.iter().map(|item| item.id).collect();
    first_ids.sort();
    second_ids.sort();
    assert_eq!(first_ids, second_ids);

    std::fs::remove_file(path).ok();
}

#[test]
fn only_the_lab_report_ships_on_pdfme_and_others_flip_explicitly() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let engines = list_engines(&path).expect("engines");
    assert_eq!(engines.len(), KINDS.len());
    for (kind, engine) in &engines {
        let expected = if kind == "lab_report_a4" {
            ENGINE_PDFME
        } else {
            ENGINE_PRINTPDF
        };
        assert_eq!(engine, expected, "{kind}");
    }
    assert_eq!(
        engine_for(&path, Some("token_80mm")).expect("kind engine"),
        ENGINE_PRINTPDF
    );

    set_engine(&path, "token_80mm", "pdfme", "admin").expect("flip");
    assert_eq!(
        engine_for(&path, Some("token_80mm")).expect("kind engine"),
        ENGINE_PDFME
    );
    assert_eq!(
        engine_for(&path, Some("invoice_a4")).expect("other kind"),
        ENGINE_PRINTPDF
    );
    assert!(set_engine(&path, "token_80mm", "other", "admin").is_err());
    std::fs::remove_file(path).ok();
}

#[test]
fn delete_refuses_a_builtin_template() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let builtin = get_active_template(&path, "token_80mm").expect("builtin");

    let error = delete_template(&path, builtin.id, "admin").expect_err("refused");
    match error {
        AppError::Domain { code, .. } => assert_eq!(code, "TEMPLATE_IS_BUILTIN"),
        other => panic!("expected Domain error, got {other:?}"),
    }
    std::fs::remove_file(path).ok();
}

#[test]
fn delete_refuses_the_active_template_with_siblings() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let builtin = get_active_template(&path, "token_80mm").expect("builtin");

    let duplicate = duplicate_template(
        &path,
        builtin.id,
        DuplicatePdfTemplate {
            new_name: "My Copy".into(),
        },
        "admin",
    )
    .expect("duplicate");
    set_active_template(&path, duplicate.id, "admin").expect("activate duplicate");

    let error = delete_template(&path, duplicate.id, "admin").expect_err("refused");
    match error {
        AppError::Domain { code, .. } => assert_eq!(code, "CANNOT_DELETE_ACTIVE"),
        other => panic!("expected Domain error, got {other:?}"),
    }

    set_active_template(&path, builtin.id, "admin").expect("reactivate builtin");
    delete_template(&path, duplicate.id, "admin").expect("delete now succeeds");

    std::fs::remove_file(path).ok();
}

#[test]
fn import_rejects_json_without_base_pdf_or_schemas() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");

    let empty = import_template_json(&path, "token_80mm", "Bad", 80.0, 200.0, "{}", "admin");
    assert!(matches!(empty, Err(AppError::Validation(_))));

    let not_json =
        import_template_json(&path, "token_80mm", "Bad", 80.0, 200.0, "not json", "admin");
    assert!(matches!(not_json, Err(AppError::Validation(_))));

    std::fs::remove_file(path).ok();
}

#[test]
fn set_active_template_is_exclusive_per_kind() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let builtin = get_active_template(&path, "token_80mm").expect("builtin");

    let duplicate = duplicate_template(
        &path,
        builtin.id,
        DuplicatePdfTemplate {
            new_name: "My Copy".into(),
        },
        "admin",
    )
    .expect("duplicate");

    set_active_template(&path, duplicate.id, "admin").expect("activate");
    assert_eq!(
        get_active_template(&path, "token_80mm").expect("active").id,
        duplicate.id
    );

    let all = list(&path).expect("list");
    let builtin_row = all.iter().find(|row| row.id == builtin.id).expect("builtin row");
    assert!(!builtin_row.is_active);

    std::fs::remove_file(path).ok();
}

#[test]
fn set_active_errors_cleanly_instead_of_leaving_zero_active_rows() {
    // Simulates the race in Finding 3: kind K has active row A and inactive
    // row B; B is deleted (e.g. by a concurrent session) before the
    // set_active(B) transaction's second UPDATE runs. That must error and
    // roll back, never commit a kind with zero active rows.
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let active = get_active_template(&path, "token_80mm").expect("builtin active");

    let inactive = duplicate_template(
        &path,
        active.id,
        DuplicatePdfTemplate {
            new_name: "Will be deleted".into(),
        },
        "admin",
    )
    .expect("duplicate inactive row");
    assert!(!inactive.is_active);

    // Remove the row directly (bypassing the service) to simulate it having
    // been deleted by another session between the service's lookup and the
    // transaction's write.
    {
        let connection = db::open(&path).expect("open");
        pdf_template_repo::delete(&connection, inactive.id).expect("delete underneath");
    }

    let error = set_active_template(&path, inactive.id, "admin").expect_err("must error");
    match error {
        AppError::NotFound(_) => {}
        AppError::Domain { code, .. } => assert_eq!(code, "TEMPLATE_NOT_FOUND"),
        other => panic!("expected NotFound/Domain error, got {other:?}"),
    }

    // Kind still has exactly its original active row, never zero.
    let still_active = get_active_template(&path, "token_80mm").expect("active after failed set");
    assert_eq!(still_active.id, active.id);
    assert!(still_active.is_active);

    std::fs::remove_file(path).ok();
}

#[test]
fn update_template_on_a_builtin_row_keeps_is_builtin_true() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let builtin = get_active_template(&path, "token_80mm").expect("builtin");

    let mut edited: serde_json::Value =
        serde_json::from_str(&builtin.template_json).expect("json");
    edited["sampledata"][0]["tokenNumber"] = serde_json::json!("CUSTOM-1");

    let updated = update_template(
        &path,
        builtin.id,
        SavePdfTemplate {
            name: "Token 80mm".into(),
            paper_width_mm: 80.0,
            paper_height_mm: 200.0,
            template_json: edited.to_string(),
        },
        "admin",
    )
    .expect("update");

    assert!(updated.is_builtin);
    assert_eq!(updated.version, builtin.version + 1);
    assert!(updated.template_json.contains("CUSTOM-1"));

    std::fs::remove_file(path).ok();
}

#[test]
fn reload_builtin_templates_never_touches_custom_rows() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let builtin = get_active_template(&path, "token_80mm").expect("builtin");
    let original_json = builtin.template_json.clone();

    let mut edited: serde_json::Value = serde_json::from_str(&original_json).expect("json");
    edited["sampledata"][0]["tokenNumber"] = serde_json::json!("EDITED-BUILTIN");
    update_template(
        &path,
        builtin.id,
        SavePdfTemplate {
            name: "Token 80mm".into(),
            paper_width_mm: 80.0,
            paper_height_mm: 200.0,
            template_json: edited.to_string(),
        },
        "admin",
    )
    .expect("edit builtin");

    let custom = duplicate_template(
        &path,
        builtin.id,
        DuplicatePdfTemplate {
            new_name: "My Copy".into(),
        },
        "admin",
    )
    .expect("duplicate");
    let custom_json_after_duplicate = custom.template_json.clone();

    let reset_count = reload_builtin_templates(&path, "admin").expect("reload");
    assert_eq!(reset_count, KINDS.len());

    let builtin_after = get_template(&path, builtin.id).expect("builtin after reload");
    assert_eq!(builtin_after.template_json, original_json);

    let custom_after = get_template(&path, custom.id).expect("custom after reload");
    assert_eq!(custom_after.template_json, custom_json_after_duplicate);

    std::fs::remove_file(path).ok();
}

#[test]
fn reset_template_to_builtin_refuses_a_custom_row() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let builtin = get_active_template(&path, "token_80mm").expect("builtin");

    let custom = duplicate_template(
        &path,
        builtin.id,
        DuplicatePdfTemplate {
            new_name: "My Copy".into(),
        },
        "admin",
    )
    .expect("duplicate");

    let error = reset_template_to_builtin(&path, custom.id, "admin").expect_err("refused");
    match error {
        AppError::Domain { code, .. } => assert_eq!(code, "TEMPLATE_NOT_BUILTIN"),
        other => panic!("expected Domain error, got {other:?}"),
    }

    std::fs::remove_file(path).ok();
}

#[test]
fn create_template_inserts_a_custom_inactive_row() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let builtin = get_active_template(&path, "token_80mm").expect("builtin");

    let created = create_template(
        &path,
        CreatePdfTemplate {
            kind: "token_80mm".into(),
            name: "Brand new".into(),
            paper_width_mm: 80.0,
            paper_height_mm: 200.0,
            template_json: builtin.template_json.clone(),
        },
        "admin",
    )
    .expect("create");

    assert!(!created.is_builtin);
    assert!(!created.is_active);
    assert_eq!(created.version, 1);

    std::fs::remove_file(path).ok();
}

#[test]
fn update_then_reset_by_id_round_trips_the_active_builtin() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");

    let original = get_active_template(&path, "token_80mm").expect("builtin via get");
    let mut edited: serde_json::Value =
        serde_json::from_str(&original.template_json).expect("json");
    edited["sampledata"][0]["tokenNumber"] = serde_json::json!("CUSTOM-1");
    let saved = update_template(
        &path,
        original.id,
        SavePdfTemplate {
            name: "My token".into(),
            paper_width_mm: 80.0,
            paper_height_mm: 200.0,
            template_json: edited.to_string(),
        },
        "admin",
    )
    .expect("save");
    assert!(saved.is_builtin);
    assert!(saved.template_json.contains("CUSTOM-1"));

    let reset = reset_template_to_builtin(&path, original.id, "admin").expect("reset");
    assert!(reset.is_builtin);
    assert_eq!(reset.template_json, original.template_json);

    std::fs::remove_file(path).ok();
}
