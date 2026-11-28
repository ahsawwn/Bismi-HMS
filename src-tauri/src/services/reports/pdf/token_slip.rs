//! 80mm token slip. Reception opens the generated PDF through the system
//! print dialog; no ESC/POS bytes are emitted here.

use std::path::{Path, PathBuf};

use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use rusqlite::Connection;

use crate::db::{
    self,
    repositories::{doctor_repo, patient_repo, settings_repo, shift_repo, token_repo, visit_repo},
};
use crate::errors::AppError;
use crate::reports::pdf::format_pkr;
use crate::services::reports::pdf::pdf_thermal::{
    receipt_path, ThermalDoc, FONT_BODY, FONT_SMALL, FONT_SUBTITLE, FONT_TITLE,
    THERMAL_WIDTH_MM,
};
use crate::services::{audit_service, doctor_scope};

/// Records a thermal document being opened at the desk. No money is logged.
pub fn mark_printed(
    db_path: &Path,
    visit_id: i64,
    kind: &str,
    actor: &crate::models::user::SessionUser,
) -> Result<(), AppError> {
    if kind != "token" && kind != "invoice" {
        return Err(AppError::Validation("kind must be token or invoice".into()));
    }
    let connection = db::open(db_path)?;
    doctor_scope::ensure_visit_access(&connection, actor, visit_id)?;
    audit_service::record_in(
        &connection,
        &format!("print.thermal_{kind}"),
        "visit",
        Some(&visit_id.to_string()),
        &format!("Opened {kind} document for visit {visit_id}"),
        Some(&actor.username),
    )
}

pub fn generate(db_path: &Path, visit_id: i64) -> Result<PathBuf, AppError> {
    let connection = db::open(db_path)?;
    let document = build(&connection, visit_id)?;
    let path = receipt_path(db_path, "token", visit_id)?;
    document.save(&path)?;
    Ok(path)
}

/// Bytes for authenticated LAN clients; no server-local path is exposed.
pub fn bytes(db_path: &Path, visit_id: i64) -> Result<Vec<u8>, AppError> {
    build(&db::open(db_path)?, visit_id)?.into_bytes()
}

