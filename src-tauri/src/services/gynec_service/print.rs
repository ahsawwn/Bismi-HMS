//! Ultrasound Report (A4, printpdf). The top 55 mm stay blank for the
//! pre-printed letterhead. Up to two images are embedded. No prices.

use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDateTime, TimeZone, Utc};

use super::{biometry, images, prescription::scan_label, ultrasound::find, validate};
use crate::db::{self, repositories::{doctor_repo, patient_repo, user_repo}};
use crate::errors::AppError;
use crate::models::gynec::UltrasoundReport;
use crate::reports::pdf::PdfReport;
use crate::services::report_service;

fn local(stamp: Option<&str>) -> String {
    stamp
        .and_then(|value| NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S").ok())
        .map(|utc| Utc.from_utc_datetime(&utc).with_timezone(&Local).format("%d-%b-%Y %H:%M").to_string())
        .unwrap_or_else(|| stamp.unwrap_or("—").to_owned())
}

fn text(value: Option<&str>) -> String {
    value.filter(|v| !v.trim().is_empty()).unwrap_or("—").to_owned()
}

fn num(value: Option<f64>, unit: &str) -> String {
    value.map(|v| format!("{v:.1} {unit}").replace(".0 ", " ")).unwrap_or_else(|| "—".into())
}

fn biometry_rows(r: &UltrasoundReport) -> Vec<Vec<String>> {
    let v = &r.values;
    let measure = |label: &str, kind: &str, value: Option<f64>| {
        let ga = value.and_then(|mm| biometry::ga_weeks(kind, mm)).map(biometry::weeks_label);
        vec![label.to_owned(), num(value, "mm"), ga.unwrap_or_else(|| "—".into())]
    };
    let mut rows = vec![
        measure("BPD (biparietal diameter)", "bpd", v.bpd_mm),
        measure("HC (head circumference)", "hc", v.hc_mm),
        measure("AC (abdominal circumference)", "ac", v.ac_mm),
        measure("FL (femur length)", "fl", v.fl_mm),
    ];
    let percentile = match (v.efw_grams, v.gestational_age_weeks) {
        (Some(efw), Some(weeks)) => biometry::efw_percentile(efw, weeks, v.gestational_age_days.unwrap_or(0))
            .map(|p| format!("~{p}th centile (Hadlock)")),
        _ => None,
    };
    rows.push(vec!["EFW (estimated fetal weight)".into(),
        v.efw_grams.map(|g| format!("{g} g")).unwrap_or_else(|| "—".into()), percentile.unwrap_or_else(|| "—".into())]);
    rows.push(vec!["AFI (amniotic fluid index)".into(), num(v.afi_cm, "cm"), "—".into()]);
    rows.retain(|row| row[1] != "—");
    rows
}

fn build(db_path: &Path, id: i64) -> Result<PdfReport, AppError> {
    let conn = db::open(db_path)?;
    let r = find(&conn, id)?;
    let v = &r.values;
    let patient = patient_repo::find_by_id(&conn, v.patient_id)?;
    let mut pdf = PdfReport::new(&format!("Ultrasound report {id}"))?;
    pdf.set_credit(crate::services::branding_service::credit_in(&conn)?);
    pdf.title("Ultrasound Report");
    pdf.summary_card(&[
        ("Patient", format!("{} · MRN {}", r.patient_name, v.patient_id)),
        ("Age / Sex", format!("{} / {}", patient.as_ref().and_then(|p| p.age_years).map(|a| format!("{a} years")).unwrap_or_else(|| "—".into()),
            text(patient.as_ref().and_then(|p| p.gender.as_deref())))),
        ("CNIC", text(patient.as_ref().and_then(|p| p.cnic.as_deref()))),
    ]);
    pdf.section("Scan");
    pdf.key_value("Date", &local(v.scan_date.as_deref()));
    pdf.key_value("Type", &scan_label(&v.scan_type));
    if let Some(weeks) = v.gestational_age_weeks {
        pdf.key_value("Gestation", &format!("{weeks}w {}d", v.gestational_age_days.unwrap_or(0)));
    }
    pdf.key_value_wrapped("Referral reason", &text(v.referral_reason.as_deref()));
    if validate::is_obstetric(&v.scan_type) {
        pdf.section("Fetus");
        pdf.key_value("Number of fetuses", &v.number_of_fetuses.unwrap_or(1).to_string());
        pdf.key_value("Presentation", &text(v.fetal_presentation.as_deref()));
        pdf.key_value("Fetal heart rate", &v.fetal_heart_rate.map(|b| format!("{b} bpm")).unwrap_or_else(|| "—".into()));
        let rows = biometry_rows(&r);
        if !rows.is_empty() {
            pdf.section("Biometry");
            pdf.table(&["Measurement", "Value", "Corresponds to"], &rows, &[3.0, 1.4, 2.0]);
            pdf.note("Gestational ages and centile are Hadlock estimates, shown for reference only.");
        }
        pdf.section("Placenta and liquor");
        pdf.key_value("Placenta", &format!("{} · grade {}", text(v.placenta_position.as_deref()), text(v.placenta_grade.as_deref())));
        pdf.key_value("Amniotic fluid", &num(v.afi_cm, "cm (AFI)"));
    } else {
        pdf.section("Pelvis");
        pdf.key_value_wrapped("Uterus", &text(v.uterus_size.as_deref()));
        pdf.key_value_wrapped("Ovaries", &text(v.ovaries_findings.as_deref()));
        pdf.key_value("Free fluid", if v.free_fluid { "Present" } else { "Not seen" });
    }
    pdf.section("Findings");
    pdf.paragraph_wrapped(&text(v.findings.as_deref()));
    pdf.section("Impression");
    pdf.paragraph_wrapped(&text(v.impression.as_deref()).to_uppercase());
    let pictures: Vec<Vec<u8>> = r.image_paths.iter().take(2)
        .filter_map(|path| images::read_image(db_path, path).map(|(bytes, _)| bytes))
        .collect();
    if !pictures.is_empty() {
        pdf.section("Images");
        pdf.image_row(&pictures, 60.0);
    }
    let signer = conn.query_row("SELECT signed_by FROM ultrasound_reports WHERE id = ?1", [id], |row| row.get::<_, Option<i64>>(0))?;
    let doctor = signer
        .map(|user| user_repo::find_by_id(&conn, user))
        .transpose()?
        .flatten()
        .and_then(|user| user.doctor_id)
        .map(|doctor| doctor_repo::find_by_id(&conn, doctor))
        .transpose()?
        .flatten();
    let name = doctor.as_ref().map(|d| d.name.clone()).or(r.signed_by_name.clone()).or(r.performed_by_name.clone()).unwrap_or_default();
    match r.signed_at.as_deref() {
        Some(stamp) => pdf.note(&format!("Signed {}", local(Some(stamp)))),
        None => pdf.status_badge("DRAFT — NOT SIGNED", false),
    }
    let pmdc = doctor.as_ref().and_then(|d| d.pmdc_number.clone()).filter(|v| !v.trim().is_empty());
    let role = match pmdc {
        Some(pmdc) => format!("PMDC {pmdc} · Sonologist / Obstetrician"),
        None => "Sonologist / Obstetrician".to_owned(),
    };
    pdf.signature(&dr(&name), &role);
    Ok(pdf)
}

fn dr(name: &str) -> String {
    if name.is_empty() || name.to_lowercase().starts_with("dr") { name.to_owned() } else { format!("Dr. {name}") }
}

/// Desktop: a saved file the desk opens and prints.
pub fn ultrasound_report_pdf(db_path: &Path, id: i64) -> Result<PathBuf, AppError> {
    report_service::finish_in(build(db_path, id)?, "ultrasound_report", None)
}

/// LAN clients download the same bytes.
pub fn ultrasound_report_bytes(db_path: &Path, id: i64) -> Result<Vec<u8>, AppError> {
    build(db_path, id)?.into_bytes()
}
