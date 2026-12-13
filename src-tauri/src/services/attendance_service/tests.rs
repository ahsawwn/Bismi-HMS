use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;
use crate::models::attendance::AttendanceRange;
use crate::models::role::RoleProfile;
use crate::models::shift::{CloseShift, OpenShift};
use crate::models::user::CreateUser;
use crate::db::repositories::user_repo;
use crate::services::{lan_guard, otp_service, shift_service};

fn db_path(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("bch-attendance-{name}-{nanos}.db"));
    db::run_migrations(&path).expect("migrations");
    // These tests cover the OTP path, which is the one used while QR attendance is off.
    crate::db::repositories::settings_repo::set(&db::open(&path).expect("db"), "qr_attendance.enabled", "false").expect("qr off");
    path
}

fn user(path: &Path, username: &str, role: RoleProfile) -> SessionUser {
    let connection = db::open(path).expect("db");
    let created = user_repo::create(
        &connection,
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

fn code(error: AppError) -> &'static str {
    error.code()
}

#[test]
fn check_in_once_then_check_out_with_reception_code() {
    let path = db_path("flow");
    let reception = user(&path, "desk", RoleProfile::Reception);
    let doctor = user(&path, "doc", RoleProfile::Doctor);

    let first = check_in(&path, &doctor, lan()).expect("check in");
    assert_eq!(first.check_in_ip.as_deref(), Some("192.168.1.40"));
    assert_eq!(
        code(check_in(&path, &doctor, lan()).unwrap_err()),
        "ALREADY_CHECKED_IN"
    );
    assert!(get_today(&path, doctor.id)
        .expect("today")
        .is_some_and(|a| a.check_out_at.is_none()));

    assert_eq!(
        code(check_out(&path, &doctor, "000000", lan()).unwrap_err()),
        "OTP_INVALID"
    );
    let otp = otp_service::create_shift_close_otp(&path, &reception, doctor.id).expect("otp");
    let done = check_out(&path, &doctor, &otp.code, lan()).expect("check out");
    assert!(done.check_out_at.is_some());
    assert_eq!(done.worked_minutes, Some(0));
    assert_eq!(done.check_out_ip.as_deref(), Some("192.168.1.40"));

    // The code is single-use, even after checking in again.
    check_in(&path, &doctor, lan()).expect("second check in");
    assert_eq!(
        code(check_out(&path, &doctor, &otp.code, lan()).unwrap_err()),
        "OTP_INVALID"
    );

    let today = today();
    let range = AttendanceRange {
        from: today.clone(),
        to: today,
    };
    let rows = list_for_date_range(&path, range).expect("range");
    assert_eq!(rows.len(), 2);
    let used: Vec<bool> = rows.iter().map(|row| row.shift_close_otp_used).collect();
    assert!(used.contains(&true) && used.contains(&false), "OTP flag per record");
    std::fs::remove_file(path).ok();
}

#[test]
fn only_the_newest_code_works_and_self_issue_is_refused() {
    let path = db_path("newest");
    let admin = user(&path, "boss", RoleProfile::Admin);
    let reception = user(&path, "desk", RoleProfile::Reception);
    let lab = user(&path, "lab", RoleProfile::Lab);
    check_in(&path, &lab, lan()).expect("check in");

    let old = otp_service::create_shift_close_otp(&path, &reception, lab.id).expect("old");
    let new = otp_service::create_shift_close_otp(&path, &admin, lab.id).expect("new");
    if old.code != new.code {
        assert_eq!(
            code(check_out(&path, &lab, &old.code, lan()).unwrap_err()),
            "OTP_INVALID"
        );
    }
    check_out(&path, &lab, &new.code, lan()).expect("newest works");

    let own = otp_service::create_shift_close_otp(&path, &reception, reception.id);
    assert_eq!(code(own.unwrap_err()), "OTP_SELF_ISSUE");
    otp_service::create_shift_close_otp(&path, &admin, admin.id).expect("admin may self-issue");

    let colleague = user(&path, "desk2", RoleProfile::Reception);
    otp_service::create_shift_close_otp(&path, &reception, colleague.id)
        .expect("reception may release another receptionist");
    otp_service::create_shift_close_otp(&path, &colleague, reception.id)
        .expect("and the other way round");
    let doctor = user(&path, "doc-issuer", RoleProfile::Doctor);
    let refused = otp_service::create_shift_close_otp(&path, &doctor, lab.id);
    assert_eq!(code(refused.unwrap_err()), "FORBIDDEN");
    std::fs::remove_file(path).ok();
}

#[test]
fn five_wrong_guesses_or_expiry_burn_the_code() {
    let path = db_path("burn");
    let reception = user(&path, "desk", RoleProfile::Reception);
    let pharmacy = user(&path, "pharm", RoleProfile::Pharmacy);
    check_in(&path, &pharmacy, lan()).expect("check in");

    let otp = otp_service::create_shift_close_otp(&path, &reception, pharmacy.id).expect("otp");
    let wrong = if otp.code == "111111" {
        "222222"
    } else {
        "111111"
    };
    for _ in 0..5 {
        assert_eq!(
            code(check_out(&path, &pharmacy, wrong, lan()).unwrap_err()),
            "OTP_INVALID"
        );
    }
    assert_eq!(
        code(check_out(&path, &pharmacy, &otp.code, lan()).unwrap_err()),
        "OTP_INVALID"
    );

    let expired = otp_service::create_shift_close_otp(&path, &reception, pharmacy.id).expect("otp");
    db::open(&path)
        .expect("db")
        .execute(
            "UPDATE shift_close_otps SET expires_at = datetime('now', '-1 minute') WHERE id = ?1",
            [expired.id],
        )
        .expect("expire");
    assert_eq!(
        code(check_out(&path, &pharmacy, &expired.code, lan()).unwrap_err()),
        "OTP_INVALID"
    );
    std::fs::remove_file(path).ok();
}

fn open_shift(path: &Path) -> i64 {
    shift_service::open(
        path,
        OpenShift {
            shift_type: "morning".into(),
            business_date: today(),
            opened_by: Some("pharm".into()),
            opening_cash_paise: 0,
        },
    )
    .expect("open shift")
    .id
}

fn close_input(shift_id: i64, otp_code: Option<&str>) -> CloseShift {
    CloseShift {
        shift_id,
        actual_cash_paise: 0,
        notes: None,
        otp_code: otp_code.map(Into::into),
        qr_code: None,
    }
}

#[test]
fn non_admin_shift_close_needs_an_otp_and_checks_the_closer_out() {
    // Pharmacy, not reception: reception's own shift close is exempt from
    // QR/OTP proof (Part A) — this test covers every other non-admin role.
    let path = db_path("close");
    let admin = user(&path, "boss", RoleProfile::Admin);
    let reception = user(&path, "pharm", RoleProfile::Pharmacy);
    let shift_id = open_shift(&path);
    check_in(&path, &reception, lan()).expect("check in");

    let missing = shift_service::close(&path, close_input(shift_id, None), &reception, lan());
    assert_eq!(code(missing.unwrap_err()), "OTP_REQUIRED");
    let wrong = shift_service::close(
        &path,
        close_input(shift_id, Some("12345")),
        &reception,
        lan(),
    );
    assert_eq!(code(wrong.unwrap_err()), "OTP_INVALID");
    assert!(
        shift_service::active(&path).expect("active").is_some(),
        "still open"
    );

    let otp = otp_service::create_shift_close_otp(&path, &admin, reception.id).expect("otp");
    let closed = shift_service::close(
        &path,
        close_input(shift_id, Some(&otp.code)),
        &reception,
        lan(),
    )
    .expect("closed with otp");
    assert!(closed.closed_at.is_some());
    let attendance = get_today(&path, reception.id)
        .expect("today")
        .expect("record");
    assert!(
        attendance.check_out_at.is_some(),
        "closer checked out with the same code"
    );

    let second = open_shift(&path);
    shift_service::close(
        &path,
        close_input(second, None),
        &admin,
        lan_guard::loopback(),
    )
    .expect("admin bypasses the otp");
    std::fs::remove_file(path).ok();
}
