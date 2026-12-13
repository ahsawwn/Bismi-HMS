use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::models::iv::CreateIvRecording;
use crate::models::patient::CreatePatient;
use crate::models::shift::OpenShift;
use crate::models::user::Role;
use crate::services::{doctor_service, iv_service, patient_service, shift_service, visit_service};

fn order(name: &str, dosage: Option<&str>, frequency: Option<&str>) -> IvRecording {
    IvRecording {
        id: 1,
        visit_id: 1,
        patient_id: None,
        patient_name: String::new(),
        doctor_id: 1,
        doctor_name: String::new(),
        medicine_name: name.into(),
        dosage: dosage.map(Into::into),
        frequency: frequency.map(Into::into),
        reason: None,
        admission_id: None,
        created_by: String::new(),
        created_at: String::new(),
        status: "ordered".into(),
        status_updated_at: None,
        status_updated_by: None,
        fluid_id: None,
        volume_ml: None,
        rate_ml_hr: None,
        started_at: None,
        paused_at: None,
        pause_reason: None,
        completed_at: None,
        additives: Vec::new(),
    }
}

#[test]
fn takes_an_iv_order_apart() {
    let item = parse_item(&order(
        "Normal saline 0.9% (NS) + KCl + Vitamin C",
        Some("500 ml"),
        Some("100 ml/hr over 4 hr"),
    ));
    assert_eq!(item.fluid, "Normal saline 0.9% (NS)");
    assert_eq!(item.additives, vec!["KCl", "Vitamin C"]);
    assert_eq!(item.volume.as_deref(), Some("500 ml"));
    assert_eq!(item.rate.as_deref(), Some("100 ml/hr"));
    assert_eq!(item.duration.as_deref(), Some("4 hr"));

    let only_duration = parse_item(&order("RL", None, Some("over 2 hr")));
    assert_eq!((only_duration.rate, only_duration.duration.as_deref()), (None, Some("2 hr")));
    let free_text = parse_item(&order("D5W", None, Some("stat")));
    assert_eq!((free_text.rate.as_deref(), free_text.duration), (Some("stat"), None));
}

#[test]
fn one_slip_lists_every_iv_order_with_a_stable_code_and_no_prices() {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let path = std::env::temp_dir().join(format!("bch-iv-slip-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    let patient = patient_service::create_or_find(
        &path,
        CreatePatient {
            name: "Slip Patient".into(),
            phone: None,
            alt_phone: None,
            cnic: None,
            cnic_reason: Some(patient_service::WALK_IN_REASON.into()),
            gender: None,
            date_of_birth: None,
            age_years: None,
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
        crate::models::doctor::CreateDoctor { name: "Dr Slip".into(), specialty: None, default_fee_paise: 90_000, specialty_detail: None },
    )
    .expect("doctor");
    let shift = shift_service::open(
        &path,
        OpenShift {
            shift_type: "morning".into(),
            business_date: "2026-12-02".into(),
            opened_by: None,
            opening_cash_paise: 0,
        },
    )
    .expect("shift");
    let visit = visit_service::create(
        &path,
        crate::models::visit::CreateVisit {
            shift_id: shift.id,
            patient_id: patient.id,
            doctor_id: Some(doctor.id),
            notes: None,
        },
    )
    .expect("visit");
    let actor = SessionUser::test_as(1, "doc", "Doc", Role::Doctor, Some(doctor.id));
    assert!(matches!(
        data(&path, &actor, visit.id),
        Err(AppError::Domain { code: "IV_ORDER_REQUIRED", .. })
    ));
    for (name, frequency) in [("NS + KCl", "100 ml/hr over 4 hr"), ("RL", "80 ml/hr")] {
        let input = CreateIvRecording {
            visit_id: visit.id,
            medicine_name: name.into(),
            dosage: Some("500 ml".into()),
            frequency: Some(frequency.into()),
            reason: None,
            fluid_id: None,
            volume_ml: None,
            rate_ml_hr: None,
            additives: Vec::new(),
        };
        iv_service::create(&path, &actor, input).expect("iv order");
    }

    let slip = data(&path, &actor, visit.id).expect("slip");
    assert_eq!(slip.items.len(), 2);
    assert_eq!(slip.verification_code.len(), CODE_LENGTH);
    assert_eq!(data(&path, &actor, visit.id).expect("again").verification_code, slip.verification_code);
    let text = String::from_utf8_lossy(&escpos(&slip, Default::default())).into_owned();
    assert!(text.contains("NS 500 ml") && text.contains("RL 500 ml") && text.contains("+ KCl"));
    assert!(text.contains(&slip.verification_code));
    assert!(!text.contains("Rs") && !text.contains("900"));
    assert!(bytes(&path, visit.id).expect("pdf").starts_with(b"%PDF"));
    crate::reports::pdf::keep_sample("iv_order_80mm", &bytes(&path, visit.id).expect("pdf"));
    std::fs::remove_file(path).ok();
}
