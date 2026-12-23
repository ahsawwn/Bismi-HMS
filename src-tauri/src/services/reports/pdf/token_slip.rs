//! 80mm token slip. The desk prints raw ESC/POS bytes; the PDF remains the
//! fallback for LAN clients and manual printing.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, Utc};
use rusqlite::Connection;

use crate::db::{
    self,
    repositories::{doctor_repo, patient_repo, settings_repo, shift_repo, token_repo, visit_repo},
};
use crate::errors::AppError;
use crate::reports::pdf::format_pkr;
use crate::services::reports::escpos_receipt;
use crate::services::reports::html_receipt::{self, TokenReceipt};
use crate::services::reports::pdf::pdf_thermal::{
    receipt_path, ThermalDoc, FONT_BODY, FONT_SMALL, THERMAL_WIDTH_MM,
};
use crate::services::reports::thermal_style::ThermalStyle;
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
    let document = build(&connection, visit_id)?.with_credit(crate::services::branding_service::credit_in(&connection)?);
    let path = receipt_path(db_path, "token", visit_id)?;
    document.save(&path)?;
    Ok(path)
}

/// Bytes for authenticated LAN clients; no server-local path is exposed.
pub fn bytes(db_path: &Path, visit_id: i64) -> Result<Vec<u8>, AppError> {
    let connection = db::open(db_path)?;
    build(&connection, visit_id)?.with_credit(crate::services::branding_service::credit_in(&connection)?).into_bytes()
}

/// Premium HTML kept for manual side-by-side verification of the 80mm layout.
#[allow(dead_code)]
pub fn html(db_path: &Path, visit_id: i64) -> Result<String, AppError> {
    Ok(html_receipt::token_html(&model(
        &db::open(db_path)?,
        visit_id,
    )?))
}

/// Raw hybrid logo/text stream for the default 80mm printer.
pub fn escpos(db_path: &Path, visit_id: i64) -> Result<Vec<u8>, AppError> {
    let connection = db::open(db_path)?;
    let style = ThermalStyle::from_connection(&connection)?;
    Ok(escpos_receipt::token_bytes_with_style(
        &model(&connection, visit_id)?,
        style,
    ))
}

