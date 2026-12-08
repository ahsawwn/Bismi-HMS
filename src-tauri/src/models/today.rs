//! Phone "Today" boards for admin and reception (read-only), follow-up
//! appointments, and the most-ordered lab tests.

use std::collections::BTreeMap;

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdminTodaySummary {
    pub business_date: String,
    /// Every open or paused shift, newest first.
    pub shifts: Vec<TodayShift>,
    /// Payments received on today's shifts by method (reversals included).
    pub revenue_by_method: BTreeMap<&'static str, i64>,
    pub revenue_total_paise: i64,
    pub patients_today: i64,
    pub visits_today: i64,
    pub tokens_issued: i64,
    pub tokens_waiting: i64,
    pub tokens_in_consult: i64,
    /// Unpaid balance on every standing charge, any date.
    pub outstanding_paise: i64,
    pub outstanding_patients: i64,
    /// Today's visits that still owe money.
    pub unpaid_visits_today: i64,
    pub unpaid_today_paise: i64,
    pub appointments_today: i64,
    pub alerts: TodayAlerts,
    pub activity: Vec<ActivityEvent>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayShift {
    pub id: i64,
    pub shift_type: String,
    pub business_date: String,
    /// UTC `YYYY-MM-DD HH:MM:SS`.
    pub opened_at: String,
    pub opened_by: Option<String>,
    /// `open` or `paused`.
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TodayAlerts {
    /// Lab orders completed today.
    pub lab_reports_ready: i64,
    pub lab_pending: i64,
    pub print_pending: i64,
    /// Staff tasks still open (nobody accepted).
    pub tasks_unassigned: i64,
    pub low_stock: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEvent {
    /// `payment`, `visit` or `lab`.
    pub kind: String,
    /// UTC `YYYY-MM-DD HH:MM:SS`.
    pub at: String,
    pub patient_name: String,
    /// Charge description, doctor name or test names.
    pub detail: Option<String>,
    pub amount_paise: Option<i64>,
    pub method: Option<String>,
    pub patient_id: Option<i64>,
    pub visit_id: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Appointment {
    /// The visit whose consultation or prescription set the follow-up.
    pub visit_id: i64,
    pub patient_id: Option<i64>,
    pub patient_name: String,
    pub phone: Option<String>,
    pub cnic: Option<String>,
    pub doctor_name: Option<String>,
    /// Diagnosis, else complaints, of that visit.
    pub reason: Option<String>,
    /// Business date of that visit.
    pub original_date: String,
    pub follow_up_on: String,
    /// The patient already has a visit on `follow_up_on`.
    pub arrived: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FrequentLabTest {
    pub lab_test_id: i64,
    pub order_count: i64,
}
