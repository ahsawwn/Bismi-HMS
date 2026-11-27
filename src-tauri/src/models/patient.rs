use serde::{Deserialize, Serialize};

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
