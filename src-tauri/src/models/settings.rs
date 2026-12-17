use serde::Serialize;

pub const INVOICE_FORMAT_THERMAL: &str = "80mm";
pub const INVOICE_FORMAT_HALF_A4: &str = "half-a4";

/// Non-sensitive printing choices that reception needs during a visit.
/// Deliberately excludes host paths, server ports and every money setting.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintPreferences {
    pub auto_token_slip: bool,
    pub auto_invoice_receipt: bool,
    pub display_show_full_name: bool,
    pub invoice_format: String,
    /// Printed under the lab report's signature line; blank when not set.
    pub pathologist_name: String,
    pub pathologist_pmdc: String,
    /// Lab reports print earlier results of the same test (default on).
    pub show_prior_results: bool,
    /// How many earlier results each test shows, 1-10 (default 3).
    pub prior_results_count: u8,
    /// Accreditation line printed in the lab report footer; blank when not set.
    pub accreditation_text: String,
    /// Extra footer text on lab reports (e.g. disclaimers); blank when not set.
    pub report_footer_extra: String,
}

/// Informational abnormal-vitals bands, settings-configurable
/// (`vitals.normal_*`), so the hospital can tune them for its patients.
/// Never used to block anything — advisory only.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VitalsThresholds {
    pub bp_systolic_max: i64,
    pub bp_systolic_crisis: i64,
    pub bp_diastolic_max: i64,
    pub bp_diastolic_crisis: i64,
    pub temp_f_max: f64,
    pub temp_f_min: f64,
    pub pulse_max: i64,
    pub pulse_min: i64,
    pub spo2_min: i64,
    pub resp_max: i64,
}

/// Unknown or legacy values fall back to the 80mm receipt instead of making
/// every invoice command fail.
pub fn normalize_invoice_format(value: Option<&str>) -> String {
    match value.map(str::trim) {
        Some(INVOICE_FORMAT_HALF_A4) => INVOICE_FORMAT_HALF_A4.to_owned(),
        _ => INVOICE_FORMAT_THERMAL.to_owned(),
    }
}

/// Admin-only LAN diagnostics. `effective_ip` is the address whose /24 the
/// guard admits; `None` means only this machine (loopback) can connect.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LanInfo {
    pub detected_ips: Vec<String>,
    pub override_ip: String,
    pub effective_ip: Option<String>,
}
