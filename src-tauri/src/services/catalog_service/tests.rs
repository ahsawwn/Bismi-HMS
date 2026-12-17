use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::{drugs, history, names, suggestions};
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
        red_flags: None,
        complete: true,
        vitals_waiver_reason: None,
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
    let panadol = drugs::search(&path, Some("pana".into()), None, None).expect("search");
    let first = panadol.first().expect("Panadol is seeded");
    assert_eq!(first.name, "Panadol");
    let by_generic = drugs::search(&path, Some("paracet".into()), None, None).expect("generic");
    assert!(by_generic.iter().any(|drug| drug.name == "Calpol"));
    let others = drugs::alternatives(&path, "Paracetamol").expect("alternatives");
    assert!(others.len() >= 2);
    assert_eq!(drugs::record_pick(&path, first.id, None, None).expect("pick"), 1);
    assert!(drugs::record_pick(&path, 999_999, None, None).is_err());
    std::fs::remove_file(path).ok();
}

#[test]
fn name_search_uses_the_last_word() {
    let path = fresh_db();
    let found = names::search(&path, Some("Muhammad Al".into()), Some("male".into()), None, None).expect("names");
    assert!(found.iter().any(|name| name.name == "Ali"));
    // A single typed character is still a valid trigger (1+ chars, not 2+):
    // it must find at least the seeded "Ali"/"Ahmed"/"Amina"... without erroring.
    assert!(!names::search(&path, Some("A".into()), None, None, None).expect("short").is_empty());
    std::fs::remove_file(path).ok();
}

#[test]
fn drug_and_name_picks_are_remembered_per_user() {
    let path = fresh_db();
    db::open(&path)
        .expect("open")
        .execute_batch(
            "INSERT INTO users (id, username, display_name, password_hash, role) VALUES
               (1, 'dr_one', 'Dr One', 'x', 'doctor'), (2, 'dr_two', 'Dr Two', 'x', 'doctor');",
        )
        .expect("seed users");
    let panadol = drugs::search(&path, Some("pana".into()), None, None).expect("search");
    let first = panadol.first().expect("Panadol is seeded");
    drugs::record_pick(&path, first.id, Some(1), Some("pana".into())).expect("pick");

    // That user's own recent pick now comes back marked `recent`, even for
    // a different (still matching) query.
    let again = drugs::search(&path, Some("pan".into()), Some(1), None).expect("search again");
    let recalled = again.iter().find(|drug| drug.id == first.id).expect("recalled");
    assert_eq!(recalled.reason, "recent");

    // A different user has no history yet, so the same drug comes back as
    // an ordinary match instead.
    let other_user = drugs::search(&path, Some("pan".into()), Some(2), None).expect("search other");
    let as_other = other_user.iter().find(|drug| drug.id == first.id).expect("still findable");
    assert_ne!(as_other.reason, "recent");

    history::record(&path, 1, "name", 1, "ali").expect("record name pick");
    assert_eq!(history::recent_ids(&path, 1, "name", 10).expect("recent"), vec![1]);
    assert!(history::recent_ids(&path, 2, "name", 10).expect("recent").is_empty());
    std::fs::remove_file(path).ok();
}
