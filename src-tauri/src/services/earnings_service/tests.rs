use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::models::earnings::{SaveDoctorCompensation, SaveStaffCompensation};
use crate::models::user::{Role, SessionUser};

/// Dr Imad (id 1) and Dr Azhar (id 2), lab tech Hassan (staff 5), accountant
/// Bilal (staff 6). Yesterday and today each have one shift.
fn setup() -> (PathBuf, String) {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-earnings-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    let day = today();
    let conn = db::open(&path).expect("open");
    conn.execute_batch(&format!(
        "INSERT INTO doctors (id, name) VALUES (1, 'Dr Imad'), (2, 'Dr Azhar');
         INSERT INTO staff (id, name, role, monthly_salary_paise) VALUES
           (5, 'Hassan', 'technician', 4000000), (6, 'Bilal', 'other', 5000000);
         INSERT INTO shifts (id, shift_type, business_date, opened_by) VALUES
           (1, 'morning', '2020-01-01', 'desk'), (2, 'morning', '{day}', 'desk');
         INSERT INTO visits (id, shift_id, doctor_id, patient_name, visit_type) VALUES
           (10, 1, 1, 'Old Patient', 'opd'),
           (11, 2, 1, 'Sara', 'opd'), (12, 2, 1, 'Home Patient', 'opd'), (13, 2, 2, 'Omar', 'opd');
         UPDATE visits SET visit_type = 'home_visit' WHERE id = 12;
         INSERT INTO visit_charges (id, visit_id, category, description, amount_paise, voided_at) VALUES
           (1, 10, 'doctor_fee', 'old fee', 50000, NULL),
           (2, 11, 'doctor_fee', 'Consultation', 50000, NULL),
           (3, 11, 'lab', 'CBC', 120000, NULL),
           (4, 11, 'lab', 'voided test', 99900, datetime('now')),
           (5, 12, 'doctor_fee', 'Home visit', 200000, NULL),
           (6, 13, 'doctor_fee', 'Consultation', 80000, NULL);
         INSERT INTO payments (id, charge_id, shift_id, amount_paise, method) VALUES
           (1, 2, 2, 50000, 'cash'), (2, 3, 2, 120000, 'cash');
         INSERT INTO payments (charge_id, shift_id, amount_paise, method, reversal_of_payment_id)
           VALUES (3, 2, -120000, 'cash', 2);"
    ))
    .expect("seed");
    // Shares configured today: they must not reach back to the 2020 visit.
    save_doctor_compensation(&path, 1, SaveDoctorCompensation {
        base_salary_paise: 8_000_000, share_enabled: true, consultation_share_percent: 30.0,
        lab_share_percent: 10.0, home_visit_share_percent: 40.0, home_visit_enabled: true,
    }, "admin").expect("imad");
    save_doctor_compensation(&path, 2, SaveDoctorCompensation {
        base_salary_paise: 15_000_000, share_enabled: false, consultation_share_percent: 0.0,
        lab_share_percent: 0.0, home_visit_share_percent: 0.0, home_visit_enabled: false,
    }, "admin").expect("azhar");
    save_staff_compensation(&path, 5, SaveStaffCompensation { share_enabled: true, lab_share_percent: 5.0 }, "admin")
        .expect("hassan");
    (path, day)
}

fn row<'a>(day: &'a DayEarnings, name: &str) -> &'a EarningsRow {
    day.rows.iter().find(|r| r.name == name).expect(name)
}

#[test]
fn day_view_matches_the_handover_checklist() {
    let (path, day) = setup();
    let earnings = all_for_date(&path, Some(&day)).expect("day");
    let imad = row(&earnings, "Dr Imad");
    assert_eq!((imad.consultation_billed_paise, imad.consultation_share_paise), (50_000, 15_000));
    assert_eq!((imad.lab_billed_paise, imad.lab_share_paise), (120_000, 12_000));
    assert_eq!((imad.home_visit_billed_paise, imad.home_visit_share_paise), (200_000, 80_000));
    assert_eq!(imad.total_share_paise, 107_000);
    // The reversal nets the lab payment out; the share still accrues on billing.
    assert_eq!((imad.consultation_collected_paise, imad.lab_collected_paise), (50_000, 0));
    let azhar = row(&earnings, "Dr Azhar");
    assert!(!azhar.share_enabled);
    assert_eq!((azhar.total_share_paise, azhar.base_salary_monthly_paise), (0, 15_000_000));
    let hassan = row(&earnings, "Hassan");
    assert_eq!((hassan.lab_billed_paise, hassan.lab_share_paise), (120_000, 6_000));
    assert!(earnings.rows.iter().all(|r| r.name != "Bilal"));
    assert_eq!(earnings.total_share_paise, 113_000);
}

#[test]
fn shares_are_never_retroactive() {
    let (path, _) = setup();
    let old = all_for_date(&path, Some("2020-01-01")).expect("old day");
    let imad = row(&old, "Dr Imad");
    assert_eq!((imad.consultation_billed_paise, imad.total_share_paise), (50_000, 0));
}

#[test]
fn my_earnings_hide_lab_revenue_from_staff_and_the_card_from_base_only() {
    let (path, day) = setup();
    let mut doctor = SessionUser::test(Role::Doctor, Some(1));
    let mine = my_earnings(&path, &doctor, None, None).expect("imad");
    assert!(mine.show && mine.kind == "doctor");
    assert_eq!((mine.total_share_paise, mine.base_salary_monthly_paise), (107_000, 8_000_000));
    doctor.doctor_id = Some(2);
    assert!(!my_earnings(&path, &doctor, None, None).expect("azhar").show);

    let mut lab = SessionUser::test(Role::Lab, None);
    lab.staff_id = Some(5);
    let mine = my_earnings(&path, &lab, Some(&day), Some(&day)).expect("hassan");
    assert!(mine.show && mine.days[0].revenue_hidden);
    assert_eq!((mine.days[0].lab_billed_paise, mine.total_share_paise), (0, 6_000));
    let visits = my_visits(&path, &lab, &day).expect("visits");
    assert_eq!((visits.len(), visits[0].lab_paise, visits[0].share_paise), (1, 0, 6_000));
}

#[test]
fn config_is_validated() {
    let (path, _) = setup();
    let too_high = SaveStaffCompensation { share_enabled: true, lab_share_percent: 100.5 };
    assert!(save_staff_compensation(&path, 5, too_high, "admin").is_err());
    let zero = SaveStaffCompensation { share_enabled: true, lab_share_percent: 0.0 };
    assert!(matches!(save_staff_compensation(&path, 5, zero, "admin"),
        Err(AppError::Domain { code: "SHARE_REQUIRED", .. })));
    let salaried = SaveStaffCompensation { share_enabled: true, lab_share_percent: 5.0 };
    assert!(matches!(save_staff_compensation(&path, 6, salaried, "admin"),
        Err(AppError::Domain { code: "SHARE_NOT_ALLOWED", .. })));
    assert!(range(Some("2026-12-10"), Some("2026-12-01")).is_err());
}
