use super::*;
use crate::models::user::CreateUser;
use crate::services::{audit_service, user_service};

use test_support::test_db_path;

#[test]
fn seeded_roles_have_safe_capability_ceilings() {
    let path = test_db_path("seed");
    let roles = list(&path).expect("list");
    assert_eq!(roles.len(), 8);
    let admin = roles
        .iter()
        .find(|role| role.code == "admin")
        .expect("admin");
    assert_eq!(admin.permissions.len(), Capability::ALL.len());
    let doctor = roles
        .iter()
        .find(|role| role.code == "doctor")
        .expect("doctor");
    assert!(!doctor.permissions.contains(&Capability::Finance));
    assert!(!doctor.permissions.contains(&Capability::Desk));
    assert!(doctor.permissions.contains(&Capability::Consult));
    let lab = roles.iter().find(|role| role.code == "lab").expect("lab");
    assert!(!lab.permissions.contains(&Capability::Finance));
    let nurse = roles.iter().find(|role| role.code == "nurse").expect("nurse");
    assert_eq!(nurse.permissions, vec![Capability::Authenticated, Capability::Nursing]);
    std::fs::remove_file(path).ok();
}

#[test]
fn custom_role_rejects_permissions_outside_its_profile() {
    let path = test_db_path("create");
    let error = create(
        &path,
        CreateRole {
            code: "doctor-finance".into(),
            label: "Doctor Finance".into(),
            profile: RoleProfile::Doctor,
            permissions: vec![Capability::Authenticated, Capability::Finance],
            sort_order: 6,
        },
        "admin",
    )
    .expect_err("finance must be rejected");
    assert!(matches!(
        error,
        AppError::Domain {
            code: "ROLE_PERMISSION_NOT_ALLOWED",
            ..
        }
    ));

    let created = create(
        &path,
        CreateRole {
            code: "senior Doctor".into(),
            label: "Senior Doctor".into(),
            profile: RoleProfile::Doctor,
            permissions: vec![Capability::Authenticated, Capability::Consult],
            sort_order: 6,
        },
        "admin",
    )
    .expect_err("invalid code");
    assert!(matches!(created, AppError::Validation(_)));

    let role = create(
        &path,
        CreateRole {
            code: "senior-doctor".into(),
            label: "Senior Doctor".into(),
            profile: RoleProfile::Doctor,
            permissions: vec![Capability::Authenticated, Capability::Consult],
            sort_order: 6,
        },
        "admin",
    )
    .expect("created");
    assert_eq!(role.code, "senior-doctor");
    assert!(audit_service::list(&path)
        .expect("audit")
        .iter()
        .any(|entry| entry.event_type == "role.created"));
    std::fs::remove_file(path).ok();
}

#[test]
fn admin_role_is_immutable_and_inactive_roles_cannot_be_assigned() {
    let path = test_db_path("guards");
    let error = update(
        &path,
        "admin",
        UpdateRole {
            label: "Root".into(),
            active: true,
            permissions: vec![Capability::Authenticated],
            sort_order: 0,
            confirmed: false,
        },
        "admin",
    )
    .expect_err("admin immutable");
    assert!(matches!(
        error,
        AppError::Domain {
            code: "ADMIN_ROLE_IMMUTABLE",
            ..
        }
    ));

    create(
        &path,
        CreateRole {
            code: "temp-lab".into(),
            label: "Temp Lab".into(),
            profile: RoleProfile::Lab,
            permissions: vec![Capability::Authenticated, Capability::Lab],
            sort_order: 7,
        },
        "admin",
    )
    .expect("created");
    update(
        &path,
        "temp-lab",
        UpdateRole {
            label: "Temp Lab".into(),
            active: false,
            permissions: vec![Capability::Authenticated, Capability::Lab],
            sort_order: 7,
            confirmed: false,
        },
        "admin",
    )
    .expect("deactivated");

    let error = user_service::create(
        &path,
        1,
        CreateUser {
            username: "tempuser".into(),
            full_name: "Temp User".into(),
            password: "change-me-123".into(),
            role_code: "temp-lab".into(),
            staff_id: None,
            doctor_id: None,
        },
    )
    .expect_err("inactive role");
    assert!(matches!(
        error,
        AppError::Domain {
            code: "ROLE_NOT_AVAILABLE",
            ..
        }
    ));
    std::fs::remove_file(path).ok();
}