fn model(connection: &Connection, visit_id: i64) -> Result<TokenReceipt, AppError> {
    let visit = visit_repo::find_summary(connection, visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
    let token =
        token_repo::find_by_visit(connection, visit_id)?.ok_or_else(|| AppError::Domain {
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
    let footer = setting("print.thermal_footer_message")?.replace("\\n", "\n");
    Ok(TokenReceipt {
        hospital: setting("hospital.name")?,
        address: setting("hospital.address")?,
        phone: setting("hospital.phone")?,
        token: token.token_label,
        date: display_date(&token.business_date),
        time: display_time(token.called_at.as_deref().or(Some(&token.created_at))),
        patient: token.patient_name,
        cnic: patient
            .as_ref()
            .and_then(|value| value.cnic.as_deref())
            .unwrap_or("no CNIC")
            .to_owned(),
        patient_phone: patient
            .as_ref()
            .and_then(|value| value.phone.as_deref())
            .or(visit.patient_phone.as_deref())
            .unwrap_or("-")
            .to_owned(),
        doctor: doctor.name,
        specialty: doctor.specialty.filter(|value| !value.is_empty()),
        shift: shift.map(|value| value.shift_type),
        fee: format_pkr(doctor.default_fee_paise),
        footer: if footer.trim().is_empty() {
            "Kindly keep this slip safe.".to_owned()
        } else {
            footer
        },
    })
}

/// The token number is the one thing read from across the waiting room.
const TOKEN_SIZE: f32 = 48.0;

fn build(connection: &Connection, visit_id: i64) -> Result<ThermalDoc, AppError> {
    let r = model(connection, visit_id)?;
    let mut doc = ThermalDoc::new(THERMAL_WIDTH_MM);
    // Thermal paper is not letterhead: the hospital name only, 8 pt gray.
    doc.draw_hospital_name(if r.hospital.trim().is_empty() {
        "Bismi Complex Hospital"
    } else {
        &r.hospital
    });

    doc.draw_section("Your token");
    doc.draw_emphasis(&r.token, TOKEN_SIZE, true);
    doc.draw_row("Date", &r.date, FONT_SMALL, false);
    doc.draw_row("Time", &r.time, FONT_SMALL, false);
    doc.draw_section("Patient");
    doc.draw_label_value("Name", &r.patient, FONT_BODY);
    doc.draw_row("CNIC", &r.cnic, FONT_SMALL, false);
    doc.draw_row("Phone", &r.patient_phone, FONT_SMALL, false);
    doc.draw_section("Consultant");
    doc.draw_label_value("Doctor", &r.doctor, FONT_BODY);
    if let Some(specialty) = r.specialty.as_deref() {
        doc.draw_paragraph(specialty, FONT_SMALL);
    }
    if let Some(shift) = r.shift.as_deref() {
        doc.draw_row("Shift", shift, FONT_SMALL, false);
    }
    doc.draw_row("Consultation fee", &r.fee, FONT_BODY, true);

    doc.draw_solid_divider();
    doc.blank(0.5);
    doc.draw_centered("Please wait until called.", FONT_BODY, true);
    for line in r.footer.lines() {
        doc.draw_centered(line, FONT_SMALL, false);
    }
    doc.draw_double_divider();
    Ok(doc)
}

pub(crate) fn display_date(value: &str) -> String {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map(|date| date.format("%d-%b-%Y").to_string())
        .unwrap_or_else(|_| value.to_owned())
}

/// Database stamps are UTC ("2026-12-24 01:35:00" or RFC 3339); slips show local time.
pub(crate) fn local_stamp(value: &str) -> Option<DateTime<Local>> {
    value
        .parse::<DateTime<Utc>>()
        .ok()
        .or_else(|| {
            NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S")
                .ok()
                .map(|utc| utc.and_utc())
        })
        .map(|utc| utc.with_timezone(&Local))
}

pub(crate) fn display_time(value: Option<&str>) -> String {
    let Some(value) = value else {
        return "-".into();
    };
    local_stamp(value).map_or_else(|| value.to_owned(), |local| local.format("%H:%M").to_string())
}

/// The local calendar day of a UTC stamp: before 5 am it is not the UTC day.
pub(crate) fn display_day(value: &str) -> String {
    local_stamp(value).map_or_else(|| value.to_owned(), |local| local.format("%d-%b-%Y").to_string())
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
    use crate::services::{
        doctor_service, patient_service, queue_service, shift_service, visit_service,
    };

    use super::*;

    fn test_db() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-token-slip-{nanos}.db"))
    }

    #[test]
    fn utc_stamps_print_as_local_time_and_day() {
        let local = Local::now().date_naive().and_hms_opt(2, 15, 0).expect("time");
        let utc = local.and_local_timezone(Local).unwrap().with_timezone(&Utc);
        for stamp in [utc.format("%Y-%m-%d %H:%M:%S").to_string(), utc.to_rfc3339()] {
            assert_eq!(display_time(Some(&stamp)), "02:15");
            assert_eq!(display_day(&stamp), local.format("%d-%b-%Y").to_string());
        }
    }

    #[test]
    fn builds_a_token_slip_after_issue() {
        let path = test_db();
        db::run_migrations(&path).expect("migrations");
        let admin = SessionUser::test(Role::Admin, None);
        let doctor = doctor_service::create(
            &path,
            CreateDoctor {
                name: "Dr Ahmed Khan".into(),
                specialty: Some("General Medicine".into()),
                default_fee_paise: 50_000,
                specialty_detail: None,
            },
        )
        .expect("doctor");
        doctor_service::set_duty(
            &path,
            &crate::services::events::EventBus::new(),
            &admin,
            doctor.id,
            true,
            None,
        )
        .expect("duty");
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
        crate::reports::pdf::keep_sample("token_80mm", &bytes(&path, visit.id).expect("bytes"));
        assert!(output
            .file_name()
            .unwrap()
            .to_string_lossy()
            .starts_with("token_"));
        std::fs::remove_file(output).ok();
        std::fs::remove_file(&path).ok();
    }
}
