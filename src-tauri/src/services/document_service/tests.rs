use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::models::user::Role;

const PDF: &[u8] = b"%PDF-1.4 test";

fn setup() -> PathBuf {
    let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let dir = std::env::temp_dir().join(format!("bismi-docs-{unique}"));
    fs::create_dir_all(&dir).expect("dir");
    let path = dir.join("bismi.db");
    db::run_migrations(&path).expect("migrations");
    db::open(&path)
        .expect("open")
        .execute_batch(
            "INSERT INTO users (id, username, display_name, password_hash, role) VALUES \
             (1, 'admin', 'Admin', 'hash', 'admin'), (4, 'doc', 'Dr Ayesha', 'hash', 'doctor'); \
             INSERT INTO patients (id, name) VALUES (42, 'Amna'); \
             INSERT INTO shifts (id, shift_type, business_date) VALUES (1, 'morning', '2026-12-08'); \
             INSERT INTO visits (id, shift_id, patient_id, patient_name) VALUES (142, 1, 42, 'Amna'), \
               (143, 1, NULL, 'Walk-in'); \
             INSERT INTO lab_orders (id, visit_id) VALUES (38, 142);",
        )
        .expect("seed");
    path
}

fn admin() -> SessionUser {
    SessionUser::test_as(1, "admin", "Admin", Role::Admin, None)
}
fn doctor() -> SessionUser {
    SessionUser::test_as(4, "doc", "Dr Ayesha", Role::Doctor, Some(1))
}
fn input(kind: &str, table: &str, id: i64) -> SaveDocumentInput {
    SaveDocumentInput { kind: kind.into(), ref_table: table.into(), ref_id: id }
}

#[test]
fn files_each_kind_separately_and_overwrites_a_regeneration() {
    let db = setup();
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let rx = save_generated(&db, &admin(), PDF, &input("prescription", "visit", 142)).expect("rx");
    assert_eq!(rx, format!("42/{date}_prescription_visit-142.pdf"));
    let lab = save_generated(&db, &admin(), PDF, &input("lab_report", "lab_order", 38)).expect("lab");
    assert_eq!(lab, format!("42/{date}_lab_report_order-38.pdf"));
    save_generated(&db, &admin(), PDF, &input("invoice_a4", "visit", 142)).expect("invoice");
    save_generated(&db, &admin(), b"%PDF-1.4 newer", &input("prescription", "visit", 142)).expect("again");

    let docs = list_patient_documents(&db, &admin(), 42, None).expect("list");
    assert_eq!(docs.len(), 3);
    assert!(docs.iter().all(|doc| doc.patient_id == 42 && doc.visit_id == Some(142)));
    let rx_doc = docs.iter().find(|doc| doc.kind == "prescription").expect("rx row");
    assert_eq!(rx_doc.size_bytes, 14);
    assert_eq!(fs::read(patients_root(&db).join(&rx)).expect("file"), b"%PDF-1.4 newer");
    assert_eq!(list_visit_documents(&db, &admin(), 142).expect("visit").len(), 3);
    assert_eq!(list_patient_documents(&db, &admin(), 42, Some("lab_report")).expect("kind").len(), 1);
}

#[test]
fn doctors_never_see_or_save_money_documents() {
    let db = setup();
    save_generated(&db, &admin(), PDF, &input("invoice_a4", "visit", 142)).expect("invoice");
    save_generated(&db, &admin(), PDF, &input("prescription", "visit", 142)).expect("rx");
    let docs = list_patient_documents(&db, &doctor(), 42, None).expect("list");
    assert_eq!(docs.iter().map(|doc| doc.kind.as_str()).collect::<Vec<_>>(), ["prescription"]);
    let invoice = list_patient_documents(&db, &admin(), 42, Some("invoice_a4")).expect("admin")[0].id;
    assert!(document_bytes(&db, &doctor(), invoice).is_err());
    assert!(save_generated(&db, &doctor(), PDF, &input("invoice_80mm", "visit", 142)).is_err());
}

