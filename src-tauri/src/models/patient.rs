use serde::{Deserialize, Serialize};

use crate::models::visit::VisitCharge;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Patient {
    pub id: i64,
    pub name: String,
    pub phone: Option<String>,
    pub alt_phone: Option<String>,
    pub cnic: Option<String>,
    pub cnic_reason: Option<String>,
    pub gender: Option<String>,
    pub date_of_birth: Option<String>,
    pub age_years: Option<i64>,
    pub address: Option<String>,
    pub blood_group: Option<String>,
    pub allergies: Option<String>,
    pub chronic_conditions: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    /// Set when the record came from the paper-record import.
    pub imported_at: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatientSummary {
    pub patient: Patient,
    pub last_visit_at: Option<String>,
    pub visit_count: i64,
    pub total_billed_paise: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePatient {
    pub name: String,
    pub phone: Option<String>,
    pub alt_phone: Option<String>,
    pub cnic: Option<String>,
    pub cnic_reason: Option<String>,
    pub gender: Option<String>,
    pub date_of_birth: Option<String>,
    pub age_years: Option<i64>,
    pub address: Option<String>,
    pub blood_group: Option<String>,
    pub allergies: Option<String>,
    pub chronic_conditions: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePatient {
    pub name: String,
    pub phone: Option<String>,
    pub alt_phone: Option<String>,
    pub cnic: Option<String>,
    pub cnic_reason: Option<String>,
    pub gender: Option<String>,
    pub date_of_birth: Option<String>,
    pub age_years: Option<i64>,
    pub address: Option<String>,
    pub blood_group: Option<String>,
    pub allergies: Option<String>,
    pub chronic_conditions: Option<String>,
    pub notes: Option<String>,
}

/// A registration from the desk. `allow_shared_phone` is the clerk's answer
/// "No, different person" to the shared-phone question.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeskPatient {
    #[serde(flatten)]
    pub patient: CreatePatient,
    #[serde(default)]
    pub allow_shared_phone: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeskPatientUpdate {
    #[serde(flatten)]
    pub patient: UpdatePatient,
    #[serde(default)]
    pub allow_shared_phone: bool,
    /// Required when an existing CNIC is changed or removed (admin only).
    #[serde(default)]
    pub cnic_change_reason: Option<String>,
}

/// Which records already own a typed CNIC or phone.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IdentityMatches {
    pub cnic_match: Option<Patient>,
    pub phone_matches: Vec<Patient>,
}

/// A visit still open for the patient on the current business date.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenVisit {
    pub visit_id: i64,
    pub token_label: Option<String>,
    pub doctor_name: Option<String>,
}

/// One line of the patient's visit history. The money fields are `None`, and
/// left out of the payload, for roles that must not see billing.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatientVisit {
    pub id: i64,
    pub business_date: String,
    pub token_label: Option<String>,
    pub doctor_name: Option<String>,
    pub chief_complaint: Option<String>,
    pub status: String,
    pub created_at: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_number: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invoice_generated_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_paise: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid_paise: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance_paise: Option<i64>,
    /// Scopes the row to the doctor's own visits; never sent.
    #[serde(skip)]
    pub doctor_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatientMoney {
    pub billed_paise: i64,
    pub paid_paise: i64,
    pub outstanding_paise: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatientHistory {
    pub visits: Vec<PatientVisit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub money: Option<PatientMoney>,
    /// Charges with a balance on visits that can still take money.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub outstanding: Option<Vec<VisitCharge>>,
}

/// One CSV row, still as text: paper records are checked row by row.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPatientRow {
    pub line: i64,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub cnic: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub gender: String,
    #[serde(default)]
    pub age: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPatients {
    pub rows: Vec<ImportPatientRow>,
    /// Checks every row and reports, then rolls everything back.
    pub dry_run: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportIssue {
    pub line: i64,
    pub name: String,
    /// "duplicate" rows were skipped on purpose; "invalid" rows need fixing.
    pub kind: &'static str,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    pub total: i64,
    pub imported: i64,
    pub issues: Vec<ImportIssue>,
}

/// One result in the doctor's phone patient lookup.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatientCard {
    pub patient: Patient,
    pub last_visit_at: Option<String>,
    pub last_diagnosis: Option<String>,
    /// Only when the last visit was with another doctor.
    pub last_doctor_name: Option<String>,
}

/// The lookup page header: the patient and, when today's open visit is with
/// another doctor, who to call about it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatientLookup {
    pub patient: Patient,
    /// Today's open visit, for any reader.
    pub open_visit: Option<OpenVisitBrief>,
    /// Only for a doctor, when that visit is with another doctor.
    pub other_doctor_visit: Option<OtherDoctorVisit>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenVisitBrief {
    pub visit_id: i64,
    pub token_label: Option<String>,
    pub doctor_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OtherDoctorVisit {
    pub visit_id: i64,
    pub token_label: Option<String>,
    pub doctor_name: Option<String>,
    pub doctor_user_id: i64,
}
