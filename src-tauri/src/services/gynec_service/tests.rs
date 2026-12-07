//! Gynec rules on a real migrated database: specialty gate, EDD, ANC upsert,
//! ultrasound sign/lock/reopen, images on disk, delivery, drug advice.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{Duration, NaiveDate};

use super::*;
use crate::models::gynec::{ClosePregnancyInput, DeliveryInput, UltrasoundImageInput, UltrasoundInput};
use crate::models::user::Role;

fn setup() -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let dir = std::env::temp_dir().join(format!("bismi-gynec-test-{nanos}"));
    std::fs::create_dir_all(&dir).expect("dir");
    let path = dir.join("bismi.db");
    db::run_migrations(&path).expect("migrations");
    db::open(&path)
        .expect("open")
        .execute_batch(
            "INSERT INTO wards (id, name, ward_type) VALUES (1, 'Maternity', 'general'), (2, 'ICU', 'icu');
             INSERT INTO beds (id, ward_id, bed_number, status) VALUES (1, 1, 'M-1', 'occupied');
             INSERT INTO patients (id, name, gender, blood_group) VALUES
               (1, 'Ayesha Khan', 'female', 'B+'), (2, 'Fatima Noor', 'female', NULL), (3, 'Ali', 'male', NULL);
             INSERT INTO doctors (id, name, specialty, active) VALUES
               (1, 'Fatima Bibi', 'Gynecology', 1), (2, 'Ahmed Khan', 'General Medicine', 1);
             INSERT INTO shifts (id, shift_type, business_date) VALUES (1, 'morning', '2026-12-01');
             INSERT INTO visits (id, shift_id, patient_name, patient_id, doctor_id) VALUES
               (1, 1, 'Ayesha Khan', 1, 1), (2, 1, 'Fatima Noor', 2, 1), (3, 1, 'Ali', 3, 1),
               (4, 1, 'Ayesha Khan', 1, 2), (5, 1, 'Ayesha Khan', 1, 1);
             INSERT INTO admissions (id, patient_id, bed_id, doctor_id, visit_id, daily_rate_paise) VALUES (1, 1, 1, 1, 1, 0);
             INSERT INTO staff (id, name, role, assigned_ward_id) VALUES (1, 'Nurse Sana', 'nurse', 1), (2, 'Nurse ICU', 'nurse', 2);
             INSERT INTO users (id, username, display_name, password_hash, role, staff_id, doctor_id) VALUES
               (1, 'admin', 'Admin', 'x', 'admin', NULL, NULL),
               (4, 'fatima', 'Dr Fatima', 'x', 'doctor', NULL, 1),
               (5, 'ahmed', 'Dr Ahmed', 'x', 'doctor', NULL, 2),
               (6, 'sana', 'Nurse Sana', 'x', 'nurse', 1, NULL),
               (7, 'icu', 'Nurse ICU', 'x', 'nurse', 2, NULL);",
        )
        .expect("seed");
    path
}

fn gyn() -> SessionUser { SessionUser::test_as(4, "fatima", "Dr Fatima", Role::Doctor, Some(1)) }
fn gp() -> SessionUser { SessionUser::test_as(5, "ahmed", "Dr Ahmed", Role::Doctor, Some(2)) }
fn admin() -> SessionUser { SessionUser::test_as(1, "admin", "Admin", Role::Admin, None) }
fn nurse(id: i64, staff: i64) -> SessionUser {
    let mut user = SessionUser::test_as(id, "nurse", "Nurse", Role::Nurse, None);
    user.staff_id = Some(staff);
    user
}

fn code<T: std::fmt::Debug>(result: Result<T, AppError>) -> String {
    result.unwrap_err().code().to_owned()
}

fn day(offset: i64) -> String {
    (today() + Duration::days(offset)).format("%Y-%m-%d").to_string()
}

fn pregnancy_input(patient_id: i64, lmp: &str) -> PregnancyInput {
    PregnancyInput {
        patient_id, lmp_date: lmp.into(), gravida: 2, para: 1, abortions: 0, living: 1,
        blood_group: None, high_risk: false, high_risk_reasons: vec![],
    }
}

