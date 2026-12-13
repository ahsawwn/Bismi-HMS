use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::{drugs, names, suggestions};
use crate::db;
use crate::models::consultation::SaveConsultation;

fn fresh_db() -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-catalog-test-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    path
}

#[test]
fn suggestions_search_create_and_learn() {
    let path = fresh_db();
    let fever = suggestions::list(&path, "complaint", None, Some("fever".into()), None).expect("list");
    assert!(!fever.is_empty() && fever.iter().all(|row| row.text.to_lowercase().contains("fever")));
    assert!(suggestions::list(&path, "nonsense", None, None, None).is_err());
    // LIKE wildcards in a query are matched literally.
    assert!(suggestions::list(&path, "complaint", None, Some("%".into()), None).expect("list").is_empty());

    let made = suggestions::create(&path, "diagnosis", " Viral fever ", None, 1).expect("create");
    let again = suggestions::create(&path, "diagnosis", "viral FEVER", None, 1).expect("same text");
    assert_eq!(made.id, again.id);
    assert_eq!(suggestions::record_pick(&path, made.id).expect("pick"), 1);

    let input = SaveConsultation {
        visit_id: 1,
        doctor_id: 1,
        chief_complaints: None,
        examination_notes: None,
        diagnosis: Some("Viral fever, something only this patient has".into()),
        advice: None,
        follow_up_on: None,
        complete: true,
    };
    suggestions::learn_in(&db::open(&path).expect("open"), &input).expect("learn");
    let after = suggestions::list(&path, "diagnosis", None, Some("viral fever".into()), None).expect("list");
    assert_eq!(after.iter().find(|row| row.id == made.id).map(|row| row.frequency), Some(2));
    let unknown = suggestions::list(&path, "diagnosis", None, Some("only this patient".into()), None).expect("list");
    assert!(unknown.is_empty(), "free text is never added to the library");
    std::fs::remove_file(path).ok();
}

#[test]
fn drug_search_alternatives_and_picks() {
    let path = fresh_db();
    let panadol = drugs::search(&path, Some("pana".into()), None).expect("search");
    let first = panadol.first().expect("Panadol is seeded");
    assert_eq!(first.name, "Panadol");
    let by_generic = drugs::search(&path, Some("paracet".into()), None).expect("generic");
    assert!(by_generic.iter().any(|drug| drug.name == "Calpol"));
    let others = drugs::alternatives(&path, "Paracetamol").expect("alternatives");
    assert!(others.len() >= 2);
    assert_eq!(drugs::record_pick(&path, first.id).expect("pick"), 1);
    assert!(drugs::record_pick(&path, 999_999).is_err());
    std::fs::remove_file(path).ok();
}

#[test]
fn name_search_uses_the_last_word() {
    let path = fresh_db();
    let found = names::search(&path, Some("Muhammad Al".into()), Some("male".into()), None).expect("names");
    assert!(found.iter().any(|name| name.name == "Ali"));
    assert!(names::search(&path, Some("A".into()), None, None).expect("short").is_empty());
    std::fs::remove_file(path).ok();
}
