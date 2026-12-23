//! End-to-end rules on a real migrated database: receive → request → match →
//! verify → issue → transfuse, and every refusal the safety rules demand.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::Duration;

use super::*;
use crate::db;
use crate::models::bloodbank::{
    CreateRequestInput, EndTransfusionInput, MatchUnit, MatchUnitsInput, ReceiveUnit, ReceiveUnitsInput,
    TransfusionFilter, TransfusionVitals, UnitFilter,
};
use crate::models::user::Role;
use crate::services::events::EventBus;

fn setup() -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-bloodbank-test-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    db::open(&path)
        .expect("open")
        .execute_batch(
            "INSERT INTO wards (id, name, ward_type) VALUES (1, 'General', 'general'), (2, 'ICU', 'icu');
             INSERT INTO beds (id, ward_id, bed_number, status) VALUES (1, 1, 'G-1', 'occupied');
             INSERT INTO patients (id, name, blood_group, cnic) VALUES (1, 'A Pos Patient', 'A+', '12345-1234567-1'),
               (2, 'O Neg Patient', 'O-', NULL), (3, 'Ungrouped', NULL, NULL);
             INSERT INTO doctors (id, name) VALUES (1, 'Dr Ayesha');
             INSERT INTO shifts (id, shift_type, business_date) VALUES (1, 'morning', '2026-12-01');
             INSERT INTO visits (id, shift_id, patient_name, patient_id, doctor_id) VALUES
               (1, 1, 'A Pos Patient', 1, 1), (2, 1, 'O Neg Patient', 2, 1), (3, 1, 'Ungrouped', 3, 1);
             INSERT INTO admissions (id, patient_id, bed_id, doctor_id, visit_id, daily_rate_paise) VALUES (1, 1, 1, 1, 1, 0);
             INSERT INTO staff (id, name, role, assigned_ward_id) VALUES (1, 'Nurse Sana', 'nurse', 1), (2, 'Nurse ICU', 'nurse', 2);
             INSERT INTO users (id, username, display_name, password_hash, role, staff_id, doctor_id) VALUES
               (1, 'admin', 'Admin', 'x', 'admin', NULL, NULL),
               (2, 'tech', 'Lab Tech', 'x', 'lab', NULL, NULL),
               (3, 'senior', 'Senior Tech', 'x', 'lab', NULL, NULL),
               (4, 'doc', 'Dr Ayesha', 'x', 'doctor', NULL, 1),
               (5, 'sana', 'Nurse Sana', 'x', 'nurse', 1, NULL),
               (6, 'icu', 'Nurse ICU', 'x', 'nurse', 2, NULL);",
        )
        .expect("seed");
    path
}

fn tech() -> SessionUser { SessionUser::test_as(2, "tech", "Lab Tech", Role::Lab, None) }
fn senior() -> SessionUser { SessionUser::test_as(3, "senior", "Senior Tech", Role::Lab, None) }
fn doctor() -> SessionUser { SessionUser::test_as(4, "doc", "Dr Ayesha", Role::Doctor, Some(1)) }
fn nurse(id: i64, staff: i64) -> SessionUser {
    let mut user = SessionUser::test_as(id, "nurse", "Nurse", Role::Nurse, None);
    user.staff_id = Some(staff);
    user
}

fn code<T: std::fmt::Debug>(result: Result<T, AppError>) -> String {
    result.unwrap_err().code().to_owned()
}

fn unit(bag: &str, group: &str, component: &str, days_ago: i64) -> ReceiveUnit {
    ReceiveUnit {
        bag_number: bag.into(),
        blood_group: group.into(),
        component: component.into(),
        collected_on: iso(today() - Duration::days(days_ago)),
        expiry_on: None,
        cost_paise: Some(150_000),
        notes: None,
    }
}

fn receive(path: &Path, units: Vec<ReceiveUnit>) -> Vec<i64> {
    receive_units(path, &tech(), ReceiveUnitsInput { source_blood_bank: Some("Indus".into()), source_ref: None, units })
        .expect("receive")
        .into_iter()
        .map(|unit| unit.id)
        .collect()
}

fn request(path: &Path, visit_id: i64, component: &str, units: i64) -> i64 {
    create_request(path, &EventBus::new(), &doctor(), CreateRequestInput {
        visit_id, component: component.into(), units_requested: units, urgency: Some("urgent".into()),
        indication: Some("anemia".into()), notes: None,
    })
    .expect("request")
    .id
}