fn dating_scan(pregnancy_id: i64) -> UltrasoundInput {
    UltrasoundInput {
        patient_id: 1, pregnancy_id: Some(pregnancy_id), visit_id: Some(1), scan_type: "obstetric_dating".into(),
        bpd_mm: Some(32.0), hc_mm: Some(118.0), ac_mm: Some(105.0), fl_mm: Some(22.0), efw_grams: Some(165),
        afi_cm: Some(13.0), fetal_heart_rate: Some(148), placenta_position: Some("anterior".into()),
        placenta_grade: Some("I".into()), ..Default::default()
    }
}

#[test]
fn edd_is_lmp_plus_280_days() {
    let lmp = NaiveDate::from_ymd_opt(2025, 9, 1).unwrap();
    assert_eq!(dates::edd_from_lmp(lmp), NaiveDate::from_ymd_opt(2026, 6, 8).unwrap());
    let g = dates::gestation_on(dates::edd_from_lmp(lmp), NaiveDate::from_ymd_opt(2025, 12, 10).unwrap());
    assert_eq!((g.weeks, g.days), (14, 2));
}

#[test]
fn only_gynec_doctors_record_pregnancies() {
    let path = setup();
    assert_eq!(code(create_pregnancy(&path, &gp(), pregnancy_input(1, &day(-100)))), "GYNEC_SPECIALTY_REQUIRED");
    assert_eq!(code(create_pregnancy(&path, &gyn(), pregnancy_input(1, &day(2)))), "LMP_IN_FUTURE");
    assert_eq!(code(create_pregnancy(&path, &gyn(), pregnancy_input(3, &day(-100)))), "PATIENT_NOT_FEMALE");
    let p = create_pregnancy(&path, &gyn(), pregnancy_input(1, &day(-100))).expect("create");
    assert_eq!(p.edd_date, day(180));
    assert_eq!(p.obstetric_code, "G2 P1 A0 L1");
    assert_eq!(p.blood_group.as_deref(), Some("B+"));
    let g = p.gestation.expect("gestation");
    assert_eq!((g.weeks, g.days), (14, 2));
    assert_eq!(code(create_pregnancy(&path, &gyn(), pregnancy_input(1, &day(-20)))), "PREGNANCY_ALREADY_ACTIVE");
    // Context: on for the gynec doctor, off for the GP.
    assert!(consult_context(&path, &gyn(), 1).unwrap().enabled);
    assert!(!consult_context(&path, &gp(), 4).unwrap().enabled);
    assert_eq!(consult_context(&path, &gyn(), 1).unwrap().suggested_complaint.as_deref(), Some("ANC visit at 14 weeks"));
}

#[test]
fn anc_is_one_row_per_consult_and_pregnancies_are_never_deleted() {
    let path = setup();
    let p = create_pregnancy(&path, &gyn(), pregnancy_input(1, &day(-100))).unwrap();
    let mut anc = AncInput { weight_kg: Some(58.0), bp_systolic: Some(118), bp_diastolic: Some(76), fetal_heart_rate: Some(148), ..Default::default() };
    record_anc_visit(&path, &gyn(), p.id, 1, anc.clone()).unwrap();
    anc.hemoglobin = Some(11.2);
    let saved = record_anc_visit(&path, &gyn(), p.id, 1, anc.clone()).unwrap();
    assert_eq!((saved.gestation_weeks, saved.values.hemoglobin), (Some(14), Some(11.2)));
    assert_eq!(code(record_anc_visit(&path, &gyn(), p.id, 2, anc.clone())), "VALIDATION_ERROR");
    assert_eq!(code(record_anc_visit(&path, &gp(), p.id, 4, anc)), "GYNEC_SPECIALTY_REQUIRED");
    let conn = db::open(&path).unwrap();
    let rows: i64 = conn.query_row("SELECT COUNT(*) FROM anc_visits", [], |r| r.get(0)).unwrap();
    assert_eq!(rows, 1);
    assert!(conn.execute("DELETE FROM pregnancies WHERE id = ?1", [p.id]).is_err());
}

