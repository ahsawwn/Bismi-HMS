use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Doctor {
    pub id: i64,
    pub name: String,
    pub specialty: Option<String>,
    pub default_fee_paise: i64,
    pub active: bool,
    pub on_duty: bool,
    pub created_at: String,
    /// Printed under the signature on prescriptions.
    pub pmdc_number: Option<String>,
    /// Sub-category, e.g. "Gynecologist", "Obstetrician", "Both".
    pub specialty_detail: Option<String>,
    /// The desk may book home visits with this doctor.
    #[serde(default)]
    pub home_visit_enabled: bool,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDoctor {
    pub name: String,
    pub specialty: Option<String>,
    pub default_fee_paise: i64,
    #[serde(default)]
    pub specialty_detail: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateDoctor {
    pub name: String,
    pub specialty: Option<String>,
    pub default_fee_paise: i64,
    pub active: bool,
    #[serde(default)]
    pub pmdc_number: Option<String>,
    #[serde(default)]
    pub specialty_detail: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AvailableDoctor {
    pub id: i64,
    pub name: String,
    pub specialty: Option<String>,
    pub default_fee_paise: i64,
    pub active: bool,
    pub on_duty: bool,
    pub home_visit_enabled: bool,
    /// On duty or checked in today, and not out on a home visit.
    pub available_now: bool,
    /// "On duty" | "Off duty" | "On home visit" — shown as a visual badge
    pub status_note: Option<String>,
}