fn build(connection: &Connection, visit_id: i64) -> Result<ThermalDoc, AppError> {
    let visit = visit_repo::find_summary(connection, visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
    let token = token_repo::find_by_visit(connection, visit_id)?
        .ok_or_else(|| AppError::Domain {
            code: "TOKEN_NOT_ISSUED",
            message: "Generate a token before printing its slip".into(),
        })?;
    let patient = visit
        .patient_id
        .and_then(|id| patient_repo::find_by_id(connection, id).transpose())
        .transpose()?;
    let doctor = doctor_repo::find_by_id(connection, token.doctor_id)?
        .ok_or_else(|| AppError::NotFound(format!("doctor {}", token.doctor_id)))?;
    let shift = shift_repo::find_by_id(connection, visit.shift_id)?;
    let setting = |key: &str| -> Result<String, AppError> {
        Ok(settings_repo::get(connection, key)?.unwrap_or_default())
    };

    let mut doc = ThermalDoc::new(THERMAL_WIDTH_MM);
    doc.draw_double_divider();
    let hospital = setting("hospital.name")?;
    doc.draw_centered(
        if hospital.trim().is_empty() {
            "BISMI COMPLEX HOSPITAL"
        } else {
            &hospital
        },
        FONT_TITLE,
        true,
    );
    let address = setting("hospital.address")?;
    if !address.trim().is_empty() {
        doc.draw_centered(&address, FONT_SUBTITLE, false);
    }
    let phone = setting("hospital.phone")?;
    if !phone.trim().is_empty() {
        doc.draw_centered(&format!("Tel: {phone}"), FONT_SMALL, false);
    }
    doc.draw_double_divider();
    doc.draw_row("Token No.", &token.token_label, FONT_BODY, true);
    doc.draw_row(
        "Date",
        &display_date(&token.business_date),
        FONT_BODY,
        false,
    );
    doc.draw_row(
        "Time",
        &display_time(token.called_at.as_deref().or(Some(&token.created_at))),
        FONT_BODY,
        false,
    );
    doc.draw_divider();
    doc.draw_row("Patient", &token.patient_name, FONT_BODY, true);
    doc.draw_row(
        "CNIC",
        patient
            .as_ref()
            .and_then(|value| value.cnic.as_deref())
            .unwrap_or("no CNIC"),
        FONT_BODY,
        false,
    );
    doc.draw_row(
        "Phone",
        patient
            .as_ref()
            .and_then(|value| value.phone.as_deref())
            .or(visit.patient_phone.as_deref())
            .unwrap_or("-"),
        FONT_BODY,
        false,
    );
    doc.draw_divider();
    doc.draw_row("Doctor", &doctor.name, FONT_BODY, true);
    if let Some(specialty) = doctor.specialty.as_deref().filter(|value| !value.is_empty()) {
        doc.draw_centered(specialty, FONT_SMALL, false);
    }
    if let Some(shift) = shift {
        doc.draw_row("Shift", &shift.shift_type, FONT_SMALL, false);
    }
    doc.draw_row("Fee", &format_pkr(doctor.default_fee_paise), FONT_BODY, true);
    doc.draw_double_divider();
    doc.blank(2.0);
    doc.draw_paragraph("Please wait until called.", FONT_BODY);
    let footer = setting("print.thermal_footer_message")?;
    doc.draw_centered(
        if footer.trim().is_empty() {
            "Kindly keep this slip safe."
        } else {
            &footer
        },
        FONT_SMALL,
        false,
    );
    doc.draw_double_divider();

    Ok(doc)
}

fn display_date(value: &str) -> String {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map(|date| date.format("%d %b %Y").to_string())
        .unwrap_or_else(|_| value.to_owned())
}

fn display_time(value: Option<&str>) -> String {
    let Some(value) = value else {
        return "-".into();
    };
    if let Ok(parsed) = value.parse::<DateTime<Utc>>() {
        return parsed.with_timezone(&chrono::Local).format("%I:%M %p").to_string();
    }
    if let Ok(parsed) = NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S") {
        return parsed.format("%I:%M %p").to_string();
    }
    value.to_owned()
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use crate::db;
    use crate::models::doctor::CreateDoctor;
    use crate::models::patient::CreatePatient;
    use crate::models::shift::OpenShift;
    use crate::models::user::{Role, SessionUser};
    use crate::models::visit::CreateVisit;
    use crate::services::{doctor_service, patient_service, queue_service, shift_service, visit_service};

    use super::*;

    fn test_db() -> PathBuf {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
        std::env::temp_dir().join(format!("bismi-token-slip-{nanos}.db"))
    }

    #[test]
    fn builds_a_token_slip_after_issue() {
        let path = test_db();
        db::run_migrations(&path).expect("migrations");
        let admin = SessionUser {
            id: 1,
            username: "tester".into(),
            full_name: "Tester".into(),
            role: Role::Admin,
            staff_id: None,
            doctor_id: None,
        };
        let doctor = doctor_service::create(
            &path,
            CreateDoctor {
                name: "Dr Ahmed Khan".into(),
                specialty: Some("General Medicine".into()),
                default_fee_paise: 50_000,
            },
        )
        .expect("doctor");
        doctor_service::set_duty(&path, &admin, doctor.id, true).expect("duty");
        let shift = shift_service::open(
            &path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-28".into(),
                opened_by: Some("tester".into()),
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
        let patient = patient_service::create_or_find(
            &path,
            CreatePatient {
                name: "John Doe".into(),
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
        let visit = visit_service::create(
            &path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: patient.id,
                doctor_id: Some(doctor.id),
                notes: None,
            },
        )
        .expect("visit");
        queue_service::issue(
            &path,
            &admin,
            crate::models::queue::IssueToken {
                visit_id: visit.id,
                doctor_id: doctor.id,
                business_date: "2026-11-28".into(),
            },
        )
        .expect("token");
        let output = generate(&path, visit.id).expect("slip");
        assert!(output.is_file());
        assert!(output.file_name().unwrap().to_string_lossy().starts_with("token_"));
        std::fs::remove_file(output).ok();
        std::fs::remove_file(&path).ok();
    }
}
