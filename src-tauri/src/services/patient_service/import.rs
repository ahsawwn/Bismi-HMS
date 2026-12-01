//! Settings → Data Import: patients from paper records, as CSV rows.

use std::path::Path;

use rusqlite::{Connection, TransactionBehavior};

use super::{identity, validate};
use crate::db::{
    self,
    repositories::{patient_repo, patient_search_repo},
};
use crate::errors::AppError;
use crate::models::patient::{
    CreatePatient, ImportIssue, ImportPatientRow, ImportPatients, ImportReport,
};
use crate::models::user::SessionUser;
use crate::services::audit_service;

const IMPORT_NOTE: &str = "Imported from paper records";
const MAX_ROWS: usize = 5000;

enum Skip {
    Duplicate(String),
    Invalid(String),
}

impl From<AppError> for Skip {
    fn from(error: AppError) -> Self {
        Self::Invalid(match error {
            AppError::Validation(message) => message,
            other => other.to_string(),
        })
    }
}

/// Good rows are imported, the rest are reported; a dry run does the same work
/// and rolls it back, so the preview can never disagree with the import.
pub fn import(
    db_path: &Path,
    actor: &SessionUser,
    input: ImportPatients,
) -> Result<ImportReport, AppError> {
    if input.rows.is_empty() || input.rows.len() > MAX_ROWS {
        return Err(AppError::Validation(format!(
            "import between 1 and {MAX_ROWS} rows at a time"
        )));
    }
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let newest = patient_search_repo::max_id(&transaction)?;
    let mut report = ImportReport {
        total: input.rows.len() as i64,
        imported: 0,
        issues: Vec::new(),
    };
    for row in input.rows {
        let (line, name) = (row.line, row.name.trim().to_owned());
        let (kind, reason) = match import_row(&transaction, row, newest) {
            Ok(()) => {
                report.imported += 1;
                continue;
            }
            Err(Skip::Duplicate(reason)) => ("duplicate", reason),
            Err(Skip::Invalid(reason)) => ("invalid", reason),
        };
        report.issues.push(ImportIssue { line, name, kind, reason });
    }
    if input.dry_run {
        return Ok(report); // dropping the transaction rolls it back
    }
    audit_service::record_in(
        &transaction,
        "patient.import",
        "patient",
        None,
        &format!("Imported {} of {} paper records", report.imported, report.total),
        Some(&actor.username),
    )?;
    transaction.commit()?;
    Ok(report)
}

fn import_row(connection: &Connection, row: ImportPatientRow, newest: i64) -> Result<(), Skip> {
    let mut patient = parse(row)?;
    validate::new_patient(&mut patient)?;
    let (cnic, phone) = (patient.cnic.as_deref(), patient.phone.as_deref());
    let found = identity::matches(connection, cnic, phone, None)?;
    if let Some(owner) = &found.cnic_match {
        return Err(Skip::Duplicate(format!(
            "CNIC already belongs to {} (#{})",
            owner.name, owner.id
        )));
    }
    if patient.cnic.is_none()
        && patient_search_repo::already_imported(connection, &patient, newest)?
    {
        return Err(Skip::Duplicate("already imported earlier".into()));
    }
    patient.notes = identity::shared_phone_notes(patient.notes.as_deref(), &found);
    let created = patient_repo::create(connection, &patient)?;
    patient_repo::mark_imported(connection, created.id)?;
    Ok(())
}

fn parse(row: ImportPatientRow) -> Result<CreatePatient, Skip> {
    let gender = match row.gender.trim().to_lowercase().as_str() {
        "m" | "male" => "male",
        "f" | "female" => "female",
        "o" | "other" => "other",
        "" => return Err(Skip::Invalid("gender is missing".into())),
        other => return Err(Skip::Invalid(format!("unknown gender \"{other}\""))),
    };
    let age: i64 = row
        .age
        .trim()
        .parse()
        .map_err(|_| Skip::Invalid(format!("age \"{}\" is not a whole number", row.age.trim())))?;
    let notes = match row.notes.trim() {
        "" => IMPORT_NOTE.to_owned(),
        text => format!("{text}\n{IMPORT_NOTE}"),
    };
    Ok(CreatePatient {
        name: row.name,
        phone: Some(row.phone),
        alt_phone: None,
        cnic: Some(row.cnic),
        cnic_reason: Some(IMPORT_NOTE.into()),
        gender: Some(gender.into()),
        date_of_birth: None,
        age_years: Some(age),
        address: Some(row.address),
        blood_group: None,
        allergies: None,
        chronic_conditions: None,
        notes: Some(notes),
    })
}
