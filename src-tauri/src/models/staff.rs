use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Staff {
    pub id: i64,
    pub name: String,
    pub role: String,
    pub phone: Option<String>,
    pub monthly_salary_paise: i64,
    pub joined_on: Option<String>,
    pub active: bool,
    pub notes: Option<String>,
    pub created_at: String,
    /// Nurses only: the ward their login is scoped to.
    pub assigned_ward_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateStaff {
    pub name: String,
    pub role: String,
    pub phone: Option<String>,
    pub monthly_salary_paise: i64,
    pub joined_on: Option<String>,
    pub notes: Option<String>,
    #[serde(default)]
    pub assigned_ward_id: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStaff {
    pub name: String,
    pub role: String,
    pub phone: Option<String>,
    pub monthly_salary_paise: i64,
    pub joined_on: Option<String>,
    pub active: bool,
    pub notes: Option<String>,
    #[serde(default)]
    pub assigned_ward_id: Option<i64>,
}
