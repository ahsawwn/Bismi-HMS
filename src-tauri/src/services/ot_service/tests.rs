//! OT rules on a real migrated database: booking, overlap, the checklist gates,
//! signature lock, cancel/postpone money handling and nurse scope.

use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::Duration;

use super::*;
use crate::db;
use crate::models::ot::{
    ChecklistPhaseInput, ConsumableInput, OperativeNotesInput, PostOpRoundInput, RoundVitals, ScheduleSurgeryInput,
    SurgeryBloodInput, SurgeryPlan,
};
use crate::services::events::EventBus;

fn setup() -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let path = std::env::temp_dir().join(format!("bismi-ot-test-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    db::open(&path)
        .expect("open")
        .execute_batch(
            "INSERT INTO wards (id, name, ward_type) VALUES (1, 'Surgical', 'general'), (2, 'ICU', 'icu');
             INSERT INTO beds (id, ward_id, bed_number, status) VALUES (1, 1, 'S-1', 'occupied');
             INSERT INTO patients (id, name, blood_group) VALUES (1, 'Admitted Patient', 'A+'), (2, 'Day Case', 'O+');
             INSERT INTO doctors (id, name, active) VALUES (1, 'Ahmed', 1), (2, 'Fatima', 1), (3, 'Retired', 0);
             INSERT INTO shifts (id, shift_type, business_date) VALUES (1, 'morning', '2026-12-01');
             INSERT INTO visits (id, shift_id, patient_name, patient_id, doctor_id) VALUES
               (1, 1, 'Admitted Patient', 1, 1), (2, 1, 'Day Case', 2, 1);
             INSERT INTO admissions (id, patient_id, bed_id, doctor_id, visit_id, daily_rate_paise) VALUES (1, 1, 1, 1, 1, 0);
             INSERT INTO staff (id, name, role, assigned_ward_id) VALUES (1, 'Nurse Sana', 'nurse', 1), (2, 'Nurse ICU', 'nurse', 2);
             INSERT INTO ot_rooms (id, name, room_type) VALUES (1, 'OT-1', 'major'), (2, 'Minor OT', 'minor');
             INSERT INTO users (id, username, display_name, password_hash, role, staff_id, doctor_id) VALUES
               (1, 'admin', 'Admin', 'x', 'admin', NULL, NULL),
               (2, 'desk', 'Reception', 'x', 'reception', NULL, NULL),
               (4, 'ahmed', 'Dr Ahmed', 'x', 'doctor', NULL, 1),
               (5, 'fatima', 'Dr Fatima', 'x', 'doctor', NULL, 2),
               (6, 'sana', 'Nurse Sana', 'x', 'nurse', 1, NULL),
               (7, 'icu', 'Nurse ICU', 'x', 'nurse', 2, NULL);",
        )
        .expect("seed");
    path
}

fn desk() -> SessionUser { SessionUser::test_as(2, "desk", "Reception", Role::Reception, None) }
fn surgeon() -> SessionUser { SessionUser::test_as(4, "ahmed", "Dr Ahmed", Role::Doctor, Some(1)) }
fn anesthetist() -> SessionUser { SessionUser::test_as(5, "fatima", "Dr Fatima", Role::Doctor, Some(2)) }
fn admin() -> SessionUser { SessionUser::test_as(1, "admin", "Admin", Role::Admin, None) }
fn nurse(id: i64, staff: i64) -> SessionUser {
    let mut user = SessionUser::test_as(id, "nurse", "Nurse", Role::Nurse, None);
    user.staff_id = Some(staff);
    user
}

fn code<T: std::fmt::Debug>(result: Result<T, AppError>) -> String {
    result.unwrap_err().code().to_owned()
}

fn tomorrow() -> String {
    (today() + Duration::days(1)).format("%Y-%m-%d").to_string()
}

fn plan(room: i64, date: &str, start: &str, minutes: i64) -> SurgeryPlan {
    SurgeryPlan {
        ot_room_id: room,
        scheduled_date: date.into(),
        scheduled_start: start.into(),
        scheduled_duration_minutes: Some(minutes),
        primary_surgeon_id: 1,
        assistant_surgeon_id: None,
        anesthetist_id: Some(2),
        scrub_nurse_id: Some(1),
        circulating_nurse_id: None,
        procedure_name: "Appendectomy".into(),
        diagnosis: Some("Acute appendicitis".into()),
        anesthesia_type: Some("general".into()),
        pre_op_notes: None,
        fitness_status: Some("fit".into()),
        consent_confirmed: true,
        notes: None,
    }
}

fn booking(visit_id: i64, plan: SurgeryPlan) -> ScheduleSurgeryInput {
    ScheduleSurgeryInput {
        visit_id,
        admission_id: None,
        plan,
        ot_charge_paise: Some(500_000),
        surgery_charge_paise: Some(3_000_000),
        anesthesia_charge_paise: Some(800_000),
        blood: None,
    }
}

fn all_ticks(phase: &str) -> ChecklistPhaseInput {
    let items = crate::db::repositories::ot_checklist_repo::items(phase)
        .unwrap()
        .iter()
        .map(|item| ((*item).to_owned(), true))
        .collect();
    ChecklistPhaseInput { items, complete: true, override_reason: None, notes: None }
}

fn notes() -> OperativeNotesInput {
    OperativeNotesInput {
        intra_op_findings: Some("Inflamed appendix".into()),
        procedure_performed: Some("Open appendectomy".into()),
        complications: None,
        estimated_blood_loss_ml: Some(50),
        post_op_plan: Some("IV antibiotics".into()),
        post_op_diet: Some("NPO 6h then liquids".into()),
        post_op_mobility: None,
        post_op_drains: None,
        post_op_follow_up: Some("Review in 7 days".into()),
    }
}

fn round() -> PostOpRoundInput {
    PostOpRoundInput {
        vitals: Some(RoundVitals { temp: Some(37.2), bp: Some("120/80".into()), pulse: Some(84), spo2: Some(98), pain_score: Some(3) }),
        wound_status: Some("clean".into()),
        drain_output_ml: None,
        urine_output_ml: Some(300),
        pain_management: None,
        notes: Some("Comfortable".into()),
    }
}

fn charge_count(path: &std::path::Path, visit: i64, live: bool) -> i64 {
    let sql = if live {
        "SELECT COUNT(*) FROM visit_charges WHERE visit_id = ?1 AND voided_at IS NULL"
    } else {
        "SELECT COUNT(*) FROM visit_charges WHERE visit_id = ?1 AND voided_at IS NOT NULL"
    };
    db::open(path).unwrap().query_row(sql, [visit], |row| row.get(0)).unwrap()
}

#[test]
fn full_surgery_flow_with_checklist_gates_and_signature_lock() {
    let path = setup();
    let events = EventBus::new();
    let mut input = booking(1, plan(1, &tomorrow(), "09:00", 60));
    input.blood = Some(SurgeryBloodInput { component: "prbc".into(), units: 2, urgency: None });
    let detail = schedule_surgery(&path, &events, &desk(), input).expect("schedule");
    let id = detail.surgery.id;
    assert_eq!(detail.surgery.admission_id, Some(1), "the current admission is linked");
    assert_eq!(detail.surgery.status, "scheduled");
    let charges = detail.charges.expect("desk sees charges");
    let mut categories: Vec<&str> = charges.iter().map(|c| c.category.as_str()).collect();
    categories.sort_unstable();
    assert_eq!(categories, ["anesthesia", "ot_charges", "surgery"]);
    assert_eq!(detail.blood_requests.len(), 1);
    assert_eq!(detail.blood_requests[0].status, "pending");

    // Doctors never see money.
    let seen = get_surgery(&path, &surgeon(), id).expect("surgeon reads");
    assert!(seen.charges.is_none() && seen.surgery.surgery_charge_paise.is_none());

    // Start is refused without sign-in and time-out.
    assert_eq!(code(start_surgery(&path, &surgeon(), id)), "CHECKLIST_INCOMPLETE");
    let mut partial = all_ticks("signin");
    partial.items.insert("consent_signed".into(), false);
    assert_eq!(code(update_checklist(&path, &nurse(6, 1), id, "signin", partial)), "CHECKLIST_INCOMPLETE");
    assert_eq!(code(update_checklist(&path, &surgeon(), id, "timeout", all_ticks("timeout"))), "CHECKLIST_ORDER");
    let after_signin = update_checklist(&path, &nurse(6, 1), id, "signin", all_ticks("signin")).expect("signin");
    assert_eq!(after_signin.surgery.status, "pre_op");
    assert!(after_signin.checklist.signin_completed_at.is_some());
    assert_eq!(code(update_checklist(&path, &surgeon(), id, "signin", all_ticks("signin"))), "PHASE_COMPLETED");
    assert_eq!(code(start_surgery(&path, &surgeon(), id)), "CHECKLIST_INCOMPLETE");
    update_checklist(&path, &surgeon(), id, "timeout", all_ticks("timeout")).expect("timeout");
    let started = start_surgery(&path, &surgeon(), id).expect("start");
    assert_eq!(started.surgery.status, "in_progress");
    assert!(started.surgery.started_at.is_some());

    // Complete is refused without sign-out.
    assert_eq!(code(complete_surgery(&path, &events, &surgeon(), id, notes())), "CHECKLIST_INCOMPLETE");
    update_checklist(&path, &nurse(6, 1), id, "signout", all_ticks("signout")).expect("signout");
    assert_eq!(code(add_post_op_round(&path, &nurse(6, 1), id, round())), "SURGERY_NOT_COMPLETED");
    let done = complete_surgery(&path, &events, &surgeon(), id, notes()).expect("complete");
    assert_eq!(done.surgery.status, "completed");
    assert!(done.surgery.actual_duration_minutes.is_some());
    let notified: i64 = db::open(&path).unwrap()
        .query_row("SELECT COUNT(*) FROM notification_queue WHERE user_id = 6 AND kind = 'surgery_completed'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(notified, 1, "the ward nurse hears post-op rounds are due");

    // Rounds: ward nurse yes, another ward no; chronological.
    add_post_op_round(&path, &nurse(6, 1), id, round()).expect("round 1");
    assert_eq!(code(add_post_op_round(&path, &nurse(7, 2), id, round())), "FORBIDDEN");
    let two = add_post_op_round(&path, &nurse(6, 1), id, round()).expect("round 2");
    assert_eq!(two.rounds.len(), 2);
    assert!(two.rounds[0].id < two.rounds[1].id);

    // Only the operating surgeon signs; then everything is locked.
    assert_eq!(code(sign_surgery(&path, &anesthetist(), id)), "NOT_SURGEON");
    sign_surgery(&path, &surgeon(), id).expect("sign");
    crate::reports::pdf::keep_sample("operative_notes_a4", &super::print::operative_notes_bytes(&path, id).expect("notes"));
    crate::reports::pdf::keep_sample("safety_checklist_a4", &super::print::checklist_bytes(&path, id).expect("checklist"));
    crate::reports::pdf::keep_sample("ot_booking_80mm", &super::print::booking_slip_bytes(&path, id).expect("slip"));
    assert_eq!(code(save_operative_notes(&path, &surgeon(), id, notes())), "SURGERY_SIGNED");
    let item = ConsumableInput { name: "Mesh".into(), quantity: 1, unit_price_paise: None, is_implant: false, lot_number: None, notes: None };
    assert_eq!(code(add_consumable(&path, &surgeon(), id, item)), "SURGERY_SIGNED");
    add_post_op_round(&path, &nurse(6, 1), id, round()).expect("rounds continue after signing");
    assert_eq!(code(reopen_surgery(&path, &anesthetist(), id, "typo")), "FORBIDDEN");
    reopen_surgery(&path, &surgeon(), id, "correct blood loss").expect("reopen");
    save_operative_notes(&path, &surgeon(), id, notes()).expect("editable again");
    let audit: i64 = db::open(&path).unwrap()
        .query_row("SELECT COUNT(*) FROM audit_log WHERE event_type = 'ot.surgery.reopen'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(audit, 1);
}

#[test]
fn a_room_never_holds_two_overlapping_surgeries() {
    let path = setup();
    let events = EventBus::new();
    let date = tomorrow();
    schedule_surgery(&path, &events, &desk(), booking(1, plan(1, &date, "09:00", 60))).expect("first");
    assert_eq!(code(schedule_surgery(&path, &events, &desk(), booking(2, plan(1, &date, "09:30", 30)))), "OT_ROOM_BUSY");
    assert_eq!(code(schedule_surgery(&path, &events, &desk(), booking(2, plan(1, &date, "08:30", 31)))), "OT_ROOM_BUSY");
    schedule_surgery(&path, &events, &desk(), booking(2, plan(1, &date, "10:00", 30))).expect("back to back is fine");
    schedule_surgery(&path, &events, &desk(), booking(2, plan(2, &date, "09:00", 60))).expect("another room is fine");
    // Across midnight.
    schedule_surgery(&path, &events, &desk(), booking(2, plan(1, &date, "23:30", 90))).expect("late case");
    let next = (today() + Duration::days(2)).format("%Y-%m-%d").to_string();
    assert_eq!(code(schedule_surgery(&path, &events, &desk(), booking(1, plan(1, &next, "00:30", 30)))), "OT_ROOM_BUSY");
}

#[test]
fn bookings_need_a_real_patient_and_active_doctors() {
    let path = setup();
    let events = EventBus::new();
    let mut bad = plan(1, &tomorrow(), "09:00", 60);
    bad.primary_surgeon_id = 3;
    assert_eq!(code(schedule_surgery(&path, &events, &desk(), booking(1, bad))), "DOCTOR_INACTIVE");
    let mut missing = plan(1, &tomorrow(), "09:00", 60);
    missing.primary_surgeon_id = 99;
    assert_eq!(code(schedule_surgery(&path, &events, &desk(), booking(1, missing))), "DOCTOR_NOT_FOUND");
    assert_eq!(code(schedule_surgery(&path, &events, &desk(), booking(42, plan(1, &tomorrow(), "09:00", 60)))), "NOT_FOUND");
    // No anesthetist: warned, not blocked, and no anesthesia charge.
    let mut solo = plan(1, &tomorrow(), "12:00", 60);
    solo.anesthetist_id = None;
    let detail = schedule_surgery(&path, &events, &desk(), booking(2, solo)).expect("scheduled");
    assert!(detail.warnings.iter().any(|w| w == "No anesthetist assigned"));
    assert!(detail.charges.unwrap().iter().all(|c| c.category != "anesthesia"));
}

#[test]
fn cancel_voids_unpaid_charges_keeps_paid_ones_and_releases_blood() {
    let path = setup();
    let events = EventBus::new();
    let mut input = booking(1, plan(1, &tomorrow(), "09:00", 60));
    input.blood = Some(SurgeryBloodInput { component: "prbc".into(), units: 2, urgency: None });
    let detail = schedule_surgery(&path, &events, &desk(), input).expect("schedule");
    let id = detail.surgery.id;
    let paid = detail.charges.unwrap().into_iter().find(|c| c.category == "ot_charges").unwrap();
    db::open(&path).unwrap()
        .execute("INSERT INTO payments (charge_id, shift_id, amount_paise, method) VALUES (?1, 1, ?2, 'cash')", [paid.id, paid.amount_paise])
        .expect("payment");
    let cancelled = cancel_surgery(&path, &desk(), id, "Patient unfit").expect("cancel");
    assert_eq!(cancelled.surgery.status, "cancelled");
    assert_eq!(charge_count(&path, 1, true), 1, "the paid OT charge stays for a refund");
    assert_eq!(charge_count(&path, 1, false), 2);
    assert!(cancelled.warnings.iter().any(|w| w.contains("payment reversal")));
    assert_eq!(cancelled.blood_requests[0].status, "cancelled");
    assert_eq!(code(start_surgery(&path, &surgeon(), id)), "SURGERY_NOT_STARTABLE");
    // Surgeries are never deleted.
    assert!(db::open(&path).unwrap().execute("DELETE FROM surgeries WHERE id = ?1", [id]).is_err());
}

#[test]
fn postpone_moves_the_date_and_keeps_the_charges() {
    let path = setup();
    let events = EventBus::new();
    let id = schedule_surgery(&path, &events, &desk(), booking(1, plan(1, &tomorrow(), "09:00", 60))).expect("schedule").surgery.id;
    let later = (today() + Duration::days(5)).format("%Y-%m-%d").to_string();
    let moved = postpone_surgery(&path, &surgeon(), id, &later, Some("11:00"), "Fever").expect("postpone");
    assert_eq!(moved.surgery.status, "postponed");
    assert_eq!(moved.surgery.scheduled_date, later);
    assert_eq!(moved.surgery.postpone_count, 1);
    assert_eq!(charge_count(&path, 1, true), 3, "no duplicate or lost charges");
    // A postponed surgery can still go ahead once the checklist is done.
    update_checklist(&path, &surgeon(), id, "signin", all_ticks("signin")).expect("signin");
    update_checklist(&path, &surgeon(), id, "timeout", all_ticks("timeout")).expect("timeout");
    start_surgery(&path, &surgeon(), id).expect("start");
}

#[test]
fn emergency_override_is_audited_and_doctor_only() {
    let path = setup();
    let events = EventBus::new();
    let id = schedule_surgery(&path, &events, &desk(), booking(1, plan(1, &tomorrow(), "09:00", 60))).expect("schedule").surgery.id;
    let mut skip = ChecklistPhaseInput { items: Default::default(), complete: true, override_reason: Some("Ruptured, crash case".into()), notes: None };
    assert_eq!(code(update_checklist(&path, &nurse(6, 1), id, "signin", skip.clone())), "FORBIDDEN");
    let detail = update_checklist(&path, &surgeon(), id, "signin", skip.clone()).expect("override");
    assert_eq!(detail.checklist.signin_override_reason.as_deref(), Some("Ruptured, crash case"));
    skip.items.insert("team_introductions".into(), true);
    update_checklist(&path, &admin(), id, "timeout", skip).expect("admin is a doctor-capable role");
    let audits: i64 = db::open(&path).unwrap()
        .query_row("SELECT COUNT(*) FROM audit_log WHERE event_type = 'ot.checklist.override'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(audits, 2);
}
