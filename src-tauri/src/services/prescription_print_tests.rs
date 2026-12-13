use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::models::doctor::{CreateDoctor, UpdateDoctor};
use crate::models::patient::CreatePatient;
use crate::models::prescription::{CreatePrescription, PrescriptionItemInput};
use crate::models::shift::OpenShift;
use crate::models::user::Role;
use crate::services::{doctor_service, patient_service, prescription_service, shift_service, visit_service};

#[test]
fn prints_the_newest_prescription_with_signature_details_and_no_money() {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let path = std::env::temp_dir().join(format!("bch-rx-print-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    let patient = patient_service::create_or_find(
        &path,
        CreatePatient {
            name: "Rx Patient".into(),
            phone: Some("0300-1234567".into()),
            alt_phone: None,
            cnic: Some("12345-1234567-1".into()),
            cnic_reason: None,
            gender: Some("female".into()),
            date_of_birth: None,
            age_years: Some(41),
            address: None,
            blood_group: None,
            allergies: None,
            chronic_conditions: None,
            notes: None,
        },
    )
    .expect("patient");
    let doctor = doctor_service::create(
        &path,
        CreateDoctor { name: "Dr Rx".into(), specialty: Some("Medicine".into()), default_fee_paise: 70_000, specialty_detail: None },
    )
    .expect("doctor");
    doctor_service::update(
        &path,
        doctor.id,
        UpdateDoctor {
            name: "Dr Rx".into(),
            specialty: Some("Medicine".into()),
            default_fee_paise: 70_000,
            active: true,
            pmdc_number: Some("98765-P".into()),
            specialty_detail: None,
        },
    )
    .expect("pmdc");
    let shift = shift_service::open(
        &path,
        OpenShift { shift_type: "morning".into(), business_date: "2026-12-02".into(), opened_by: None, opening_cash_paise: 0 },
    )
    .expect("shift");
    let visit = visit_service::create(
        &path,
        crate::models::visit::CreateVisit { shift_id: shift.id, patient_id: patient.id, doctor_id: Some(doctor.id), notes: None },
    )
    .expect("visit");
    let actor = SessionUser::test_as(1, "doc", "Doc", Role::Doctor, Some(doctor.id));
    assert!(matches!(
        data(&path, &actor, visit.id),
        Err(AppError::Domain { code: "PRESCRIPTION_REQUIRED", .. })
    ));
    let item = |name: &str, days| PrescriptionItemInput {
        medicine_name: name.into(),
        dosage: Some("500 mg".into()),
        frequency: Some("1+0+1".into()),
        duration_days: days,
        instructions: Some("  ".into()),
        drug_id: None,
    };
    let input = CreatePrescription {
        visit_id: visit.id,
        doctor_id: Some(doctor.id),
        complaints: Some("Fever".into()),
        diagnosis: Some("  ".into()),
        advice: Some("Rest".into()),
        follow_up_on: None,
        items: vec![item("Amoxil", Some(5)), item("Panadol", Some(1))],
    };
    prescription_service::create(&path, input, &actor).expect("prescription");

    let print = data(&path, &actor, visit.id).expect("print data");
    assert_eq!(print.items.len(), 2);
    assert_eq!(print.items[0].duration.as_deref(), Some("5 days"));
    assert_eq!(print.items[1].duration.as_deref(), Some("1 day"));
    assert_eq!(print.items[0].notes, None);
    assert_eq!(print.diagnosis, None, "blank sections are dropped");
    assert_eq!(print.doctor_pmdc.as_deref(), Some("98765-P"));
    assert_eq!(print.cnic.as_deref(), Some("12345-1234567-1"));
    let json = serde_json::to_string(&print).expect("json");
    assert!(!json.contains("70000") && !json.to_lowercase().contains("paise"));
    std::fs::remove_file(path).ok();
}
