use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::models::doctor::{CreateDoctor, UpdateDoctor};
use crate::models::patient::CreatePatient;
use crate::models::prescription::{CreatePrescription, PrescriptionItemInput};
use crate::models::shift::OpenShift;
use crate::models::user::Role;
use crate::services::{doctor_service, patient_service, prescription_service, shift_service, visit_service};

/// Minimal patient + doctor + open shift + open visit, ready for a prescription.
fn setup(path: &std::path::Path, allergies: Option<&str>) -> (i64, crate::models::user::SessionUser) {
    db::run_migrations(path).expect("migrations");
    let patient = patient_service::create_or_find(
        path,
        CreatePatient {
            name: "Rx Patient".into(),
            phone: Some("0300-7654321".into()),
            alt_phone: None,
            cnic: None,
            cnic_reason: None,
            gender: Some("male".into()),
            date_of_birth: None,
            age_years: Some(30),
            address: None,
            blood_group: None,
            allergies: allergies.map(str::to_owned),
            chronic_conditions: None,
            notes: None,
        },
    )
    .expect("patient");
    let doctor = doctor_service::create(
        path,
        CreateDoctor { name: "Dr Setup".into(), specialty: Some("Medicine".into()), default_fee_paise: 50_000, specialty_detail: None },
    )
    .expect("doctor");
    let shift = shift_service::open(
        path,
        OpenShift { shift_type: "morning".into(), business_date: "2026-12-10".into(), opened_by: None, opening_cash_paise: 0 },
    )
    .expect("shift");
    let visit = visit_service::create(
        path,
        crate::models::visit::CreateVisit { shift_id: shift.id, patient_id: patient.id, doctor_id: Some(doctor.id), notes: None },
    )
    .expect("visit");
    let actor = SessionUser::test_as(1, "doc", "Doc", Role::Doctor, Some(doctor.id));
    (visit.id, actor)
}

fn temp_db(tag: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    std::env::temp_dir().join(format!("bch-rx-print-{tag}-{nanos}.db"))
}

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

#[test]
fn item_with_no_drug_match_has_no_indication_or_instructions() {
    let path = temp_db("no-drug");
    let (visit_id, actor) = setup(&path, None);
    let input = CreatePrescription {
        visit_id,
        doctor_id: actor.doctor_id,
        complaints: None,
        diagnosis: None,
        advice: None,
        follow_up_on: None,
        items: vec![PrescriptionItemInput {
            medicine_name: "Some Free-Typed Tablet".into(),
            dosage: None,
            frequency: None,
            duration_days: None,
            instructions: None,
            drug_id: None,
        }],
    };
    prescription_service::create(&path, input, &actor).expect("prescription");

    let print = data(&path, &actor, visit_id).expect("print data");
    assert_eq!(print.items.len(), 1);
    assert!(print.items[0].indication.is_none());
    assert!(print.items[0].instructions.is_none());
    std::fs::remove_file(path).ok();
}

/// `prescription.show_drug_purpose` is off by default (migration 067) pending medical-director
/// review of the seeded catalogue text, so a catalogue-matched drug prints no indication/
/// instructions until an admin turns it on.
#[test]
fn drug_purpose_is_withheld_until_the_setting_is_turned_on() {
    let path = temp_db("drug-match-gated");
    let (visit_id, actor) = setup(&path, None);
    let connection = db::open(&path).expect("open");
    connection
        .execute(
            "INSERT INTO common_drugs (name, generic_name, indication, default_instructions) \
             VALUES ('Catalogued Tab', 'catalogued generic', 'Fever / pain', 'Take after meals')",
            [],
        )
        .expect("seed drug");
    let drug_id: i64 = connection
        .query_row("SELECT id FROM common_drugs WHERE name = 'Catalogued Tab'", [], |row| row.get(0))
        .expect("drug id");
    drop(connection);

    let input = CreatePrescription {
        visit_id,
        doctor_id: actor.doctor_id,
        complaints: None,
        diagnosis: None,
        advice: None,
        follow_up_on: None,
        items: vec![PrescriptionItemInput {
            medicine_name: "Catalogued Tab".into(),
            dosage: None,
            frequency: None,
            duration_days: None,
            instructions: None,
            drug_id: Some(drug_id),
        }],
    };
    prescription_service::create(&path, input, &actor).expect("prescription");

    // Default (unreviewed): the purpose/instructions column stays empty.
    let print = data(&path, &actor, visit_id).expect("print data");
    assert_eq!(print.items.len(), 1);
    assert!(print.items[0].indication.is_none(), "must be withheld by default");
    assert!(print.items[0].instructions.is_none(), "must be withheld by default");

    // Turned on (medical director reviewed): the same item now carries it.
    let connection = db::open(&path).expect("open");
    crate::db::repositories::settings_repo::set(&connection, "prescription.show_drug_purpose", "true")
        .expect("enable setting");
    drop(connection);
    let print = data(&path, &actor, visit_id).expect("print data");
    assert_eq!(print.items[0].indication.as_deref(), Some("Fever / pain"));
    assert_eq!(print.items[0].instructions.as_deref(), Some("Take after meals"));
    std::fs::remove_file(path).ok();
}

#[test]
fn no_allergies_no_red_flags_yields_none_not_empty_string() {
    let path = temp_db("no-allergy-red-flag");
    let (visit_id, actor) = setup(&path, None);
    let input = CreatePrescription {
        visit_id,
        doctor_id: actor.doctor_id,
        complaints: None,
        diagnosis: None,
        advice: None,
        follow_up_on: None,
        items: vec![PrescriptionItemInput {
            medicine_name: "Panadol".into(),
            dosage: None,
            frequency: None,
            duration_days: None,
            instructions: None,
            drug_id: None,
        }],
    };
    prescription_service::create(&path, input, &actor).expect("prescription");

    let print = data(&path, &actor, visit_id).expect("print data");
    assert!(print.allergies.is_none());
    assert!(print.red_flags.is_none());
    std::fs::remove_file(path).ok();
}

#[test]
fn qr_data_uri_is_present_and_scoped_to_this_visit_id() {
    let path = temp_db("qr");
    let (visit_id, actor) = setup(&path, None);
    let input = CreatePrescription {
        visit_id,
        doctor_id: actor.doctor_id,
        complaints: None,
        diagnosis: None,
        advice: None,
        follow_up_on: None,
        items: vec![PrescriptionItemInput {
            medicine_name: "Panadol".into(),
            dosage: None,
            frequency: None,
            duration_days: None,
            instructions: None,
            drug_id: None,
        }],
    };
    prescription_service::create(&path, input, &actor).expect("prescription");

    let print = data(&path, &actor, visit_id).expect("print data");
    let uri = print.qr_data_uri.expect("qr data uri present");
    assert!(uri.starts_with("data:image/png;base64,"));
    let expected = crate::services::document_verification::qr("BISMI-RX", visit_id).expect("qr for this visit");
    assert_eq!(uri, expected, "qr is scoped to this visit id");
    std::fs::remove_file(path).ok();
}
