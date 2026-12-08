use super::*;
use crate::models::shift::{CloseShift, OpenShift};
use crate::services::shift_service;

use test_support::test_db_path;

#[test]
fn shift_opening_uses_active_definitions() {
    let path = test_db_path("opening");
    create(
        &path,
        CreateShiftDefinition {
            code: "weekend".into(),
            label: "Weekend".into(),
            sort_order: 3,
        },
        "admin",
    )
    .expect("created");

    let shift = shift_service::open(
        &path,
        OpenShift {
            shift_type: "weekend".into(),
            business_date: "2026-11-28".into(),
            opened_by: None,
            opening_cash_paise: 0,
        },
    )
    .expect("custom shift");
    assert_eq!(shift.shift_type, "weekend");

    shift_service::close(
        &path,
        CloseShift {
            shift_id: shift.id,
            actual_cash_paise: 0,
            notes: None,
            otp_code: None,
            qr_code: None,
        },
        &crate::models::user::SessionUser::test(crate::models::role::RoleProfile::Admin, None),
        crate::services::lan_guard::loopback(),
    )
    .expect("closed");

    let definition = list(&path)
        .expect("list")
        .into_iter()
        .find(|item| item.code == "weekend")
        .expect("weekend definition");
    update(
        &path,
        definition.id,
        UpdateShiftDefinition {
            label: definition.label,
            active: false,
            sort_order: definition.sort_order,
        },
        "admin",
    )
    .expect("deactivated");

    let error = shift_service::open(
        &path,
        OpenShift {
            shift_type: "weekend".into(),
            business_date: "2026-11-29".into(),
            opened_by: None,
            opening_cash_paise: 0,
        },
    )
    .expect_err("inactive definition");
    assert!(matches!(
        error,
        AppError::Domain {
            code: "SHIFT_TYPE_NOT_AVAILABLE",
            ..
        }
    ));
    std::fs::remove_file(path).ok();
}
