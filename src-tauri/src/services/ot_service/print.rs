//! OT paper: Operative Notes (A4, the formal surgical record), Surgical Safety
//! Checklist (A4) and the OT Booking Slip (80mm PDF + ESC/POS). No prices on
//! any of them: consumables list names, quantities and lot numbers only.

use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDateTime, TimeZone, Utc};
use rusqlite::Connection;

use super::{dr, find, minutes_of};
use crate::db::{
    self,
    repositories::{doctor_repo, ot_checklist_repo, ot_extra_repo, patient_repo, settings_repo},
};
use crate::errors::AppError;
use crate::models::ot::{Checklist, Surgery};
use crate::models::patient::Patient;
use crate::models::user::SessionUser;
use crate::reports::pdf::PdfReport;
use crate::services::report_service;
use crate::services::reports::escpos_writer::EscPos;
use crate::services::reports::pdf::pdf_thermal::{receipt_path, ThermalDoc, FONT_BODY, FONT_SMALL, THERMAL_WIDTH_MM};
use crate::services::reports::thermal_style::ThermalStyle;

/// SQLite UTC stamp → local "06 Dec 2026 10:30 AM".
fn local(stamp: Option<&str>) -> String {
    stamp
        .and_then(|value| NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S").ok())
        .map(|utc| Utc.from_utc_datetime(&utc).with_timezone(&Local).format("%d %b %Y %I:%M %p").to_string())
        .unwrap_or_else(|| "—".into())
}

fn text(value: Option<&str>) -> String {
    value.filter(|value| !value.trim().is_empty()).unwrap_or("—").to_owned()
}

fn label(value: &str) -> String {
    let spaced = value.replace('_', " ");
    let mut chars = spaced.chars();
    chars.next().map(|first| first.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
}

fn patient(connection: &Connection, surgery: &Surgery) -> Result<Option<Patient>, AppError> {
    match surgery.patient_id {
        Some(id) => patient_repo::find_by_id(connection, id),
        None => Ok(None),
    }
}

fn patient_block(pdf: &mut PdfReport, surgery: &Surgery, patient: Option<&Patient>) {
    pdf.section("Patient");
    pdf.key_value_wrapped("Name", &surgery.patient_name);
    let age = patient.and_then(|p| p.age_years).map(|age| format!("{age} years"));
    pdf.key_value("Age / Sex", &format!("{} / {}", text(age.as_deref()), label(&text(patient.and_then(|p| p.gender.as_deref())))));
    pdf.key_value("CNIC", &text(patient.and_then(|p| p.cnic.as_deref())));
    pdf.key_value("Ward / bed", &text(surgery.ward_bed.as_deref()));
    pdf.key_value("Token", &text(surgery.token_label.as_deref()));
    pdf.key_value("Allergies", &text(patient.and_then(|p| p.allergies.as_deref())));
}

fn when(surgery: &Surgery) -> String {
    format!("{} {}", surgery.scheduled_date, surgery.scheduled_start.as_deref().unwrap_or(""))
}

fn team_block(pdf: &mut PdfReport, surgery: &Surgery) {
    pdf.section("Surgery");
    pdf.key_value("Date / OT", &format!("{} · {}", when(surgery), surgery.ot_room_name));
    pdf.key_value_wrapped("Procedure", &surgery.procedure_name);
    pdf.key_value("Surgeon", &dr(&surgery.primary_surgeon_name));
    pdf.key_value("Assistant", &surgery.assistant_surgeon_name.as_deref().map(dr).unwrap_or_else(|| "—".into()));
    pdf.key_value("Anesthetist", &surgery.anesthetist_name.as_deref().map(dr).unwrap_or_else(|| "—".into()));
    pdf.key_value("Scrub nurse", &text(surgery.scrub_nurse_name.as_deref()));
    pdf.key_value("Circulating nurse", &text(surgery.circulating_nurse_name.as_deref()));
    pdf.key_value("Anesthesia", &surgery.anesthesia_type.as_deref().map(label).unwrap_or_else(|| "—".into()));
}

fn build_notes(db_path: &Path, surgery_id: i64) -> Result<PdfReport, AppError> {
    let connection = db::open(db_path)?;
    let surgery = find(&connection, surgery_id)?;
    let mut pdf = report_service::branded(db_path, &format!("Operative notes - surgery {surgery_id}"), "Operative Notes")?;
    patient_block(&mut pdf, &surgery, patient(&connection, &surgery)?.as_ref());
    team_block(&mut pdf, &surgery);
    pdf.section("Pre-operative");
    pdf.key_value_wrapped("Diagnosis", &text(surgery.diagnosis.as_deref()));
    pdf.key_value_wrapped("Planned procedure", &surgery.procedure_name);
    pdf.key_value("Fitness", &surgery.fitness_status.as_deref().map(label).unwrap_or_else(|| "—".into()));
    pdf.key_value("Consent", if surgery.consent_confirmed { "Signed consent confirmed" } else { "Not confirmed" });
    pdf.key_value_wrapped("Pre-op notes", &text(surgery.pre_op_notes.as_deref()));
    pdf.section("Intra-operative");
    pdf.key_value_wrapped("Findings", &text(surgery.intra_op_findings.as_deref()));
    pdf.key_value_wrapped("Procedure performed", &text(surgery.procedure_performed.as_deref()));
    pdf.key_value_wrapped("Complications", surgery.complications.as_deref().unwrap_or("None recorded"));
    pdf.key_value("Est. blood loss", &surgery.estimated_blood_loss_ml.map(|ml| format!("{ml} ml")).unwrap_or_else(|| "—".into()));
    pdf.key_value("Started / ended", &format!("{} → {}", local(surgery.started_at.as_deref()), local(surgery.ended_at.as_deref())));
    pdf.key_value("Duration", &format!(
        "scheduled {} min · actual {}",
        surgery.scheduled_duration_minutes,
        surgery.actual_duration_minutes.map(|m| format!("{m} min")).unwrap_or_else(|| "—".into())
    ));
    let items = ot_extra_repo::consumables(&connection, surgery_id)?;
    if !items.is_empty() {
        pdf.section("Consumables and implants");
        let rows: Vec<Vec<String>> = items
            .iter()
            .map(|item| vec![
                item.name.clone(),
                item.quantity.to_string(),
                if item.is_implant { "Implant".into() } else { "Consumable".into() },
                text(item.lot_number.as_deref()),
            ])
            .collect();
        pdf.table(&["Item", "Qty", "Type", "Lot number"], &rows, &[80.0, 15.0, 30.0, 45.0]);
    }
    pdf.section("Post-operative plan");
    pdf.key_value_wrapped("Instructions / medication", &text(surgery.post_op_plan.as_deref()));
    pdf.key_value_wrapped("Diet", &text(surgery.post_op_diet.as_deref()));
    pdf.key_value_wrapped("Mobility", &text(surgery.post_op_mobility.as_deref()));
    pdf.key_value_wrapped("Drains", &text(surgery.post_op_drains.as_deref()));
    pdf.key_value_wrapped("Follow-up", &text(surgery.post_op_follow_up.as_deref()));
    pdf.note("Medications: see the prescription on this visit.");
    pdf.section("Attestation");
    let pmdc = doctor_repo::find_by_id(&connection, surgery.primary_surgeon_id)?
        .and_then(|doctor| doctor.pmdc_number)
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "—".into());
    match surgery.surgeon_signature_at.as_deref() {
        Some(stamp) => {
            pdf.paragraph(&format!("Signed by {}, PMDC {pmdc}", dr(&surgery.primary_surgeon_name)));
            pdf.paragraph(&format!("Signed at {}", local(Some(stamp))));
        }
        None => {
            pdf.paragraph(&format!("NOT SIGNED — {}, PMDC {pmdc}", dr(&surgery.primary_surgeon_name)));
            pdf.blank(8.0);
            pdf.paragraph("Signature: ______________________     Date / time: ______________________");
        }
    }
    Ok(pdf)
}

pub fn operative_notes_pdf(db_path: &Path, surgery_id: i64) -> Result<PathBuf, AppError> {
    report_service::finish_in(build_notes(db_path, surgery_id)?, "operative_notes", None)
}

pub fn operative_notes_bytes(db_path: &Path, surgery_id: i64) -> Result<Vec<u8>, AppError> {
    build_notes(db_path, surgery_id)?.into_bytes()
}

// ===== Safety checklist (A4) =====

fn phase_rows(checklist: &Checklist, phase: &str) -> Vec<(&'static str, bool)> {
    match phase {
        "signin" => vec![
            ("Patient identity confirmed", checklist.signin_patient_identity_confirmed),
            ("Surgical site confirmed / marked", checklist.signin_site_confirmed),
            ("Consent signed", checklist.signin_consent_signed),
            ("Allergies checked", checklist.signin_allergies_checked),
            ("Difficult airway / aspiration risk assessed", checklist.signin_difficult_airway_risk),
            ("Risk of >500 ml blood loss assessed", checklist.signin_blood_loss_risk),
        ],
        "timeout" => vec![
            ("Team members introduced by name and role", checklist.timeout_team_introductions),
            ("Patient name confirmed", checklist.timeout_patient_name_confirmed),
            ("Procedure and site confirmed", checklist.timeout_procedure_confirmed),
            ("Anticipated critical events reviewed", checklist.timeout_critical_events_reviewed),
            ("Essential imaging displayed (or N/A)", checklist.timeout_imaging_displayed),
            ("Antibiotic prophylaxis given in last 60 min", checklist.timeout_antibiotic_given),
        ],
        _ => vec![
            ("Procedure name recorded", checklist.signout_procedure_named),
            ("Instrument, sponge and needle counts correct", checklist.signout_instrument_count_correct),
            ("Specimen labelled (or N/A)", checklist.signout_specimen_labeled),
            ("Equipment problems addressed", checklist.signout_equipment_issues),
            ("Recovery and post-op plan reviewed", checklist.signout_recovery_plan_reviewed),
        ],
    }
}

fn build_checklist(db_path: &Path, surgery_id: i64) -> Result<PdfReport, AppError> {
    let connection = db::open(db_path)?;
    let surgery = find(&connection, surgery_id)?;
    let checklist = ot_checklist_repo::find(&connection, surgery_id)?;
    let mut pdf = report_service::branded(db_path, &format!("Surgical safety checklist - surgery {surgery_id}"), "Surgical Safety Checklist")?;
    patient_block(&mut pdf, &surgery, patient(&connection, &surgery)?.as_ref());
    pdf.key_value_wrapped("Procedure", &format!("{} · {} · {}", surgery.procedure_name, when(&surgery), surgery.ot_room_name));
    let phases = [
        ("signin", "Sign-in (before induction of anaesthesia)", &checklist.signin_completed_at, &checklist.signin_completed_by_name, &checklist.signin_override_reason),
        ("timeout", "Time-out (before skin incision)", &checklist.timeout_completed_at, &checklist.timeout_completed_by_name, &checklist.timeout_override_reason),
        ("signout", "Sign-out (before the patient leaves the OT)", &checklist.signout_completed_at, &checklist.signout_completed_by_name, &checklist.signout_override_reason),
    ];
    for (phase, title, at, by, override_reason) in phases {
        pdf.section(title);
        let rows: Vec<Vec<String>> = phase_rows(&checklist, phase)
            .into_iter()
            .map(|(item, on)| vec![if on { "[X]".into() } else { "[  ]".into() }, item.to_owned()])
            .collect();
        pdf.table(&["", "Item"], &rows, &[14.0, 156.0]);
        pdf.key_value("Completed", &match at.as_deref() {
            Some(stamp) => format!("{} by {}", local(Some(stamp)), by.as_deref().unwrap_or("—")),
            None => "Not completed".into(),
        });
        if let Some(reason) = override_reason.as_deref() {
            pdf.key_value_wrapped("EMERGENCY OVERRIDE", reason);
        }
    }
    if let Some(notes) = checklist.notes.as_deref() {
        pdf.key_value_wrapped("Notes", notes);
    }
    pdf.blank(10.0);
    pdf.paragraph("Surgeon: ________________   Anaesthetist: ________________   Nurse: ________________");
    Ok(pdf)
}

pub fn checklist_pdf(db_path: &Path, surgery_id: i64) -> Result<PathBuf, AppError> {
    report_service::finish_in(build_checklist(db_path, surgery_id)?, "surgical_checklist", None)
}

pub fn checklist_bytes(db_path: &Path, surgery_id: i64) -> Result<Vec<u8>, AppError> {
    build_checklist(db_path, surgery_id)?.into_bytes()
}

// ===== Booking slip (80mm) =====

struct Slip {
    hospital: String,
    lines: Vec<String>,
    instructions: Vec<String>,
}

fn clock(minutes: i64) -> String {
    let minutes = minutes.rem_euclid(1440);
    let (hours, mins) = (minutes / 60, minutes % 60);
    let (twelve, suffix) = match hours {
        0 => (12, "AM"),
        1..=11 => (hours, "AM"),
        12 => (12, "PM"),
        _ => (hours - 12, "PM"),
    };
    format!("{twelve}:{mins:02} {suffix}")
}

fn slip(db_path: &Path, surgery_id: i64) -> Result<Slip, AppError> {
    let connection = db::open(db_path)?;
    let surgery = find(&connection, surgery_id)?;
    if surgery.status == "cancelled" {
        return Err(super::domain("SURGERY_CANCELLED", "This surgery was cancelled"));
    }
    let settings = super::load_settings(&connection)?;
    let hospital = settings_repo::get(&connection, "hospital.name")?
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "Bismi Complex Hospital".into());
    let start = surgery.scheduled_start.as_deref().and_then(minutes_of);
    let time = start.map(clock).unwrap_or_else(|| "—".into());
    let mut lines = vec![
        format!("Patient: {}", surgery.patient_name),
        format!("Procedure: {}", surgery.procedure_name),
        format!("Date: {}   Time: {time}", surgery.scheduled_date),
        format!("OT: {}", surgery.ot_room_name),
        format!("Surgeon: {}", dr(&surgery.primary_surgeon_name)),
    ];
    if let Some(token) = surgery.token_label.as_deref() {
        lines.insert(1, format!("Token: {token}"));
    }
    let mut instructions = Vec::new();
    if let Some(start) = start {
        instructions.push(format!(
            "Report {} hours before surgery ({}).",
            settings.report_hours_before,
            clock(start - settings.report_hours_before * 60)
        ));
        if settings.npo_hours > 0 {
            instructions.push(format!("NPO (no food/drink) from {} ({} hours before).", clock(start - settings.npo_hours * 60), settings.npo_hours));
        }
    }
    Ok(Slip { hospital, lines, instructions })
}

