use std::path::Path;

use crate::db::{self, repositories::{doctor_repo, user_repo}};
use crate::errors::AppError;
use crate::models::doctor::{AvailableDoctor, CreateDoctor, Doctor, UpdateDoctor};
use crate::models::notification::NewNotification;
use crate::models::user::{Role, SessionUser};
use crate::services::events::EventBus;
use crate::services::notification_worker;

pub fn list(db_path: &Path) -> Result<Vec<Doctor>, AppError> {
    doctor_repo::list(&db::open(db_path)?)
}

pub fn create(db_path: &Path, input: CreateDoctor) -> Result<Doctor, AppError> {
    validate_name(&input.name)?;
    validate_specialty(input.specialty.as_deref())?;
    validate_specialty(input.specialty_detail.as_deref())?;
    if input.default_fee_paise < 0 {
        return Err(AppError::Validation(
            "default fee cannot be negative".into(),
        ));
    }
    doctor_repo::create(&db::open(db_path)?, &input)
}

pub fn update(db_path: &Path, id: i64, input: UpdateDoctor) -> Result<Doctor, AppError> {
    require_id(id)?;
    validate_name(&input.name)?;
    validate_specialty(input.specialty.as_deref())?;
    validate_specialty(input.specialty_detail.as_deref())?;
    if input.default_fee_paise < 0 {
        return Err(AppError::Validation(
            "default fee cannot be negative".into(),
        ));
    }
    let mut input = input;
    input.pmdc_number = input
        .pmdc_number
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    if input.pmdc_number.as_ref().is_some_and(|value| value.len() > 40) {
        return Err(AppError::Validation("PMDC number must be at most 40 characters".into()));
    }
    doctor_repo::update(&db::open(db_path)?, id, &input)
}

pub fn deactivate(db_path: &Path, id: i64) -> Result<Doctor, AppError> {
    require_id(id)?;
    doctor_repo::deactivate(&db::open(db_path)?, id)
}

pub fn list_on_duty(db_path: &Path) -> Result<Vec<Doctor>, AppError> {
    doctor_repo::list_on_duty(&db::open(db_path)?)
}

pub fn list_available_doctors(db_path: &Path) -> Result<Vec<AvailableDoctor>, AppError> {
    doctor_repo::list_available_doctors(&db::open(db_path)?)
}

/// Administrators manage any doctor; doctors manage their own duty flag.
/// Going on duty needs today's attendance check-in first — a toggle alone
/// must never show green for a doctor who is not actually in. Going off duty
/// takes an optional reason (lunch, break, meeting...) and tells the desk.
pub fn set_duty(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    id: i64,
    on_duty: bool,
    reason: Option<String>,
) -> Result<Doctor, AppError> {
    require_id(id)?;
    if !matches!(actor.role, Role::Admin | Role::Doctor) {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "Your role cannot change doctor duty".into(),
        });
    }
    let connection = db::open(db_path)?;
    let doctor = doctor_repo::find_by_id(&connection, id)?
        .ok_or_else(|| AppError::NotFound(format!("doctor {id}")))?;
    if actor.role == Role::Doctor && actor.doctor_id != Some(id) {
        return Err(AppError::Domain {
            code: "FORBIDDEN",
            message: "A doctor can only change their own duty status".into(),
        });
    }
    if on_duty && !doctor.active {
        return Err(AppError::Domain {
            code: "DOCTOR_INACTIVE",
            message: "An inactive doctor cannot go on duty".into(),
        });
    }
    // The doctor's own toggle may never show green without a real check-in;
    // an admin override is a management action and stays unconditional
    // (also keeps every existing admin-as-fixture test unaffected).
    if on_duty && actor.role == Role::Doctor && !doctor_repo::checked_in_today(&connection, id)? {
        return Err(AppError::Domain {
            code: "NOT_CHECKED_IN",
            message: "Check in first — on duty needs an open attendance check-in today".into(),
        });
    }
    let reason = reason
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty());
    let updated = doctor_repo::set_duty(&connection, id, on_duty, reason.as_deref())?;
    if !on_duty {
        notify_off_duty(db_path, events, actor, &updated, reason.as_deref());
    }
    Ok(updated)
}

/// Best-effort: a notification failure never blocks the duty change itself.
fn notify_off_duty(
    db_path: &Path,
    events: &EventBus,
    actor: &SessionUser,
    doctor: &Doctor,
    reason: Option<&str>,
) {
    let Ok(connection) = db::open(db_path) else { return };
    let Ok(users) = user_repo::list(&connection) else { return };
    let body = match reason {
        Some(reason) => format!("Dr. {} is now off duty · {reason}", doctor.name),
        None => format!("Dr. {} is now off duty", doctor.name),
    };
    for recipient in users {
        if !recipient.active || recipient.id == actor.id {
            continue;
        }
        if !matches!(recipient.role, Role::Reception | Role::Admin) {
            continue;
        }
        let _ = notification_worker::enqueue_and_broadcast(
            db_path,
            events,
            NewNotification {
                user_id: recipient.id,
                sender_user_id: Some(actor.id),
                kind: "doctor_off_duty".into(),
                title: "Doctor off duty".into(),
                body: body.clone(),
                payload: serde_json::json!({ "doctorId": doctor.id, "doctorName": doctor.name, "reason": reason }),
                scheduled_for: None,
            },
        );
    }
}

fn require_id(id: i64) -> Result<(), AppError> {
    if id <= 0 {
        return Err(AppError::Validation("id must be positive".into()));
    }
    Ok(())
}

fn validate_name(name: &str) -> Result<(), AppError> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.len() > 100 {
        return Err(AppError::Validation("name must be 1-100 characters".into()));
    }
    Ok(())
}

fn validate_specialty(specialty: Option<&str>) -> Result<(), AppError> {
    if specialty.is_some_and(|value| value.len() > 100) {
        return Err(AppError::Validation(
            "specialty must be at most 100 characters".into(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn test_db_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-doctor-test-{nanos}.db"))
    }

    #[test]
    fn create_update_deactivate_round_trip() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let doctor = create(
            &path,
            CreateDoctor {
                name: "Dr. Rao".into(),
                specialty: Some("General".into()),
                default_fee_paise: 30_000,
                specialty_detail: None,
            },
        )
        .expect("create");
        assert_eq!(doctor.default_fee_paise, 30_000);
        assert!(doctor.active);

        let updated = update(
            &path,
            doctor.id,
            UpdateDoctor {
                name: "Dr. Rao".into(),
                specialty: None,
                default_fee_paise: 35_000,
                active: false,
                pmdc_number: Some(" 12345-P ".into()),
                specialty_detail: None,
            },
        )
        .expect("update");
        assert_eq!(updated.default_fee_paise, 35_000);
        assert!(!updated.active);
        assert_eq!(updated.pmdc_number.as_deref(), Some("12345-P"));
        assert!(!deactivate(&path, doctor.id).expect("deactivate").active);
        std::fs::remove_file(path).ok();
    }
}
