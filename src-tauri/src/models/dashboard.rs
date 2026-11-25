use serde::Serialize;

use crate::models::shift::Shift;
use crate::models::visit::Visit;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TodaySummary {
    pub visits: i64,
    pub completed_visits: i64,
    pub revenue_paise: i64,
    pub cash_paise: i64,
    pub expenses_paise: i64,
    pub net_paise: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DayPoint {
    pub date: String,
    pub revenue_paise: i64,
    pub visits: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryPoint {
    pub category: String,
    pub amount_paise: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DoctorPoint {
    pub doctor_name: String,
    pub visits: i64,
    pub revenue_paise: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardSummary {
    pub active_shift: Option<Shift>,
    pub today: TodaySummary,
    pub last_7_days: Vec<DayPoint>,
    pub category_split_today: Vec<CategoryPoint>,
    pub top_doctors_this_week: Vec<DoctorPoint>,
    pub recent_visits: Vec<Visit>,
    pub alerts: Vec<String>,
}
