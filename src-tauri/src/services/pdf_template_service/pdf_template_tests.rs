use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::models::pdf_template::SavePdfTemplate;

fn test_db_path() -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    std::env::temp_dir().join(format!("bismi-pdf-template-{nanos}.db"))
}

#[test]
fn lists_eleven_builtin_templates() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let templates = list(&path).expect("list");
    assert_eq!(templates.len(), 11);
    assert!(templates.iter().all(|item| item.is_builtin));
    assert!(templates
        .iter()
        .any(|item| item.kind == "token_80mm" && item.paper_width_mm == 80.0));
    std::fs::remove_file(path).ok();
}

#[test]
fn only_the_lab_report_ships_on_pdfme_and_others_flip_explicitly() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let engines = list_engines(&path).expect("engines");
    assert_eq!(engines.len(), 11);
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
fn save_and_reset_round_trip() {
    let path = test_db_path();
    db::run_migrations(&path).expect("migrations");
    let original = get(&path, "token_80mm").expect("builtin");
    let mut edited: serde_json::Value =
        serde_json::from_str(&original.template_json).expect("json");
    edited["sampledata"][0]["tokenNumber"] = serde_json::json!("CUSTOM-1");
    let saved = save(
        &path,
        "token_80mm",
        SavePdfTemplate {
            name: "My token".into(),
            paper_width_mm: 80.0,
            paper_height_mm: 200.0,
            template_json: edited.to_string(),
        },
        "admin",
    )
    .expect("save");
    assert!(!saved.is_builtin);
    assert_eq!(saved.version, 1);
    assert!(saved.template_json.contains("CUSTOM-1"));

    let reset = reset_to_builtin(&path, "token_80mm", "admin").expect("reset");
    assert!(reset.is_builtin);
    assert_eq!(reset.template_json, original.template_json);
    std::fs::remove_file(path).ok();
}