#[test]
fn signed_ultrasound_is_locked_until_reopened() {
    let path = setup();
    let p = create_pregnancy(&path, &gyn(), pregnancy_input(1, &day(-100))).unwrap();
    let no_pregnancy = UltrasoundInput { pregnancy_id: None, ..dating_scan(p.id) };
    assert_eq!(code(create_ultrasound_report(&path, &gyn(), no_pregnancy)), "PREGNANCY_REQUIRED");
    let report = create_ultrasound_report(&path, &gyn(), dating_scan(p.id)).unwrap();
    assert_eq!(report.values.gestational_age_weeks, Some(14));
    assert_eq!(code(sign_ultrasound_report(&path, &gyn(), report.id)), "ULTRASOUND_INCOMPLETE");
    let filled = UltrasoundInput { findings: Some("Single live fetus".into()), impression: Some("Live IUP ~16 weeks".into()), gestational_age_weeks: Some(16), gestational_age_days: Some(0), ..dating_scan(p.id) };
    update_ultrasound_report(&path, &gyn(), report.id, filled.clone()).unwrap();
    let signed = sign_ultrasound_report(&path, &gyn(), report.id).unwrap();
    assert!(signed.signed_at.is_some());
    // The dating scan corrected the EDD: 16w0d on the scan day.
    assert_eq!(get_active_pregnancy(&path, &gyn(), 1).unwrap().unwrap().edd_by_scan, Some(day(168)));
    assert_eq!(code(update_ultrasound_report(&path, &gyn(), report.id, filled.clone())), "ULTRASOUND_SIGNED");
    let conn = db::open(&path).unwrap();
    assert!(conn.execute("UPDATE ultrasound_reports SET impression = 'x' WHERE id = ?1", [report.id]).is_err());
    assert!(conn.execute("DELETE FROM ultrasound_reports WHERE id = ?1", [report.id]).is_err());
    assert_eq!(code(reopen_ultrasound_report(&path, &gyn(), report.id, "  ")), "VALIDATION_ERROR");
    reopen_ultrasound_report(&path, &gyn(), report.id, "Wrong AFI").unwrap();
    update_ultrasound_report(&path, &gyn(), report.id, filled).unwrap();
    sign_ultrasound_report(&path, &admin(), report.id).unwrap();
    assert_eq!(code(reopen_ultrasound_report(&path, &gyn(), report.id, "again")), "FORBIDDEN");
}

fn tiny_png() -> String {
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, 2, 2);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&[255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 255, 255, 9, 9, 9, 0]).unwrap();
    }
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

#[test]
fn images_are_files_on_disk_and_print_in_the_report() {
    let path = setup();
    let p = create_pregnancy(&path, &gyn(), pregnancy_input(1, &day(-100))).unwrap();
    let report = create_ultrasound_report(&path, &gyn(), dating_scan(p.id)).unwrap();
    let image = || UltrasoundImageInput { mime: "image/png".into(), data: tiny_png() };
    let bad = UltrasoundImageInput { mime: "image/png".into(), data: "aGVsbG8=".into() };
    assert_eq!(code(add_ultrasound_images(&path, &gyn(), report.id, vec![bad])), "VALIDATION_ERROR");
    let saved = add_ultrasound_images(&path, &gyn(), report.id, vec![image(), image()]).unwrap();
    assert_eq!(saved.image_count, 2);
    let stored: String = db::open(&path).unwrap()
        .query_row("SELECT image_paths FROM ultrasound_reports WHERE id = ?1", [report.id], |r| r.get(0)).unwrap();
    assert!(stored.contains("us-images/1/"), "{stored}");
    assert!(path.parent().unwrap().join(&saved.image_paths[0]).exists());
    assert_eq!(code(add_ultrasound_images(&path, &gyn(), report.id, vec![image(), image(), image()])), "TOO_MANY_IMAGES");
    assert_eq!(ultrasound_image(&path, &gyn(), report.id, 1).unwrap().mime, "image/png");
    let pdf = ultrasound_report_bytes(&path, report.id).unwrap();
    crate::reports::pdf::keep_sample("ultrasound_a4", &pdf);
    assert!(pdf.starts_with(b"%PDF"));
}