fn pick(ids: &[i64]) -> Vec<MatchUnit> {
    ids.iter().map(|id| MatchUnit { unit_id: *id, result: None, notes: None }).collect()
}

fn matching(request_id: i64, ids: &[i64]) -> MatchUnitsInput {
    MatchUnitsInput { request_id, units: pick(ids), method: None, patient_blood_group: None }
}

fn vitals() -> TransfusionVitals {
    TransfusionVitals { temp: Some(37.0), bp: Some("120/80".into()), pulse: Some(80), spo2: Some(98) }
}

/// A clean donor screening: every marker non-reactive/negative.
fn screen_clean(path: &Path, unit_id: i64) {
    screening::save_donor_screening(path, &tech(), crate::models::bloodbank::SaveDonorScreeningInput {
        blood_unit_id: unit_id,
        hb: Some(13.5),
        hb_method: Some("HemoCue".into()),
        hbsag: Some("non_reactive".into()),
        anti_hcv: Some("non_reactive".into()),
        hiv: Some("non_reactive".into()),
        typhidot: Some("non_reactive".into()),
        vdrl: Some("non_reactive".into()),
        mp: Some("negative".into()),
        notes: None,
    })
    .expect("screen");
}

#[test]
fn full_flow_for_an_a_positive_patient() {
    let path = setup();
    let ids = receive(&path, vec![
        unit("A1", "A+", "prbc", 3), unit("A2", "A+", "prbc", 10), unit("ON1", "O-", "prbc", 1), unit("B1", "B+", "prbc", 2),
    ]);
    let (a1, a2, o_neg, b_pos) = (ids[0], ids[1], ids[2], ids[3]);
    let request_id = request(&path, 1, "prbc", 2);

    // Candidates: the matrix decides, B+ is listed but refused.
    let candidates = match_candidates(&path, &tech(), request_id, None).expect("candidates");
    let compatible: Vec<_> = candidates.candidates.iter().filter(|c| c.compatible).map(|c| c.unit.bag_number.clone()).collect();
    assert_eq!(compatible.len(), 3);
    assert!(!compatible.contains(&"B1".to_string()));
    assert!(candidates.candidates.iter().all(|c| c.unit.cost_paise.is_none()), "lab never sees cost");

    // B+ is blocked server-side, and nothing else from the batch is saved.
    let refused = match_units(&path, &tech(), matching(request_id, &[o_neg, b_pos])).unwrap_err();
    assert_eq!(refused.code(), "CROSSMATCH_REFUSED");
    assert!(refused.to_string().contains("Bag B1") && refused.to_string().contains("Incompatible"));
    assert!(request_cross_matches(&path, request_id).unwrap().is_empty());

    // O- (universal donor) and A+ are fine.
    let rows = match_units(&path, &tech(), matching(request_id, &[o_neg, a1])).expect("match");
    assert_eq!(rows.len(), 2);
    assert_eq!(list_requests(&path, None).unwrap()[0].status, "matched");
    assert_eq!(code(match_units(&path, &tech(), matching(request_id, &[a2]))), "TOO_MANY_UNITS");

    // Issue needs the second verification by a different user; both units
    // must also be screened first (SAMPLE_NOT_SCREENED guard).
    screen_clean(&path, o_neg);
    screen_clean(&path, a1);
    assert_eq!(code(issue_units(&path, &tech(), request_id, &[o_neg])), "ISSUE_REFUSED");
    assert_eq!(code(verify_crossmatch(&path, &tech(), rows[0].id)), "SAME_USER");
    for row in &rows {
        verify_crossmatch(&path, &senior(), row.id).expect("verify");
    }
    issue_units(&path, &tech(), request_id, &[o_neg, a1]).expect("issue");
    assert_eq!(list_requests(&path, None).unwrap()[0].status, "issued");
    assert!(crossmatch_report_bytes(&path, request_id).expect("report").starts_with(b"%PDF"));
    assert!(issue_slip_bytes(&path, request_id).expect("slip").starts_with(b"%PDF"));
    crate::reports::pdf::keep_sample("cross_match_a4", &crossmatch_report_bytes(&path, request_id).expect("report"));
    crate::reports::pdf::keep_sample("blood_issue_80mm", &issue_slip_bytes(&path, request_id).expect("slip"));
    assert!(String::from_utf8_lossy(&print::issue_slip_escpos(&path, request_id).expect("escpos")).contains("4 hours"));

    // A nurse of another ward is refused; the ward nurse transfuses.
    assert_eq!(code(start_transfusion(&path, &nurse(6, 2), rows[0].id, vitals())), "FORBIDDEN");
    let ward = admission_blood(&path, &nurse(5, 1), 1).expect("ward tab");
    assert_eq!(ward.ready.len(), 2);
    let first = start_transfusion(&path, &nurse(5, 1), rows[0].id, vitals()).expect("start");
    assert_eq!(code(start_transfusion(&path, &nurse(5, 1), rows[0].id, vitals())), "ALREADY_STARTED");
    let ended = end_transfusion(&path, &EventBus::new(), &nurse(5, 1), first.id, EndTransfusionInput {
        post_vitals: vitals(), reaction: None, reaction_details: None, notes: None,
    }).expect("end");
    assert!(ended.reaction.is_none() && ended.ended_at.is_some());
    assert_eq!(list_requests(&path, None).unwrap()[0].status, "partially_transfused");

    // Second unit: a mild febrile reaction needs details and an admin review.
    let second = start_transfusion(&path, &nurse(5, 1), rows[1].id, vitals()).expect("start 2");
    let mut end = EndTransfusionInput { post_vitals: vitals(), reaction: Some("mild_febrile".into()), reaction_details: None, notes: None };
    assert_eq!(code(end_transfusion(&path, &EventBus::new(), &nurse(5, 1), second.id, end.clone())), "VALIDATION_ERROR");
    end.reaction_details = Some("Temp 38.4, chills".into());
    end_transfusion(&path, &EventBus::new(), &nurse(5, 1), second.id, end).expect("end 2");
    assert_eq!(list_requests(&path, None).unwrap()[0].status, "transfused");
    let pending = list_transfusions(&path, TransfusionFilter { reaction_only: Some(true), unreviewed_only: Some(true), ..Default::default() }).unwrap();
    assert_eq!(pending.len(), 1);
    let admin = SessionUser::test(Role::Admin, None);
    review_reaction(&path, &admin, second.id, Some("Paracetamol given")).expect("review");
    assert_eq!(code(review_reaction(&path, &admin, second.id, None)), "ALREADY_REVIEWED");
    assert!(transfusion_record_bytes(&path, second.id).expect("record").starts_with(b"%PDF"));
    crate::reports::pdf::keep_sample("transfusion_record_a4", &transfusion_record_bytes(&path, second.id).expect("record"));

    // The notifications reached the doctor (ringing) and the admin (review).
    let kinds: Vec<(i64, String)> = db::open(&path).unwrap()
        .prepare("SELECT user_id, kind FROM notification_queue ORDER BY id").unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?))).unwrap().map(Result::unwrap).collect();
    assert!(kinds.contains(&(4, "staff_call_urgent".into())));
    assert!(kinds.contains(&(1, "transfusion_reaction".into())));
    std::fs::remove_file(path).ok();
}

