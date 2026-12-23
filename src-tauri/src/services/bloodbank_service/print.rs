//! Blood bank paper: Cross Match Report (A4), Blood Issue Slip (80mm, PDF and
//! ESC/POS for the token-slip printer) and Transfusion Record (A4). No prices.

use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDateTime, TimeZone, Utc};
use rusqlite::Connection;

use super::{compat, requests};
use crate::db::{
    self,
    repositories::{cross_match_repo, donor_screening_repo, patient_repo, settings_repo},
};
use crate::errors::AppError;
use crate::models::bloodbank::{BloodRequest, CrossMatch, DonorScreening, TransfusionVitals};
use crate::models::patient::Patient;
use crate::reports::pdf::PdfReport;
use crate::services::report_service;
use crate::services::reports::escpos_writer::EscPos;
use crate::services::reports::pdf::pdf_thermal::{receipt_path, ThermalDoc, FONT_BODY, THERMAL_WIDTH_MM};
use crate::services::reports::thermal_style::ThermalStyle;

pub const ISSUE_WARNING: &str = "Administer within 4 hours of issue. Do not refrigerate after issue.";

/// SQLite UTC stamp → local "06-Dec-2026 10:30".
fn local(stamp: Option<&str>) -> String {
    stamp
        .and_then(|value| NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S").ok())
        .map(|utc| Utc.from_utc_datetime(&utc).with_timezone(&Local).format("%d-%b-%Y %H:%M").to_string())
        .unwrap_or_else(|| "—".into())
}

fn text(value: Option<&str>) -> String {
    value.filter(|value| !value.trim().is_empty()).unwrap_or("—").to_owned()
}

fn patient(connection: &Connection, request: &BloodRequest) -> Result<Option<Patient>, AppError> {
    match request.patient_id {
        Some(id) => patient_repo::find_by_id(connection, id),
        None => Ok(None),
    }
}

fn vitals_line(vitals: Option<&TransfusionVitals>) -> String {
    let Some(vitals) = vitals else { return "—".into() };
    [
        vitals.temp.map(|value| format!("Temp {value:.1} °C")),
        vitals.bp.clone().map(|value| format!("BP {value}")),
        vitals.pulse.map(|value| format!("Pulse {value}/min")),
        vitals.spo2.map(|value| format!("SpO2 {value}%")),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join("   ")
}

fn hb_text(value: Option<f64>) -> String {
    value.map(|v| format!("{v:.1} g/dL")).unwrap_or_else(|| "—".into())
}

fn patient_block(pdf: &mut PdfReport, request: &BloodRequest, patient: Option<&Patient>, patient_hb: Option<f64>, patient_hb_source: Option<&str>) {
    pdf.section("Patient");
    pdf.key_value_wrapped("Name", &request.patient_name);
    let age = patient.and_then(|p| p.age_years).map(|age| format!("{age} years"));
    pdf.key_value(
        "Age / Sex",
        &format!("{} / {}", text(age.as_deref()), text(patient.and_then(|p| p.gender.as_deref()))),
    );
    pdf.key_value("Blood group", &text(request.patient_blood_group.as_deref()));
    pdf.key_value("CNIC", &text(patient.and_then(|p| p.cnic.as_deref())));
    // Only the Cross-Match Report passes a source; the Transfusion Record
    // has no HB row.
    if let Some(source) = patient_hb_source {
        let hgb = match source {
            "manual" => format!("{} (entered manually)", hb_text(patient_hb)),
            "missing" => "— (no recent result; enter manually before transfusion)".into(),
            _ => hb_text(patient_hb),
        };
        pdf.key_value("Patient HGB", &hgb);
    }
}

/// hbsag/anti_hcv/hiv/typhidot/vdrl: reactive/non_reactive/pending. mp:
/// positive/negative/pending. `—` marks a field the bench has not entered.
fn marker_text(value: Option<&str>) -> String {
    match value {
        Some("reactive") => "REACTIVE".into(),
        Some("non_reactive") => "Non-reactive".into(),
        Some("positive") => "POSITIVE".into(),
        Some("negative") => "Negative".into(),
        Some("pending") => "Pending".into(),
        _ => "—".into(),
    }
}

fn request_block(pdf: &mut PdfReport, request: &BloodRequest) {
    pdf.section("Request");
    pdf.key_value("Request", &format!("#{} · {} unit(s) {}", request.id, request.units_requested, compat::component_label(&request.component)));
    pdf.key_value("Urgency", &request.urgency);
    pdf.key_value_wrapped("Indication", &text(request.indication.as_deref()));
    pdf.key_value("Requested by", &format!("{} · {}", request.requested_by_name, local(Some(&request.requested_at))));
}

/// Two blank signature lines, signed by hand on the printed copy.
fn signatures(pdf: &mut PdfReport, first: &str, second: &str) {
    pdf.signatures(&[("", first), ("", second)]);
}

fn build_crossmatch(db_path: &Path, request_id: i64) -> Result<PdfReport, AppError> {
    let connection = db::open(db_path)?;
    let request = requests::find(&connection, request_id)?;
    let mut cross_matches = cross_match_repo::for_request(&connection, request_id)?;

    // First-report snapshot of each unit's donor HB, for report stability
    // (DO-NOT list: never let an unscreened unit's report error out instead
    // of showing a "not recorded" placeholder).
    let screenings: Vec<Option<DonorScreening>> = cross_matches
        .iter()
        .map(|row| donor_screening_repo::find_by_unit(&connection, row.blood_unit_id))
        .collect::<Result<Vec<_>, _>>()?;
    for (row, screening) in cross_matches.iter_mut().zip(screenings.iter()) {
        if let (None, Some(screening)) = (row.donor_hb, screening) {
            if let Some(hb) = screening.hb {
                cross_match_repo::snapshot_donor_hb(&connection, row.id, hb)?;
                row.donor_hb = Some(hb);
            }
        }
    }

    let patient_hb = cross_matches.first().and_then(|row| row.patient_hb);
    let patient_hb_source = cross_matches.first().and_then(|row| row.patient_hb_source.as_deref());

    let any_reactive = screenings.iter().filter_map(Option::as_ref).any(DonorScreening::is_reactive);
    let any_unscreened = screenings.iter().any(|screening| screening.is_none());
    let all_clear = !cross_matches.is_empty() && !any_reactive && !any_unscreened;

    let mut pdf = report_service::branded(db_path, &format!("Cross match report - request {request_id}"), "Cross Match Report")?;
    // Clinical/legal document: no developer credit (branding_service::EXCLUDED_KINDS).
    pdf.set_credit(None);
    if any_reactive {
        pdf.safety_banner(false, "REACTIVE — DO NOT TRANSFUSE");
    }
    patient_block(&mut pdf, &request, patient(&connection, &request)?.as_ref(), patient_hb, patient_hb_source);
    request_block(&mut pdf, &request);
    pdf.section("Cross match");
    let rows: Vec<Vec<String>> = cross_matches
        .iter()
        .map(|row| {
            vec![
                row.bag_number.clone(),
                row.unit_blood_group.clone(),
                row.expiry_on.clone(),
                row.method.clone().unwrap_or_default().replace('_', " "),
                if row.released_at.is_some() { format!("{} (released)", row.compatibility) } else { row.compatibility.to_uppercase() },
                format!("{}\n{}", row.cross_matched_by_name, local(Some(&row.cross_matched_at))),
                match &row.verified_by_name {
                    Some(name) => format!("{name}\n{}", local(row.verified_at.as_deref())),
                    None => "Not verified".into(),
                },
            ]
        })
        .collect();
    pdf.table(&["Bag #", "Group", "Expiry", "Method", "Result", "Cross-matched by", "Verified by"], &rows,
        &[22.0, 12.0, 18.0, 18.0, 22.0, 30.0, 30.0]);

    pdf.section("Donor screening");
    let screening_rows: Vec<Vec<String>> = cross_matches
        .iter()
        .zip(screenings.iter())
        .map(|(row, screening)| match screening {
            None => vec![row.bag_number.clone(), "Screening not recorded".into(), "—".into(), "—".into(), "—".into(), "—".into(), "—".into(), "—".into()],
            Some(s) => vec![
                row.bag_number.clone(),
                hb_text(s.hb),
                marker_text(s.hbsag.as_deref()),
                marker_text(s.anti_hcv.as_deref()),
                marker_text(s.hiv.as_deref()),
                marker_text(s.typhidot.as_deref()),
                marker_text(s.vdrl.as_deref()),
                marker_text(s.mp.as_deref()),
            ],
        })
        .collect();
    pdf.table(&["Bag #", "Donor HGB", "HBsAg", "Anti-HCV", "HIV", "Typhidot", "VDRL", "MP"], &screening_rows,
        &[18.0, 20.0, 22.0, 22.0, 18.0, 22.0, 18.0, 18.0]);

    if all_clear {
        pdf.safety_banner(true, "Screening clear — safe to transfuse");
    }
    signatures(&mut pdf, "Lab technician", "Senior verifier");
    Ok(pdf)
}

pub fn crossmatch_report(db_path: &Path, request_id: i64) -> Result<PathBuf, AppError> {
    report_service::finish_in(build_crossmatch(db_path, request_id)?, "crossmatch_report", None)
}

pub fn crossmatch_report_bytes(db_path: &Path, request_id: i64) -> Result<Vec<u8>, AppError> {
    build_crossmatch(db_path, request_id)?.into_bytes()
}

#[cfg(test)]
pub(super) fn crossmatch_report_text(db_path: &Path, request_id: i64) -> Result<Vec<String>, AppError> {
    let mut pdf = build_crossmatch(db_path, request_id)?;
    pdf.finish_for_test();
    Ok(pdf.captured_text().to_vec())
}

// ===== Issue slip (80mm) =====

struct Slip {
    hospital: String,
    request: BloodRequest,
    ward_bed: Option<String>,
    units: Vec<CrossMatch>,
    issued_by: String,
}

fn slip(db_path: &Path, request_id: i64) -> Result<Slip, AppError> {
    let connection = db::open(db_path)?;
    let request = requests::find(&connection, request_id)?;
    let units: Vec<CrossMatch> = cross_match_repo::for_request(&connection, request_id)?
        .into_iter()
        .filter(|row| row.released_at.is_none() && matches!(row.unit_status.as_str(), "issued" | "transfused"))
        .collect();
    if units.is_empty() {
        return Err(super::domain("NOTHING_ISSUED", "No unit has been issued on this request"));
    }
    let issued_by = cross_match_repo::last_issuer(&connection, request_id)?
        .map(|(name, stamp)| format!("{name} · {}", local(Some(&stamp))))
        .unwrap_or_default();
    let hospital = settings_repo::get(&connection, "hospital.name")?.filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "Bismi Complex Hospital".into());
    Ok(Slip { hospital, ward_bed: cross_match_repo::visit_ward_bed(&connection, request.visit_id)?, request, units, issued_by })
}

fn slip_lines(slip: &Slip) -> Vec<String> {
    let mut lines = vec![format!("Patient: {}", slip.request.patient_name)];
    lines.push(format!(
        "Token: {}   Group: {}",
        text(slip.request.token_label.as_deref()),
        text(slip.request.patient_blood_group.as_deref())
    ));
    lines.push(format!("Ward/bed: {}", text(slip.ward_bed.as_deref())));
    lines
}

fn unit_line(unit: &CrossMatch) -> String {
    format!("Bag {} · {} {} · exp {}", unit.bag_number, unit.unit_blood_group, compat::component_label(&unit.component), unit.expiry_on)
}

fn build_slip(slip: &Slip) -> ThermalDoc {
    let mut doc = ThermalDoc::new(THERMAL_WIDTH_MM);
    doc.draw_hospital_name(&slip.hospital);
    doc.draw_centered("BLOOD ISSUE SLIP", 10.0, true);
    doc.draw_dashed_divider();
    for line in slip_lines(slip) {
        doc.draw_paragraph(&line, FONT_BODY);
    }
    doc.draw_dashed_divider();
    for unit in &slip.units {
        doc.draw_bold_paragraph(&unit_line(unit), 9.0);
    }
    doc.draw_dashed_divider();
    doc.draw_paragraph(&format!("Issued by: {}", slip.issued_by), FONT_BODY);
    // The warning is the slip's banner: bold, framed by solid rules.
    doc.blank(1.0);
    doc.draw_solid_divider();
    doc.draw_bold_paragraph(ISSUE_WARNING, 9.0);
    doc.blank(2.0);
    doc.draw_solid_divider();
    doc
}

pub fn issue_slip_pdf(db_path: &Path, request_id: i64) -> Result<PathBuf, AppError> {
    let path = receipt_path(db_path, "blood_issue", request_id)?;
    build_slip(&slip(db_path, request_id)?).save(&path)?;
    Ok(path)
}

pub fn issue_slip_bytes(db_path: &Path, request_id: i64) -> Result<Vec<u8>, AppError> {
    build_slip(&slip(db_path, request_id)?).into_bytes()
}

pub fn issue_slip_escpos(db_path: &Path, request_id: i64) -> Result<Vec<u8>, AppError> {
    let slip = slip(db_path, request_id)?;
    let style = ThermalStyle::from_connection(&db::open(db_path)?)?;
    let mut out = EscPos::styled(style);
    out.align(1);
    out.fitted_line(&slip.hospital);
    out.bold(true);
    out.line("BLOOD ISSUE SLIP");
    out.bold(false);
    out.align(0);
    out.rule('-');
    for line in slip_lines(&slip) {
        out.paragraph(&line);
    }
    out.rule('-');
    out.bold(true);
    for unit in &slip.units {
        out.paragraph(&unit_line(unit));
    }
    out.bold(false);
    out.rule('-');
    out.paragraph(&format!("Issued by: {}", slip.issued_by));
    out.bold(true);
    out.paragraph(ISSUE_WARNING);
    out.bold(false);
    out.rule('-');
    Ok(out.finish())
}

// ===== Transfusion record (A4) =====

fn build_transfusion(db_path: &Path, transfusion_id: i64) -> Result<PdfReport, AppError> {
    let connection = db::open(db_path)?;
    let transfusion = cross_match_repo::find_transfusion(&connection, transfusion_id)?
        .ok_or_else(|| AppError::NotFound(format!("transfusion {transfusion_id}")))?;
    let request = requests::find(&connection, transfusion.blood_request_id)?;
    let mut pdf = report_service::branded(db_path, &format!("Transfusion record {transfusion_id}"), "Transfusion Record")?;
    // Clinical/legal document: no developer credit (branding_service::EXCLUDED_KINDS).
    pdf.set_credit(None);
    patient_block(&mut pdf, &request, patient(&connection, &request)?.as_ref(), None, None);
    pdf.section("Unit");
    pdf.key_value("Request", &format!("#{} · {} ({})", request.id, compat::component_label(&request.component), request.urgency));
    pdf.key_value("Bag", &format!("{} · {} {}", transfusion.bag_number, transfusion.blood_group, compat::component_label(&transfusion.component)));
    pdf.section("Transfusion");
    pdf.key_value("Started", &format!("{} · {}", local(Some(&transfusion.started_at)), transfusion.started_by_name));
    pdf.key_value_wrapped("Pre-vitals", &vitals_line(transfusion.pre_vitals.as_ref()));
    pdf.key_value("Ended", &match transfusion.ended_at.as_deref() {
        Some(stamp) => format!("{} · {}", local(Some(stamp)), transfusion.ended_by_name.clone().unwrap_or_default()),
        None => "In progress".into(),
    });
    pdf.key_value_wrapped("Post-vitals", &vitals_line(transfusion.post_vitals.as_ref()));
    pdf.key_value("Reaction", transfusion.reaction.as_deref().unwrap_or("None"));
    if let Some(details) = transfusion.reaction_details.as_deref() {
        pdf.key_value_wrapped("Reaction details", details);
    }
    if let Some(notes) = transfusion.notes.as_deref() {
        pdf.key_value_wrapped("Notes", notes);
    }
    signatures(&mut pdf, "Nurse", "Doctor");
    Ok(pdf)
}

pub fn transfusion_record(db_path: &Path, transfusion_id: i64) -> Result<PathBuf, AppError> {
    report_service::finish_in(build_transfusion(db_path, transfusion_id)?, "transfusion_record", None)
}

pub fn transfusion_record_bytes(db_path: &Path, transfusion_id: i64) -> Result<Vec<u8>, AppError> {
    build_transfusion(db_path, transfusion_id)?.into_bytes()
}

/// Desktop host: ESC/POS straight to the token-slip thermal printer.
pub fn print_issue_slip(db_path: &Path, request_id: i64, actor: &crate::models::user::SessionUser) -> Result<(), AppError> {
    let bytes = issue_slip_escpos(db_path, request_id)?;
    let (_, printer) = crate::services::printer_service::check_before_print(db_path, "blood_issue_slip")?;
    crate::services::raw_print::print_to(&bytes, Some(&printer))?;
    crate::services::audit_service::record(db_path, "print.blood_issue_slip", "blood_request",
        Some(&request_id.to_string()), &format!("Printed blood issue slip for request {request_id}"), Some(&actor.username))
}
