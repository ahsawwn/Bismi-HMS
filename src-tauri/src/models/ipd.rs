use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Ward {
    pub id: i64,
    pub name: String,
    pub ward_type: String,
    pub floor: Option<String>,
    pub notes: Option<String>,
    pub active: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateWard {
    pub name: String,
    pub ward_type: String,
    pub floor: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateWard {
    pub name: String,
    pub ward_type: String,
    pub floor: Option<String>,
    pub notes: Option<String>,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bed {
    pub id: i64,
    pub ward_id: i64,
    pub ward_name: String,
    pub bed_number: String,
    pub status: String,
    /// Omitted for clinical roles so no billing amount leaves the service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daily_rate_paise: Option<i64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateBed {
    pub ward_id: i64,
    pub bed_number: String,
    pub daily_rate_paise: i64,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBed {
    pub ward_id: i64,
    pub bed_number: String,
    pub status: String,
    pub daily_rate_paise: i64,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Admission {
    pub id: i64,
    pub patient_id: i64,
    pub patient_name: String,
    pub bed_id: i64,
    pub bed_number: String,
    pub ward_name: String,
    pub doctor_id: Option<i64>,
    pub doctor_name: Option<String>,
    pub visit_id: Option<i64>,
    pub admitted_on: String,
    pub discharged_on: Option<String>,
    pub status: String,
    /// Omitted for clinical roles so no billing amount leaves the service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daily_rate_paise: Option<i64>,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAdmission {
    pub patient_id: i64,
    pub bed_id: i64,
    pub doctor_id: Option<i64>,
    pub visit_id: Option<i64>,
    /// Defaults to the bed rate when omitted; the settled stay keeps its own rate.
    pub daily_rate_paise: Option<i64>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DischargeAdmission {
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferAdmission {
    pub to_bed_id: i64,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BedTransfer {
    pub id: i64,
    pub admission_id: i64,
    pub patient_name: String,
    pub from_bed_id: i64,
    pub from_bed_number: String,
    pub to_bed_id: i64,
    pub to_bed_number: String,
    pub transferred_at: String,
    pub reason: Option<String>,
    pub performed_by: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IpdSummary {
    pub active_admissions: i64,
    pub available_beds: i64,
    pub occupied_beds: i64,
    pub maintenance_beds: i64,
}