#[test]
fn donor_screening_guards_issue_and_the_report_shows_hb_and_screening() {
    let path = setup();
    let ids = receive(&path, vec![unit("SCR1", "A+", "prbc", 2)]);
    let request_id = request(&path, 1, "prbc", 1);
    let rows = match_units(&path, &tech(), matching(request_id, &[ids[0]])).expect("match");
    verify_crossmatch(&path, &senior(), rows[0].id).expect("verify");

    // Unscreened: issue is refused with the dedicated code, not ISSUE_REFUSED.
    assert_eq!(code(issue_units(&path, &tech(), request_id, &[ids[0]])), "SAMPLE_NOT_SCREENED");

    // Patient 1 has no lab HGB result: the snapshot falls back to "missing".
    let before = request_cross_matches(&path, request_id).unwrap();
    assert_eq!(before[0].patient_hb_source.as_deref(), Some("missing"));
    assert!(before[0].patient_hb.is_none());

    // A reactive screening still blocks issue, with its own code.
    screening::save_donor_screening(&path, &tech(), crate::models::bloodbank::SaveDonorScreeningInput {
        blood_unit_id: ids[0], hb: Some(14.0), hb_method: Some("HemoCue".into()),
        hbsag: Some("reactive".into()), anti_hcv: Some("non_reactive".into()), hiv: Some("non_reactive".into()),
        typhidot: Some("non_reactive".into()), vdrl: Some("non_reactive".into()), mp: Some("negative".into()), notes: None,
    }).expect("screen reactive");
    assert_eq!(code(issue_units(&path, &tech(), request_id, &[ids[0]])), "BLOOD_UNIT_REACTIVE");
    let reactive_text = print::crossmatch_report_text(&path, request_id).unwrap().join(" ");
    assert!(reactive_text.to_uppercase().contains("REACTIVE"), "{reactive_text}");
    assert!(reactive_text.to_uppercase().contains("DO NOT TRANSFUSE"), "{reactive_text}");

    // Manual HB entry fills the gap the lab-result lookup left.
    set_patient_hb(&path, &tech(), request_id, 10.5).expect("manual hb");
    let after = request_cross_matches(&path, request_id).unwrap();
    assert_eq!(after[0].patient_hb_source.as_deref(), Some("manual"));
    assert_eq!(after[0].patient_hb, Some(10.5));

    // Clean screening clears the unit and the report shows every field.
    screen_clean(&path, ids[0]);
    issue_units(&path, &tech(), request_id, &[ids[0]]).expect("issue after clean screening");
    let clear_text = print::crossmatch_report_text(&path, request_id).unwrap().join(" ");
    assert!(clear_text.contains("10.5"), "{clear_text}"); // patient HGB
    assert!(clear_text.contains("13.5"), "{clear_text}"); // donor HGB
    assert!(clear_text.to_uppercase().contains("SCREENING CLEAR"), "{clear_text}");
    assert!(clear_text.contains("entered manually"), "{clear_text}");
    std::fs::remove_file(path).ok();
}

