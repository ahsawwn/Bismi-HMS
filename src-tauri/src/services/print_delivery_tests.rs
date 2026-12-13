use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::db;
use crate::models::doctor::CreateDoctor;
use crate::models::patient::CreatePatient;
use crate::models::queue::IssueToken;
use crate::models::shift::OpenShift;
use crate::models::user::{Role, SessionUser};
use crate::models::visit::{CreateVisit, CreateVisitCharge, SetVisitStatus};
use crate::services::{
    doctor_service, patient_service, queue_service, shift_service, visit_service,
};

use super::*;

/// Manual POS-80 verification: generates both artifacts and prints them on
/// the default printer, plus a configured printer when `BCH_TEST_PRINTER` is
/// set. Run with `cargo test --lib -- --ignored --nocapture`.
#[test]
#[ignore = "sends real jobs to the default printer"]
fn send_sample_escpos_receipts() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let db_path = std::env::temp_dir().join(format!("bch-escpos-verify-{nanos}.db"));
    db::run_migrations(&db_path).unwrap();
    let admin = SessionUser::test(Role::Admin, None);
    let doctor = doctor_service::create(
        &db_path,
        CreateDoctor {
            name: "Dr Ahmed Khan".into(),
            specialty: Some("General Medicine".into()),
            default_fee_paise: 50_000,
            specialty_detail: None,
        },
    )
    .unwrap();
    doctor_service::set_duty(
        &db_path,
        &crate::services::events::EventBus::new(),
        &admin,
        doctor.id,
        true,
        None,
    )
    .unwrap();
    let shift = shift_service::open(
        &db_path,
        OpenShift {
            shift_type: "morning".into(),
            business_date: "2026-11-29".into(),
            opened_by: Some("verifier".into()),
            opening_cash_paise: 0,
        },
    )
    .unwrap();
    let patient = patient_service::create_or_find(
        &db_path,
        CreatePatient {
            name: "John Doe".into(),
            phone: Some("0300-1234567".into()),
            alt_phone: None,
            cnic: None,
            cnic_reason: Some(patient_service::WALK_IN_REASON.into()),
            gender: None,
            date_of_birth: None,
            age_years: Some(35),
            address: None,
            blood_group: None,
            allergies: None,
            chronic_conditions: None,
            notes: None,
        },
    )
    .unwrap();
    let visit = visit_service::create(
        &db_path,
        CreateVisit {
            shift_id: shift.id,
            patient_id: patient.id,
            doctor_id: Some(doctor.id),
            notes: None,
        },
    )
    .unwrap();
    queue_service::issue(
        &db_path,
        &admin,
        IssueToken {
            visit_id: visit.id,
            doctor_id: doctor.id,
            business_date: shift.business_date.clone(),
        },
    )
    .unwrap();
    visit_service::add_charge(
        &db_path,
        CreateVisitCharge {
            visit_id: visit.id,
            category: "doctor_fee".into(),
            description: "Consultation".into(),
            amount_paise: 50_000,
            paid_method: Some("cash".into()),
            paid_reference: None,
        },
        "verifier",
    )
    .unwrap();
    let completed = visit_service::set_status(
        &db_path,
        visit.id,
        SetVisitStatus {
            status: "completed".into(),
        },
        Some("verifier"),
    )
    .unwrap();
    assert!(completed.invoice_number.is_some());

    crate::reports::pdf::keep_sample("invoice_80mm", &invoice_receipt::bytes(&db_path, visit.id).unwrap());
    let token = token_slip::escpos(&db_path, visit.id).unwrap();
    let invoice = invoice_receipt::escpos(&db_path, visit.id).unwrap();
    let artifact_dir = PathBuf::from(
        std::env::var("BCH_ARTIFACT_DIR")
            .unwrap_or_else(|_| "../artifacts/pdf-verification".into()),
    );
    std::fs::create_dir_all(&artifact_dir).unwrap();
    std::fs::write(artifact_dir.join("token-escpos.bin"), &token).unwrap();
    std::fs::write(artifact_dir.join("invoice-80mm-escpos.bin"), &invoice).unwrap();

    let configured = std::env::var("BCH_TEST_PRINTER")
        .ok()
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty());
    for printer in [None, configured.as_deref()] {
        raw_print::print_to(&token, printer).unwrap();
        raw_print::print_to(&invoice, printer).unwrap();
        println!(
            "printed visit {} token and invoice {} on {} ({} / {} bytes)",
            visit.id,
            completed.invoice_number.as_deref().unwrap_or_default(),
            printer.unwrap_or("the default printer"),
            token.len(),
            invoice.len()
        );
    }
    std::fs::remove_file(&db_path).ok();
}
