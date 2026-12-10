use serde::{Deserialize, Serialize};

/// A doctor's or staff member's share config as the Settings forms show it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Compensation {
    /// `doctor` or `staff`.
    pub subject_type: String,
    pub subject_id: i64,
    pub name: String,
    /// `doctor`, or the staff role (`technician`, `nurse`, …).
    pub role: String,
    pub base_salary_paise: i64,
    pub share_enabled: bool,
    pub consultation_share_percent: f64,
    pub lab_share_percent: f64,
    pub home_visit_share_percent: f64,
    pub home_visit_enabled: bool,
    /// The day the current rates started to apply; None = never configured.
    pub effective_from: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveDoctorCompensation {
    pub base_salary_paise: i64,
    pub share_enabled: bool,
    #[serde(default)]
    pub consultation_share_percent: f64,
    #[serde(default)]
    pub lab_share_percent: f64,
    #[serde(default)]
    pub home_visit_share_percent: f64,
    #[serde(default)]
    pub home_visit_enabled: bool,
}

/// Staff base salary stays on the staff form (`monthly_salary_paise`).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveStaffCompensation {
    pub share_enabled: bool,
    #[serde(default)]
    pub lab_share_percent: f64,
}

/// One person's earnings for one business day. Shares accrue on non-voided
/// billed charges of that day's visits; collected amounts are shown beside them.
#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct EarningsRow {
    pub subject_type: String,
    pub subject_id: i64,
    pub name: String,
    pub role: String,
    pub date: String,
    pub share_enabled: bool,
    pub consultation_percent: f64,
    pub lab_percent: f64,
    pub home_visit_percent: f64,
    pub consultation_billed_paise: i64,
    pub consultation_collected_paise: i64,
    pub consultation_share_paise: i64,
    pub lab_billed_paise: i64,
    pub lab_collected_paise: i64,
    pub lab_share_paise: i64,
    pub home_visit_billed_paise: i64,
    pub home_visit_collected_paise: i64,
    pub home_visit_share_paise: i64,
    pub total_share_paise: i64,
    /// Informational: monthly, never divided into days.
    pub base_salary_monthly_paise: i64,
    /// True for a staff member's own view: the hospital's lab revenue is not
    /// theirs to see, so the billed and collected amounts are zeroed.
    pub revenue_hidden: bool,
}

/// One visit contributing to a person's share on a day.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EarningsVisit {
    pub visit_id: i64,
    pub patient_name: String,
    pub visit_type: String,
    pub doctor_name: Option<String>,
    pub consultation_paise: i64,
    pub lab_paise: i64,
    pub home_visit_paise: i64,
    pub share_paise: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayEarnings {
    pub date: String,
    pub rows: Vec<EarningsRow>,
    pub total_share_paise: i64,
}

/// The signed-in user's own earnings (phone card and screen).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MyEarnings {
    /// `doctor`, `staff`, or `none` (no linked record).
    pub kind: String,
    /// False for base-only staff: the phone hides the card.
    pub show: bool,
    pub from: String,
    pub to: String,
    pub days: Vec<EarningsRow>,
    pub total_share_paise: i64,
    pub base_salary_monthly_paise: i64,
}