#[test]
fn a_unit_with_no_screening_row_still_prints_a_report_with_a_placeholder() {
    let path = setup();
    let ids = receive(&path, vec![unit("NOSCR", "A+", "prbc", 2)]);
    let request_id = request(&path, 1, "prbc", 1);
    match_units(&path, &tech(), matching(request_id, &[ids[0]])).expect("match");
    // Never screened, never issued: the report must not error (DO-NOT list).
    let text = print::crossmatch_report_text(&path, request_id).unwrap().join(" ");
    assert!(text.contains("Screening not recorded"), "{text}");
    assert!(!text.to_uppercase().contains("SCREENING CLEAR"));
    std::fs::remove_file(path).ok();
}

#[test]
fn expired_units_are_excluded_and_blocked_everywhere() {
    let path = setup();
    let ids = receive(&path, vec![unit("OLD", "A+", "prbc", 30), unit("NEW", "A+", "prbc", 1)]);
    // Back-date the first unit past its expiry, as if days went by.
    db::open(&path).unwrap()
        .execute("UPDATE blood_units SET expiry_on = ?2 WHERE id = ?1", rusqlite::params![ids[0], iso(today() - Duration::days(1))])
        .unwrap();
    let request_id = request(&path, 1, "prbc", 1);
    let candidates = match_candidates(&path, &tech(), request_id, None).unwrap();
    assert!(candidates.candidates.iter().all(|c| c.unit.bag_number != "OLD"));
    let refused = match_units(&path, &tech(), matching(request_id, &[ids[0]])).unwrap_err();
    assert!(refused.to_string().contains("EXPIRED"));

    // Issue the good unit, then let it expire before the bedside start.
    let rows = match_units(&path, &tech(), matching(request_id, &[ids[1]])).unwrap();
    verify_crossmatch(&path, &senior(), rows[0].id).unwrap();
    screen_clean(&path, ids[1]);
    issue_units(&path, &tech(), request_id, &[ids[1]]).unwrap();
    db::open(&path).unwrap()
        .execute("UPDATE blood_units SET expiry_on = ?2 WHERE id = ?1", rusqlite::params![ids[1], iso(today() - Duration::days(1))])
        .unwrap();
    assert_eq!(code(start_transfusion(&path, &nurse(5, 1), rows[0].id, vitals())), "UNIT_EXPIRED");

    // The worker marks the shelf unit expired; the issued one is left for the ward to discard.
    assert_eq!(expire_stale_units(&path).unwrap(), 1);
    let expired = list_units(&path, &tech(), UnitFilter { status: Some("expired".into()), ..Default::default() }).unwrap();
    assert_eq!(expired.len(), 1);
    assert!(expired[0].days_to_expiry < 0);
    std::fs::remove_file(path).ok();
}