#[test]
fn refuses_bad_input_and_walk_in_visits() {
    let db = setup();
    assert!(save_generated(&db, &admin(), b"not a pdf", &input("prescription", "visit", 142)).is_err());
    assert!(save_generated(&db, &admin(), PDF, &input("selfie", "visit", 142)).is_err());
    assert!(save_generated(&db, &admin(), PDF, &input("prescription", "users", 1)).is_err());
    assert!(save_generated(&db, &admin(), PDF, &input("prescription", "visit", 999)).is_err());
    let walk_in = save_generated(&db, &admin(), PDF, &input("prescription", "visit", 143));
    assert!(matches!(walk_in, Err(AppError::Domain { code: "NO_PATIENT_RECORD", .. })));
}

#[test]
fn delete_removes_file_and_row() {
    let db = setup();
    let relative = save_generated(&db, &admin(), PDF, &input("prescription", "visit", 142)).expect("rx");
    let id = list_patient_documents(&db, &admin(), 42, None).expect("list")[0].id;
    let (_, path) = document_path(&db, &admin(), id).expect("path");
    assert!(path.ends_with(relative.replace('/', std::path::MAIN_SEPARATOR_STR)));
    delete_document(&db, &admin(), id).expect("delete");
    assert!(!patients_root(&db).join(&relative).exists());
    assert!(list_patient_documents(&db, &admin(), 42, None).expect("list").is_empty());
}

#[test]
fn host_files_outside_the_data_folder_are_refused() {
    let db = setup();
    let outside = std::env::temp_dir().join(format!("outside-{}.pdf", std::process::id()));
    fs::write(&outside, PDF).expect("write");
    assert!(save_host_file(&db, &admin(), &outside, &input("prescription", "visit", 142)).is_err());
    let inside = db.parent().expect("dir").join("prints");
    fs::create_dir_all(&inside).expect("prints");
    let file = inside.join("rx.pdf");
    fs::write(&file, PDF).expect("write");
    save_host_file(&db, &admin(), &file, &input("prescription", "visit", 142)).expect("inside");
    fs::remove_file(outside).ok();
}

#[test]
fn backup_copies_the_document_library() {
    let db = setup();
    let relative = save_generated(&db, &admin(), PDF, &input("prescription", "visit", 142)).expect("rx");
    let out = db.parent().expect("dir").join("backups");
    fs::create_dir_all(&out).expect("out");
    let target = crate::services::backup_service::backup(&db, &out, Some("admin")).expect("backup");
    let stem = target.file_stem().expect("stem").to_string_lossy().into_owned();
    let copy = out.join(format!("{stem}_documents")).join("patients").join(&relative);
    assert_eq!(fs::read(copy).expect("copied"), PDF);
}

#[test]
fn recent_documents_follow_the_money_filter_and_carry_the_patient_name() {
    let db = setup();
    save_generated(&db, &admin(), PDF, &input("prescription", "visit", 142)).expect("rx");
    save_generated(&db, &admin(), PDF, &input("invoice_a4", "visit", 142)).expect("invoice");
    save_generated(&db, &admin(), PDF, &input("lab_report", "lab_order", 38)).expect("lab");

    let all = list_recent_documents(&db, &admin(), None).expect("admin");
    assert_eq!(all.len(), 3);
    assert!(all.iter().all(|row| row.patient_name.as_deref() == Some("Amna")));
    assert_eq!(list_recent_documents(&db, &admin(), Some(2)).expect("limit").len(), 2);

    let clinical = list_recent_documents(&db, &doctor(), Some(20)).expect("doctor");
    let mut kinds: Vec<_> = clinical.iter().map(|row| row.document.kind.as_str()).collect();
    kinds.sort_unstable();
    assert_eq!(kinds, ["lab_report", "prescription"]);
}
