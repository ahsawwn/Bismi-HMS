use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::db::repositories::{settings_repo, user_repo};
use crate::models::qr_attendance::{DecideOverride, RequestOverride, ScanQr};
use crate::models::role::RoleProfile;
use crate::models::shift::{CloseShift, OpenShift};
use crate::models::user::CreateUser;
use crate::services::{attendance_service, shift_service};

fn db_path(name: &str) -> PathBuf {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let path = std::env::temp_dir().join(format!("bch-qr-{name}-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    // The test machine's own LAN is unknown; the LAN test turns this back on.
    setting(&path, "qr_attendance.require_lan", "false");
    path
}

fn setting(path: &Path, key: &str, value: &str) {
    settings_repo::set(&db::open(path).expect("db"), key, value).expect("setting");
}

fn user(path: &Path, username: &str, role: RoleProfile) -> SessionUser {
    let created = user_repo::create(
        &db::open(path).expect("db"),
        &CreateUser {
            username: username.into(),
            full_name: username.into(),
            password: String::new(),
            role_code: role.as_str().into(),
            staff_id: None,
            doctor_id: None,
        },
        "not-a-real-hash",
    )
    .expect("user");
    SessionUser::test_as(created.id, username, username, role, None)
}

fn lan() -> IpAddr {
    "192.168.1.40".parse().expect("ip")
}

fn token_of(issued: &crate::models::qr_attendance::QrToken) -> String {
    let json = base64::engine::general_purpose::STANDARD.decode(&issued.payload).expect("base64");
    let value: serde_json::Value = serde_json::from_slice(&json).expect("json");
    assert_eq!(value["type"], "bismi_attendance");
    value["token"].as_str().expect("token").to_owned()
}

fn by_token(token: &str, action: Option<AttendanceAction>) -> ScanQr {
    ScanQr { token: Some(token.into()), code: None, action, closing_cash_paise: None, notes: None, pause_reason: None }
}

fn by_code(code: &str, action: Option<AttendanceAction>) -> ScanQr {
    ScanQr { token: None, code: Some(code.into()), action, closing_cash_paise: None, notes: None, pause_reason: None }
}

fn err(result: Result<impl std::fmt::Debug, AppError>) -> &'static str {
    result.expect_err("should fail").code()
}

use base64::Engine;

#[test]
fn one_token_one_use_and_the_station_is_told() {
    let path = db_path("once");
    let desk = user(&path, "desk", RoleProfile::Reception);
    let nurse = user(&path, "nurse", RoleProfile::Nurse);
    let other = user(&path, "nurse2", RoleProfile::Nurse);
    let events = EventBus::new();
    let mut inbox = events.subscribe();

    let issued = issue_qr_token(&path, &desk, "Reception_PC_1").expect("issue");
    assert_eq!(issued.device_id, "reception_pc_1");
    assert!(issued.qr_data_url.starts_with("data:image/png;base64,"));
    let token = token_of(&issued);
    assert_eq!(token.len(), 32);

    let done = scan(&path, Some(&events), &nurse, by_token(&token, None), lan()).expect("check in");
    assert_eq!(done.action, AttendanceAction::CheckIn);
    assert!(done.state.checked_in);
    assert!(done.message.starts_with("Checked in at "));
    match inbox.try_recv().expect("event") {
        AppEvent::AttendanceQrUsed { user_id, device_id, .. } => {
            assert_eq!((user_id, device_id.as_str()), (desk.id, "reception_pc_1"));
        }
        other => panic!("unexpected event {other:?}"),
    }
    // Same QR again, by anyone: refused.
    assert_eq!(err(scan(&path, None, &other, by_token(&token, None), lan())), "QR_ALREADY_USED");
    assert_eq!(err(scan(&path, None, &nurse, by_token("not-a-token", None), lan())), "QR_INVALID");
    std::fs::remove_file(path).ok();
}

#[test]
fn expired_codes_fail_and_wrong_manual_codes_lock() {
    let path = db_path("expiry");
    let desk = user(&path, "desk", RoleProfile::Reception);
    let nurse = user(&path, "nurse", RoleProfile::Nurse);
    let issued = issue_qr_token(&path, &desk, "pc1").expect("issue");
    db::open(&path)
        .expect("db")
        .execute("UPDATE qr_attendance_tokens SET expires_at = datetime('now', '-1 second')", [])
        .expect("age");
    assert_eq!(err(scan(&path, None, &nurse, by_token(&token_of(&issued), None), lan())), "QR_EXPIRED");

    let live = issue_qr_token(&path, &desk, "pc1").expect("issue");
    let wrong = if live.manual_code == "000000" { "000001" } else { "000000" };
    for _ in 0..MAX_CODE_FAILURES {
        assert_eq!(err(scan(&path, None, &nurse, by_code(wrong, None), lan())), "QR_INVALID");
    }
    // Locked now, even with the right code.
    assert_eq!(err(scan(&path, None, &nurse, by_code(&live.manual_code, None), lan())), "QR_CODE_LOCKED");
    let desk_scan = scan(&path, None, &desk, by_code(&live.manual_code, None), lan()).expect("typed code");
    assert_eq!(desk_scan.action, AttendanceAction::CheckIn);
    std::fs::remove_file(path).ok();
}

#[test]
fn checked_in_scan_asks_then_pauses_resumes_and_checks_out() {
    let path = db_path("cycle");
    let desk = user(&path, "desk", RoleProfile::Reception);
    let nurse = user(&path, "nurse", RoleProfile::Nurse);
    let next = |path: &Path| token_of(&issue_qr_token(path, &desk, "pc1").expect("issue"));
    scan(&path, None, &nurse, by_token(&next(&path), None), lan()).expect("in");

    let token = next(&path);
    let ask = scan(&path, None, &nurse, by_token(&token, None), lan()).expect_err("ask");
    assert_eq!(ask.code(), "QR_ACTION_REQUIRED");
    assert_eq!(ask.data().expect("data")["choices"], serde_json::json!(["pause", "check_out"]));
    // The question did not spend the token.
    let paused = scan(&path, None, &nurse, by_token(&token, Some(AttendanceAction::Pause)), lan()).expect("pause");
    assert!(paused.state.paused);
    let resumed = scan(&path, None, &nurse, by_token(&next(&path), None), lan()).expect("auto resume");
    assert_eq!(resumed.action, AttendanceAction::Resume);
    let out = scan(&path, None, &nurse, by_token(&next(&path), Some(AttendanceAction::CheckOut)), lan()).expect("out");
    assert!(!out.state.checked_in);
    assert!(out.message.starts_with("Checked out at "));
    let methods: Vec<String> = db::open(&path)
        .expect("db")
        .prepare("SELECT event_type || ':' || method FROM attendance_events WHERE user_id = ?1 ORDER BY id")
        .expect("sql")
        .query_map([nurse.id], |row| row.get(0))
        .expect("rows")
        .collect::<Result<_, _>>()
        .expect("collect");
    assert_eq!(methods, ["check_in:qr_scan", "pause:qr_scan", "resume:qr_scan", "check_out:qr_scan"]);
    std::fs::remove_file(path).ok();
}

#[test]
fn off_lan_phones_and_plain_check_in_are_refused() {
    let path = db_path("lan");
    let desk = user(&path, "desk", RoleProfile::Reception);
    let nurse = user(&path, "nurse", RoleProfile::Nurse);
    setting(&path, "qr_attendance.require_lan", "true");
    let token = token_of(&issue_qr_token(&path, &desk, "pc1").expect("issue"));
    let outside: IpAddr = "8.8.8.8".parse().expect("ip");
    assert_eq!(err(scan(&path, None, &nurse, by_token(&token, None), outside)), "NOT_ON_HOSPITAL_NETWORK");

    assert_eq!(err(attendance_service::check_in(&path, &nurse, lan())), "QR_REQUIRED");
    attendance_service::check_in(&path, &desk, crate::services::lan_guard::loopback()).expect("station host");
    setting(&path, "qr_attendance.enabled", "false");
    attendance_service::check_in(&path, &nurse, lan()).expect("QR off");
    assert_eq!(err(issue_qr_token(&path, &desk, "pc1")), "QR_DISABLED");
    std::fs::remove_file(path).ok();
}

fn open_desk_shift(path: &Path) -> i64 {
    shift_service::open(
        path,
        OpenShift {
            shift_type: "morning".into(),
            business_date: attendance_service::today(),
            opened_by: Some("pharm".into()),
            opening_cash_paise: 0,
        },
    )
    .expect("open shift")
    .id
}

#[test]
fn shift_close_with_the_station_code_or_a_phone_scan() {
    // Pharmacy closes with the reception station's code: reception's own
    // shift close is now exempt from QR/OTP proof (Part A).
    let path = db_path("close");
    let desk = user(&path, "pharm", RoleProfile::Pharmacy);
    let shift_id = open_desk_shift(&path);
    let code = |path: &Path| issue_qr_token(path, &desk, "pc1").expect("issue");
    scan(&path, None, &desk, by_code(&code(&path).manual_code, Some(AttendanceAction::CheckIn)), lan()).expect("in");

    let close = |qr: Option<String>, otp: Option<&str>| CloseShift {
        shift_id,
        actual_cash_paise: 5_000,
        notes: None,
        otp_code: otp.map(Into::into),
        qr_code: qr,
    };
    assert_eq!(err(shift_service::close(&path, close(None, None), &desk, lan())), "QR_REQUIRED");
    assert_eq!(err(shift_service::close(&path, close(None, Some("123456")), &desk, lan())), "OTP_DISABLED");
    let station = code(&path);
    let closed = shift_service::close(&path, close(Some(station.manual_code.clone()), None), &desk, lan()).expect("closed");
    assert!(closed.closed_at.is_some());
    let state = attendance_state(&path, desk.id).expect("state");
    assert!(!state.checked_in, "the close checks the owner out");

    // Phone path: scan, choose Close shift, send the count.
    let second = open_desk_shift(&path);
    let mut input = by_token(&token_of(&code(&path)), Some(AttendanceAction::ShiftClose));
    assert_eq!(err(scan(&path, None, &desk, input.clone(), lan())), "VALIDATION_ERROR");
    input.closing_cash_paise = Some(1_000);
    let done = scan(&path, None, &desk, input, lan()).expect("phone close");
    assert_eq!(done.action, AttendanceAction::ShiftClose);
    assert!(shift_service::get_active_shift_for_user(&path, desk.id).expect("read").is_none());
    let _ = second;
    std::fs::remove_file(path).ok();
}

#[test]
fn two_stations_both_work_and_a_refresh_retires_the_old_code() {
    let path = db_path("devices");
    let desk = user(&path, "desk", RoleProfile::Reception);
    let a = user(&path, "a", RoleProfile::Nurse);
    let b = user(&path, "b", RoleProfile::Nurse);
    let one = issue_qr_token(&path, &desk, "reception_pc_1").expect("pc1");
    let two = issue_qr_token(&path, &desk, "reception_pc_2").expect("pc2");
    scan(&path, None, &a, by_token(&token_of(&one), None), lan()).expect("pc1 works");
    scan(&path, None, &b, by_token(&token_of(&two), None), lan()).expect("pc2 works");

    let old = issue_qr_token(&path, &desk, "reception_pc_1").expect("old");
    issue_qr_token(&path, &desk, "reception_pc_1").expect("refresh");
    let left: i64 = db::open(&path)
        .expect("db")
        .query_row(
            "SELECT CAST((julianday(expires_at) - julianday('now')) * 86400 AS INTEGER) \
             FROM qr_attendance_tokens WHERE id = ?1",
            [old.id],
            |row| row.get(0),
        )
        .expect("ttl");
    assert!(left <= 5, "previous code keeps only a short grace, got {left}s");
    std::fs::remove_file(path).ok();
}

#[test]
fn admin_override_runs_the_action_once() {
    let path = db_path("override");
    let admin = user(&path, "boss", RoleProfile::Admin);
    let nurse = user(&path, "nurse", RoleProfile::Nurse);
    let events = EventBus::new();
    let ask = RequestOverride { action: AttendanceAction::CheckIn, reason: Some("camera broken".into()), closing_cash_paise: None };
    let request = request_override(&path, &events, &nurse, ask.clone()).expect("request");
    assert_eq!(err(request_override(&path, &events, &nurse, ask)), "OVERRIDE_ALREADY_PENDING");
    let wrong = RequestOverride { action: AttendanceAction::CheckOut, reason: None, closing_cash_paise: None };
    assert_eq!(attendance_state(&path, nurse.id).expect("state").pending_override.map(|p| p.id), Some(request.id));

    let decided = decide_override(&path, &events, &admin, DecideOverride { id: request.id, approve: true, note: None }, lan())
        .expect("approve");
    assert_eq!(decided.status, "approved");
    assert!(attendance_state(&path, nurse.id).expect("state").checked_in);
    let again = decide_override(&path, &events, &admin, DecideOverride { id: request.id, approve: true, note: None }, lan());
    assert_eq!(err(again), "OVERRIDE_DECIDED");
    let method: String = db::open(&path)
        .expect("db")
        .query_row("SELECT method FROM attendance_events WHERE user_id = ?1", [nurse.id], |row| row.get(0))
        .expect("event");
    assert_eq!(method, "admin_override");
    // Checked in now, so a check-out request fits.
    request_override(&path, &events, &nurse, wrong).expect("check-out request");
    std::fs::remove_file(path).ok();
}

#[test]
fn two_phones_racing_for_one_token_only_one_wins() {
    let path = db_path("race");
    let desk = user(&path, "desk", RoleProfile::Reception);
    let a = user(&path, "a", RoleProfile::Nurse);
    let b = user(&path, "b", RoleProfile::Nurse);
    let token = token_of(&issue_qr_token(&path, &desk, "pc1").expect("issue"));
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let handles: Vec<_> = [a, b]
        .into_iter()
        .map(|who| {
            let (path, token, barrier) = (path.clone(), token.clone(), barrier.clone());
            std::thread::spawn(move || {
                barrier.wait();
                scan(&path, None, &who, by_token(&token, None), lan()).map(|_| ()).map_err(|e| e.code())
            })
        })
        .collect();
    let results: Vec<_> = handles.into_iter().map(|h| h.join().expect("thread")).collect();
    assert_eq!(results.iter().filter(|r| r.is_ok()).count(), 1, "{results:?}");
    assert!(results.contains(&Err("QR_ALREADY_USED")), "{results:?}");
    std::fs::remove_file(path).ok();
}