#[test]
fn plasma_follows_reverse_abo_and_o_negative_red_cells_are_strict() {
    let path = setup();
    let ids = receive(&path, vec![unit("FAB", "AB+", "ffp", 5), unit("FO", "O+", "ffp", 5), unit("RA", "A-", "prbc", 2)]);
    let ffp_a = request(&path, 1, "ffp", 1);
    assert_eq!(code(match_units(&path, &tech(), matching(ffp_a, &[ids[1]]))), "CROSSMATCH_REFUSED");
    match_units(&path, &tech(), matching(ffp_a, &[ids[0]])).expect("AB plasma for A+");

    let prbc_o = request(&path, 2, "prbc", 1);
    assert_eq!(code(match_units(&path, &tech(), matching(prbc_o, &[ids[2]]))), "CROSSMATCH_REFUSED");
    // Wrong component for the request is refused too.
    assert_eq!(code(match_units(&path, &tech(), matching(prbc_o, &[ids[1]]))), "CROSSMATCH_REFUSED");
    std::fs::remove_file(path).ok();
}

#[test]
fn grouping_cancel_and_result_locks() {
    let path = setup();
    let ids = receive(&path, vec![unit("X1", "O+", "prbc", 2)]);
    let request_id = request(&path, 3, "prbc", 1);
    // No group on record: the bench must give one, and it is stored.
    assert_eq!(code(match_units(&path, &tech(), matching(request_id, &ids))), "PATIENT_BLOOD_GROUP_MISSING");
    let mut input = matching(request_id, &ids);
    input.patient_blood_group = Some("B+".into());
    let rows = match_units(&path, &tech(), input).expect("match with grouping");
    let group: Option<String> = db::open(&path).unwrap().query_row("SELECT blood_group FROM patients WHERE id = 3", [], |r| r.get(0)).unwrap();
    assert_eq!(group.as_deref(), Some("B+"));

    // A recorded result can never be edited.
    let locked = db::open(&path).unwrap().execute("UPDATE cross_matches SET compatibility = 'incompatible' WHERE id = ?1", [rows[0].id]);
    assert!(locked.is_err());

    // Cancel releases the unit back to stock.
    assert_eq!(code(cancel_request(&path, &tech(), request_id, " ")), "VALIDATION_ERROR");
    let cancelled = cancel_request(&path, &tech(), request_id, "Surgery postponed").expect("cancel");
    assert_eq!(cancelled.status, "cancelled");
    assert_eq!(list_units(&path, &tech(), UnitFilter::default()).unwrap()[0].status, "available");
    assert_eq!(code(match_units(&path, &tech(), matching(request_id, &ids))), "REQUEST_CLOSED");

    // Settings off: writes refused.
    db::open(&path).unwrap().execute("UPDATE settings SET value = 'false' WHERE key = 'bloodbank.enabled'", []).unwrap();
    assert_eq!(code(receive_units(&path, &tech(), ReceiveUnitsInput { source_blood_bank: None, source_ref: None,
        units: vec![unit("Z", "A+", "prbc", 1)] })), "BLOODBANK_DISABLED");
    std::fs::remove_file(path).ok();
}

#[test]
fn receiving_validates_bags_dates_and_shelf_life() {
    let path = setup();
    receive(&path, vec![unit("DUP", "A+", "prbc", 1)]);
    let input = |unit| ReceiveUnitsInput { source_blood_bank: None, source_ref: None, units: vec![unit] };
    assert_eq!(code(receive_units(&path, &tech(), input(unit("dup", "A+", "prbc", 1)))), "BAG_EXISTS");
    assert_eq!(code(receive_units(&path, &tech(), input(unit("G", "A", "prbc", 1)))), "INVALID_BLOOD_GROUP");
    assert_eq!(code(receive_units(&path, &tech(), input(unit("P", "A+", "platelets", 6)))), "UNIT_EXPIRED");
    let mut long = unit("L", "A+", "whole", 1);
    long.expiry_on = Some(iso(today() + Duration::days(60)));
    assert_eq!(code(receive_units(&path, &tech(), input(long))), "VALIDATION_ERROR");
    let received = receive_units(&path, &SessionUser::test(Role::Admin, None), input(unit("W", "A+", "whole", 0))).unwrap();
    assert_eq!(received[0].expiry_on, iso(today() + Duration::days(35)));
    assert_eq!(received[0].cost_paise, Some(150_000), "admin (finance) sees cost");
    std::fs::remove_file(path).ok();
}