fn build_slip(slip: &Slip) -> ThermalDoc {
    let mut doc = ThermalDoc::new(THERMAL_WIDTH_MM);
    doc.draw_centered(&slip.hospital, FONT_SMALL, false);
    doc.draw_centered("OT BOOKING SLIP", 10.0, true);
    doc.draw_dashed_divider();
    for line in &slip.lines {
        doc.draw_paragraph(line, FONT_BODY);
    }
    doc.draw_dashed_divider();
    for line in &slip.instructions {
        doc.draw_bold_paragraph(line, FONT_BODY);
    }
    doc.draw_dashed_divider();
    doc
}

pub fn booking_slip_pdf(db_path: &Path, surgery_id: i64) -> Result<PathBuf, AppError> {
    let path = receipt_path(db_path, "ot_booking", surgery_id)?;
    build_slip(&slip(db_path, surgery_id)?).save(&path)?;
    Ok(path)
}

pub fn booking_slip_bytes(db_path: &Path, surgery_id: i64) -> Result<Vec<u8>, AppError> {
    build_slip(&slip(db_path, surgery_id)?).into_bytes()
}

fn booking_slip_escpos(db_path: &Path, surgery_id: i64) -> Result<Vec<u8>, AppError> {
    let slip = slip(db_path, surgery_id)?;
    let style = ThermalStyle::from_connection(&db::open(db_path)?)?;
    let mut out = EscPos::styled(style);
    out.align(1);
    out.fitted_line(&slip.hospital);
    out.bold(true);
    out.line("OT BOOKING SLIP");
    out.bold(false);
    out.align(0);
    out.rule('-');
    for line in &slip.lines {
        out.paragraph(line);
    }
    out.rule('-');
    out.bold(true);
    for line in &slip.instructions {
        out.paragraph(line);
    }
    out.bold(false);
    out.rule('-');
    Ok(out.finish())
}

/// Desktop host: ESC/POS straight to the token-slip thermal printer.
pub fn print_booking_slip(db_path: &Path, surgery_id: i64, actor: &SessionUser) -> Result<(), AppError> {
    let bytes = booking_slip_escpos(db_path, surgery_id)?;
    let printer = crate::services::settings_service::thermal_printer_name(db_path)?;
    crate::services::raw_print::print_to(&bytes, printer.as_deref())?;
    crate::services::audit_service::record(db_path, "print.ot_booking_slip", "surgery", Some(&surgery_id.to_string()),
        &format!("Printed OT booking slip for surgery {surgery_id}"), Some(&actor.username))
}
