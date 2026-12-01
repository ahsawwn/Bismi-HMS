use serde::{Deserialize, Serialize};

use crate::models::expense::Expense;
use crate::models::income::Income;
use crate::models::payment::MethodTotals;
use crate::models::salary_payment::SalaryPayment;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyRecord {
    pub id: i64,
    pub business_date: String,
    pub opening_balance_paise: i64,
    pub total_income_paise: i64,
    pub total_expense_paise: i64,
    pub total_payroll_paise: i64,
    pub closing_balance_paise: i64,
    pub status: String,
    pub finalized_at: Option<String>,
    pub finalized_by: Option<String>,
    pub reopened_at: Option<String>,
    pub reopened_reason: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyShift {
    pub id: i64,
    pub shift_type: String,
    pub opened_by: Option<String>,
    pub opening_cash_paise: i64,
    pub closed: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyRecordDetail {
    pub record: DailyRecord,
    pub shifts: Vec<DailyShift>,
    pub open_shift_ids: Vec<i64>,
    pub charge_income_paise: i64,
    pub receipts_by_method: MethodTotals,
    pub misc_income_paise: i64,
    pub misc_income: Vec<Income>,
    pub expenses: Vec<Expense>,
    pub payroll: Vec<SalaryPayment>,
    pub suggested_finalized_by: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FinalizeDailyRecord {
    pub finalized_by: String,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReopenDailyRecord {
    pub reason: String,
}