#[test]
fn removing_a_critical_capability_needs_confirmation_then_logs_and_can_be_undone() {
    let path = test_db_path("critical");
    let doctor = role_repo::get(&db::open(&path).expect("open"), "doctor")
        .expect("get")
        .expect("doctor role");
    assert!(doctor.permissions.contains(&Capability::Consult));
    let without_consult: Vec<Capability> = doctor
        .permissions
        .iter()
        .copied()
        .filter(|c| *c != Capability::Consult)
        .collect();

    // Unconfirmed removal of a critical capability is refused with the detail
    // the Settings -> Roles confirmation dialog needs.
    let error = update(
        &path,
        "doctor",
        UpdateRole {
            label: doctor.label.clone(),
            active: true,
            permissions: without_consult.clone(),
            sort_order: doctor.sort_order,
            confirmed: false,
        },
        "admin",
    )
    .expect_err("needs confirmation");
    match error {
        AppError::WithData { code, data, .. } => {
            assert_eq!(code, "CRITICAL_CAPABILITY_REMOVAL_REQUIRES_CONFIRMATION");
            assert_eq!(data["capabilities"], serde_json::json!(["consult"]));
            assert_eq!(data["roleCode"], serde_json::json!("doctor"));
        }
        other => panic!("expected WithData, got {other:?}"),
    }
    // Refusing it must not have touched the stored permissions.
    let doctor = role_repo::get(&db::open(&path).expect("open"), "doctor")
        .expect("get")
        .expect("doctor role");
    assert!(doctor.permissions.contains(&Capability::Consult));

    // Confirmed removal succeeds and is logged with metadata.
    let updated = update(
        &path,
        "doctor",
        UpdateRole {
            label: doctor.label.clone(),
            active: true,
            permissions: without_consult,
            sort_order: doctor.sort_order,
            confirmed: true,
        },
        "admin",
    )
    .expect("confirmed removal");
    assert!(!updated.permissions.contains(&Capability::Consult));

    let changes = list_capability_changes(&path).expect("changes");
    let last = changes.first().expect("one change");
    assert_eq!(last.event_type, CAPABILITY_REMOVED);
    assert_eq!(last.capability, Capability::Consult);
    assert_eq!(last.role_code, "doctor");
    assert!(last.was_critical);

    // Undo restores it and logs the reversal as a new event.
    let restored = undo_last_capability_change(&path, "admin").expect("undo");
    assert!(restored.permissions.contains(&Capability::Consult));
    let changes = list_capability_changes(&path).expect("changes after undo");
    assert_eq!(changes.first().expect("undo event").event_type, CAPABILITY_ADDED);

    std::fs::remove_file(path).ok();
}

#[test]
fn removing_a_non_critical_capability_saves_without_confirmation() {
    let path = test_db_path("non-critical");
    let doctor = role_repo::get(&db::open(&path).expect("open"), "doctor")
        .expect("get")
        .expect("doctor role");
    let without_lab_read: Vec<Capability> = doctor
        .permissions
        .iter()
        .copied()
        .filter(|c| *c != Capability::LabRead)
        .collect();

    let updated = update(
        &path,
        "doctor",
        UpdateRole {
            label: doctor.label.clone(),
            active: true,
            permissions: without_lab_read,
            sort_order: doctor.sort_order,
            confirmed: false,
        },
        "admin",
    )
    .expect("non-critical removal needs no confirmation");
    assert!(!updated.permissions.contains(&Capability::LabRead));

    let changes = list_capability_changes(&path).expect("changes");
    let last = changes.first().expect("one change");
    assert_eq!(last.capability, Capability::LabRead);
    assert!(!last.was_critical);

    std::fs::remove_file(path).ok();
}
