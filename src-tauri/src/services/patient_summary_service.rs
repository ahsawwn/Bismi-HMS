//! "Print Summary": one sheet with who the patient is and the latest clinical
//! history. No amounts, so it can be handed to another hospital.

use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::db::{
    self,
    repositories::{lab_repo, patient_history_repo, patient_repo, prescription_repo},
};
use crate::errors::AppError;
use crate::models::patient::Patient;
use crate::reports::pdf::PdfReport;
use crate::services::report_service;

const RECENT: usize = 5;

pub fn generate(db_path: &Path, patient_id: i64) -> Result<PathBuf, AppError> {
    report_service::finish_in(build(db_path, patient_id)?, "patient_summary", None)
}

/// Web front door: the same sheet without a server-side file.
pub fn bytes(db_path: &Path, patient_id: i64) -> Result<Vec<u8>, AppError> {
    build(db_path, patient_id)?.into_bytes()
}

fn build(db_path: &Path, patient_id: i64) -> Result<PdfReport, AppError> {
    let connection = db::open(db_path)?;
    let patient = patient_repo::find_by_id(&connection, patient_id)?
        .ok_or_else(|| AppError::NotFound(format!("patient {patient_id}")))?;
    let title = format!("Patient summary - {}", patient.name);
    let mut pdf = report_service::branded(db_path, &title, "Patient summary")?;
    profile(&mut pdf, &patient);
    visits(&mut pdf, &connection, patient_id)?;
    prescriptions(&mut pdf, &connection, patient_id)?;
    labs(&mut pdf, &connection, patient_id)?;
    Ok(pdf)
}

fn profile(pdf: &mut PdfReport, patient: &Patient) {
    let text = |value: &Option<String>| value.clone().unwrap_or_else(|| "—".into());
    let age = patient.age_years.map(|age| format!("{age} years"));
    pdf.key_value_wrapped("Name", &format!("{} (#{})", patient.name, patient.id));
    pdf.key_value(
        "CNIC",
        &format!("{}   Phone: {}", text(&patient.cnic), text(&patient.phone)),
    );
    pdf.key_value(
        "Gender",
        &format!(
            "{}   Age: {}   Blood group: {}",
            text(&patient.gender),
            text(&age),
            text(&patient.blood_group)
        ),
    );
    pdf.key_value_wrapped("Allergies", &text(&patient.allergies));
    pdf.key_value_wrapped("Chronic conditions", &text(&patient.chronic_conditions));
}

fn visits(pdf: &mut PdfReport, connection: &Connection, id: i64) -> Result<(), AppError> {
    pdf.section("Recent visits");
    let rows: Vec<Vec<String>> = patient_history_repo::visits(connection, id)?
        .into_iter()
        .filter(|visit| visit.status != "cancelled")
        .take(RECENT * 2)
        .map(|visit| {
            vec![
                visit.business_date,
                visit.doctor_name.unwrap_or_else(|| "—".into()),
                visit.chief_complaint.unwrap_or_else(|| "—".into()),
            ]
        })
        .collect();
    if rows.is_empty() {
        pdf.paragraph("No visits recorded.");
    } else {
        pdf.table(&["Date", "Doctor", "Chief complaint"], &rows, &[22.0, 40.0, 80.0]);
    }
    Ok(())
}

fn prescriptions(pdf: &mut PdfReport, connection: &Connection, id: i64) -> Result<(), AppError> {
    pdf.section("Recent prescriptions");
    let rows: Vec<Vec<String>> = prescription_repo::list_for_patient(connection, id)?
        .into_iter()
        .take(RECENT)
        .map(|detail| {
            let medicines: Vec<String> = detail
                .items
                .iter()
                .map(|item| {
                    let parts = [Some(item.medicine_name.clone()), item.dosage.clone(), item.frequency.clone()];
                    parts.into_iter().flatten().collect::<Vec<_>>().join(" ")
                })
                .collect();
            vec![
                detail.prescription.created_at.chars().take(10).collect(),
                detail.prescription.diagnosis.unwrap_or_else(|| "—".into()),
                medicines.join("; "),
            ]
        })
        .collect();
    if rows.is_empty() {
        pdf.paragraph("No prescriptions recorded.");
    } else {
        pdf.table(&["Date", "Diagnosis", "Medicines"], &rows, &[22.0, 40.0, 80.0]);
    }
    Ok(())
}

fn labs(pdf: &mut PdfReport, connection: &Connection, id: i64) -> Result<(), AppError> {
    pdf.section("Recent lab orders");
    let rows: Vec<Vec<String>> = lab_repo::list_patient_orders(connection, id)?
        .into_iter()
        .filter(|order| order.status != "cancelled")
        .take(RECENT)
        .map(|order| {
            let results: Vec<String> = order
                .items
                .iter()
                .map(|item| match item.result_value.as_deref().map(str::trim) {
                    Some(value) if !value.is_empty() => format!("{}: {value}", item.test_name),
                    _ => format!("{}: pending", item.test_name),
                })
                .collect();
            vec![
                order.ordered_at.chars().take(10).collect(),
                order.status.replace('_', " "),
                results.join("; "),
            ]
        })
        .collect();
    if rows.is_empty() {
        pdf.paragraph("No lab orders recorded.");
    } else {
        pdf.table(&["Date", "Status", "Results"], &rows, &[22.0, 24.0, 96.0]);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_has_the_patient_and_no_amounts() {
        let path = std::env::temp_dir().join(format!("bismi-summary-{}.db", uuid::Uuid::new_v4()));
        db::run_migrations(&path).expect("migrations");
        let connection = db::open(&path).expect("open");
        connection
            .execute_batch(
                "INSERT INTO patients (id, name, cnic, allergies) \
                   VALUES (1, 'Ayesha Khan', '35202-1234567-1', 'Penicillin'); \
                 INSERT INTO shifts (id, shift_type, business_date) \
                   VALUES (1, 'morning', '2026-12-01'); \
                 INSERT INTO visits (id, shift_id, patient_id, patient_name) \
                   VALUES (1, 1, 1, 'Ayesha Khan'); \
                 INSERT INTO visit_charges (visit_id, category, description, amount_paise) \
                   VALUES (1, 'other', 'Dressing', 50000);",
            )
            .expect("seed");
        let text = build(&path, 1).expect("summary").captured_text().join("\n");
        assert!(text.contains("35202-1234567-1"));
        assert!(text.contains("Penicillin"));
        assert!(!text.contains("Rs "), "{text}");
        std::fs::remove_file(path).ok();
    }
}