#[test]
fn delivery_closes_the_pregnancy_and_a_new_one_can_start() {
    let path = setup();
    let p = create_pregnancy(&path, &gyn(), pregnancy_input(1, &day(-270))).unwrap();
    let delivery = DeliveryInput {
        delivery_type: "svd".into(), outcome: "live_birth".into(), baby_weight_grams: Some(3200),
        apgar_1min: Some(9), apgar_5min: Some(10), sex: Some("female".into()), ..Default::default()
    };
    assert_eq!(code(record_delivery(&path, &gyn(), p.id, DeliveryInput { apgar_5min: Some(11), ..delivery.clone() })), "VALIDATION_ERROR");
    let closed = record_delivery(&path, &gyn(), p.id, delivery.clone()).unwrap();
    assert_eq!(closed.status, "delivered");
    assert!(closed.gestation.is_none());
    assert_eq!(code(record_delivery(&path, &gyn(), p.id, delivery)), "PREGNANCY_NOT_ACTIVE");
    let second = create_pregnancy(&path, &gyn(), pregnancy_input(1, &day(-10))).unwrap();
    let close = ClosePregnancyInput { status: "deleted".into(), note: None };
    assert_eq!(code(close_pregnancy(&path, &gyn(), second.id, close)), "VALIDATION_ERROR");
    let record = obstetric_record(&path, &gyn(), 1).unwrap();
    assert_eq!(record.pregnancies.len(), 2);
    assert_eq!(record.pregnancies[1].deliveries.len(), 1);
}

#[test]
fn nurses_read_only_their_ward() {
    let path = setup();
    create_pregnancy(&path, &gyn(), pregnancy_input(1, &day(-100))).unwrap();
    assert!(admission_pregnancy(&path, &nurse(6, 1), 1).unwrap().is_some());
    assert_eq!(code(admission_pregnancy(&path, &nurse(7, 2), 1)), "FORBIDDEN");
    assert_eq!(code(get_active_pregnancy(&path, &nurse(7, 2), 1)), "FORBIDDEN");
    assert_eq!(code(create_pregnancy(&path, &nurse(6, 1), pregnancy_input(2, &day(-50)))), "GYNEC_SPECIALTY_REQUIRED");
}

#[test]
fn drug_advice_matches_brands_generics_and_trimester() {
    let path = setup();
    let check = |name: &str, weeks: Option<i64>| check_drug_pregnancy_safety(&path, name, weeks).unwrap();
    assert_eq!(check("Doxycycline 100mg", Some(14)).severity, "contraindicated");
    assert_eq!(check("Tab. Panadol 500 mg", Some(14)).severity, "safe");
    assert_eq!(check("Brufen 400", Some(12)).severity, "caution");
    assert_eq!(check("Brufen 400", Some(30)).severity, "contraindicated");
    assert_eq!(check("ibuprofen syrup", None).matched.as_deref(), Some("Brufen"));
    assert_eq!(check("Warfarin 5mg", None).category.as_deref(), Some("X"));
    assert_eq!(check("Xyzzy", None).severity, "unknown");

    let p = create_pregnancy(&path, &gyn(), pregnancy_input(1, &day(-100))).unwrap();
    let conn = db::open(&path).unwrap();
    let names = vec!["Doxycycline 100mg".to_owned(), "Panadol 500mg".to_owned()];
    let ob = prescription::for_prescription(&conn, Some(1), 1, &names, Some("2026-12-30")).unwrap().unwrap();
    assert_eq!(ob.obstetric_code, "G2 P1 A0 L1");
    assert_eq!(ob.pregnancy_cautions.len(), 1);
    assert!(ob.pregnancy_cautions[0].contains("CONTRAINDICATED"));
    assert_eq!(ob.next_anc_on.as_deref(), Some("2026-12-30"));
    assert!(prescription::for_prescription(&conn, Some(2), 2, &names, None).unwrap().is_none());
    let _ = p;
}
