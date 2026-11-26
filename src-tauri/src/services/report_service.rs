use std::collections::HashMap;
use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDate};

use crate::db::{
    self,
    repositories::{
        dashboard_repo, report_repo, salary_payment_repo, shift_repo, staff_repo, visit_repo,
    },
};
use crate::errors::AppError;
use crate::models::report::{DateRange, PayslipInput};
use crate::reports::pdf::{format_pkr, PdfReport};
use crate::services::{daily_record_service, salary_service, settings_service};

pub fn shift_report(db_path: &Path, shift_id: i64) -> Result<PathBuf, AppError> {
    shift_report_in(db_path, shift_id, None)
}

fn shift_report_in(
    db_path: &Path,
    shift_id: i64,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    if shift_id <= 0 {
        return Err(AppError::Validation("shiftId must be positive".into()));
    }
    let connection = db::open(db_path)?;
    let shift = shift_repo::find_by_id(&connection, shift_id)?
        .ok_or_else(|| AppError::NotFound(format!("shift {shift_id}")))?;

    let (visits, completed, revenue, cash) = report_repo::shift_totals(&connection, shift_id)?;
    let linked_expenses = report_repo::expenses_for_shift(&connection, shift_id)?;
    let expenses: i64 = linked_expenses.iter().map(|item| item.amount_paise).sum();
    let visit_rows: Vec<Vec<String>> = visit_repo::list_for_shift(&connection, shift_id)?
        .iter()
        .map(|visit| {
            vec![
                visit.id.to_string(),
                visit.patient_name.clone(),
                visit.doctor_name.clone().unwrap_or_else(|| "—".into()),
                visit.status.clone(),
                format_pkr(visit.total_paise),
            ]
        })
        .collect();
    let expense_rows: Vec<Vec<String>> = linked_expenses
        .iter()
        .map(|expense| {
            vec![
                expense.spent_on.clone(),
                expense.category.clone(),
                expense.description.clone(),
                format_pkr(expense.amount_paise),
            ]
        })
        .collect();

    let mut pdf = PdfReport::new("Bismi Complex - Shift Report")?;
    pdf.title("Shift close report");
    pdf.key_value(
        "Shift",
        &format!("#{} · {} · {}", shift.id, shift.shift_type, shift.business_date),
    );
    pdf.key_value("Opened at", &shift.opened_at);
    pdf.key_value("Opened by", shift.opened_by.as_deref().unwrap_or("—"));
    pdf.key_value("Closed at", shift.closed_at.as_deref().unwrap_or("still open"));
    pdf.key_value("Closed by", shift.closed_by.as_deref().unwrap_or("—"));

    pdf.section("Cash reconciliation");
    pdf.money_row("Opening cash", shift.opening_cash_paise);
    pdf.money_row("Cash collected", cash);
    pdf.money_row("Expenses on this shift", expenses);
    let expected = shift
        .closing_cash_expected_paise
        .unwrap_or(shift.opening_cash_paise + cash - expenses);
    pdf.money_row("Expected closing cash", expected);
    match shift.closing_cash_actual_paise {
        Some(actual) => {
            pdf.money_row("Actual closing cash", actual);
            pdf.money_row("Variance", actual - expected);
        }
        None => pdf.paragraph("Actual closing cash: not recorded yet."),
    }

    pdf.section("Summary");
    pdf.key_value("Visits", &visits.to_string());
    pdf.key_value("Completed visits", &completed.to_string());
    pdf.money_row("Revenue", revenue);
    pdf.money_row("Net after shift expenses", revenue - expenses);

    pdf.section("Visits");
    pdf.table(
        &["ID", "Patient", "Doctor", "Status", "Total"],
        &visit_rows,
        &[1.0, 3.0, 3.0, 2.0, 2.0],
    );

    pdf.section("Expenses linked to this shift");
    pdf.table(
        &["Date", "Category", "Description", "Amount"],
        &expense_rows,
        &[2.0, 2.0, 5.0, 2.0],
    );
    finish_in(pdf, "shift_close", output_dir)
}

/// Generates the printed invoice for a completed visit. Invoice numbers are
/// assigned once at completion, so this never regenerates a number.
pub fn invoice_pdf(db_path: &Path, visit_id: i64) -> Result<PathBuf, AppError> {
    if visit_id <= 0 {
        return Err(AppError::Validation("visitId must be positive".into()));
    }
    let connection = db::open(db_path)?;
    let detail = visit_repo::find_detail(&connection, visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
    let invoice_number = detail.visit.invoice_number.as_deref().ok_or_else(|| {
        AppError::Domain {
            code: "INVOICE_NOT_ISSUED".into(),
            message: "Invoice is assigned when the visit is completed".into(),
        }
    })?;

    let settings: HashMap<String, String> = settings_service::all(db_path)?.into_iter().collect();
    let hospital = settings
        .get("hospital.name")
        .filter(|value| !value.trim().is_empty())
        .map(String::as_str)
        .unwrap_or("Bismi Complex Hospital");
    let address = settings.get("hospital.address").map(String::as_str).unwrap_or("");
    let phone = settings.get("hospital.phone").map(String::as_str).unwrap_or("");

    let mut pdf = PdfReport::new(&format!("Invoice {invoice_number}"))?;
    pdf.title(hospital);
    if !address.is_empty() {
        pdf.paragraph(address);
    }
    if !phone.is_empty() {
        pdf.key_value("Phone", phone);
    }
    if let Some(reg) = settings.get("hospital.reg_no").filter(|value| !value.is_empty()) {
        pdf.key_value("Reg No", reg);
    }
    pdf.rule();
    pdf.key_value("Invoice No", invoice_number);
    pdf.key_value("Issued", detail.visit.invoice_generated_at.as_deref().unwrap_or("—"));
    pdf.key_value("Patient", &detail.visit.patient_name);
    pdf.key_value("Doctor", detail.visit.doctor_name.as_deref().unwrap_or("—"));
    pdf.key_value("Visit", &format!("#{} · {}", detail.visit.id, detail.visit.created_at));

    pdf.section("Charges");
    let rows: Vec<Vec<String>> = detail
        .charges
        .iter()
        .map(|charge| {
            vec![
                charge.category.clone(),
                charge.description.clone(),
                charge.paid_method.clone().unwrap_or_else(|| "—".into()),
                format_pkr(charge.amount_paise),
            ]
        })
        .collect();
    pdf.table(
        &["Category", "Description", "Payment", "Amount"],
        &rows,
        &[2.0, 5.0, 2.0, 2.0],
    );
    pdf.money_row("Total", detail.visit.total_paise);
    pdf.signature_lines();
    finish_in(pdf, "invoice", None)
}

pub fn daily_report(db_path: &Path, date: &str) -> Result<PathBuf, AppError> {
    daily_report_in(db_path, date, None)
}

fn daily_report_in(
    db_path: &Path,
    date: &str,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    let day = parse_date(date)?;
    let date = day.format("%Y-%m-%d").to_string();
    let connection = db::open(db_path)?;

    let (visits, completed, revenue, cash) = dashboard_repo::visit_totals(&connection, &date)?;
    let expenses = dashboard_repo::expenses_on(&connection, &date)?;
    let categories = report_repo::category_split_between(&connection, &date, &date)?;
    let visit_rows = report_rows(&report_repo::visits_between(&connection, &date, &date)?);
    let expense_rows = expense_rows(&report_repo::expenses_between(&connection, &date, &date)?);

    let mut pdf = PdfReport::new("Bismi Complex - Daily Report")?;
    pdf.title("Daily report");
    pdf.key_value("Date", &date);
    pdf.section("Summary");
    pdf.key_value("Visits", &visits.to_string());
    pdf.key_value("Completed visits", &completed.to_string());
    pdf.money_row("Revenue", revenue);
    pdf.money_row("Cash collected", cash);
    pdf.money_row("Expenses", expenses);
    pdf.money_row("Net", revenue - expenses);
    pdf.section("Revenue by category");
    pdf.table(
        &["Category", "Amount"],
        &categories
            .iter()
            .map(|(category, amount)| vec![category.clone(), format_pkr(*amount)])
            .collect::<Vec<_>>(),
        &[3.0, 2.0],
    );
    pdf.section("Visits");
    pdf.table(
        &["ID", "Patient", "Doctor", "Status", "Total"],
        &visit_rows,
        &[1.0, 3.0, 3.0, 2.0, 2.0],
    );
    pdf.section("Expenses");
    pdf.table(
        &["Date", "Category", "Description", "Amount"],
        &expense_rows,
        &[2.0, 2.0, 5.0, 2.0],
    );
    finish_in(pdf, "daily", output_dir)
}

pub fn monthly_report(db_path: &Path, month: &str) -> Result<PathBuf, AppError> {
    monthly_report_in(db_path, month, None)
}

fn monthly_report_in(
    db_path: &Path,
    month: &str,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    let (start, end) = month_bounds(month)?;
    let connection = db::open(db_path)?;

    let (visits, completed, revenue, cash) = report_repo::totals_between(&connection, &start, &end)?;
    let expenses: i64 = report_repo::expenses_between(&connection, &start, &end)?
        .iter()
        .map(|item| item.amount_paise)
        .sum();
    let categories = report_repo::category_split_between(&connection, &start, &end)?;
    let daily_rows: Vec<Vec<String>> = report_repo::daily_between(&connection, &start, &end)?
        .iter()
        .map(|(date, revenue, expenses, visits)| {
            vec![
                date.clone(),
                visits.to_string(),
                format_pkr(*revenue),
                format_pkr(*expenses),
                format_pkr(*revenue - *expenses),
            ]
        })
        .collect();
    let doctor_rows = doctor_table(&report_repo::doctor_rows_between(&connection, &start, &end)?);

    let mut pdf = PdfReport::new("Bismi Complex - Monthly Report")?;
    pdf.title("Monthly report");
    pdf.key_value("Period", &format!("{start} to {end}"));
    pdf.section("Summary");
    pdf.key_value("Visits", &visits.to_string());
    pdf.key_value("Completed visits", &completed.to_string());
    pdf.money_row("Revenue", revenue);
    pdf.money_row("Cash collected", cash);
    pdf.money_row("Expenses", expenses);
    pdf.money_row("Net", revenue - expenses);
    pdf.section("Revenue by category");
    pdf.table(
        &["Category", "Amount"],
        &categories
            .iter()
            .map(|(category, amount)| vec![category.clone(), format_pkr(*amount)])
            .collect::<Vec<_>>(),
        &[3.0, 2.0],
    );
    pdf.section("Doctor performance");
    pdf.table(
        &["Doctor", "Visits", "Revenue", "Cash"],
        &doctor_rows,
        &[4.0, 2.0, 3.0, 3.0],
    );
    pdf.section("Daily breakdown");
    pdf.table(
        &["Date", "Visits", "Revenue", "Expenses", "Net"],
        &daily_rows,
        &[2.0, 1.5, 2.5, 2.5, 2.5],
    );
    finish_in(pdf, "monthly", output_dir)
}

pub fn doctor_performance_report(
    db_path: &Path,
    range: DateRange,
) -> Result<PathBuf, AppError> {
    doctor_performance_report_in(db_path, range, None)
}

fn doctor_performance_report_in(
    db_path: &Path,
    range: DateRange,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    let (start, end) = validate_range(range)?;
    let connection = db::open(db_path)?;
    let doctor_data = report_repo::doctor_rows_between(&connection, &start, &end)?;
    let rows = doctor_table(&doctor_data);
    let totals: (i64, i64, i64) = doctor_data.iter().fold((0, 0, 0), |(visits, revenue, cash), row| {
        (visits + row.1, revenue + row.2, cash + row.3)
    });

    let mut pdf = PdfReport::new("Bismi Complex - Doctor Performance")?;
    pdf.title("Doctor performance");
    pdf.key_value("Period", &format!("{start} to {end}"));
    pdf.section("Totals");
    pdf.key_value("Doctor visits", &totals.0.to_string());
    pdf.money_row("Revenue", totals.1);
    pdf.money_row("Cash collected", totals.2);
    pdf.section("By doctor");
    pdf.table(
        &["Doctor", "Visits", "Revenue", "Cash"],
        &rows,
        &[4.0, 2.0, 3.0, 3.0],
    );
    finish_in(pdf, "doctor_performance", output_dir)
}

pub fn expense_report(db_path: &Path, range: DateRange) -> Result<PathBuf, AppError> {
    expense_report_in(db_path, range, None)
}

fn expense_report_in(
    db_path: &Path,
    range: DateRange,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    let (start, end) = validate_range(range)?;
    let connection = db::open(db_path)?;
    let expenses = report_repo::expenses_between(&connection, &start, &end)?;
    let total: i64 = expenses.iter().map(|item| item.amount_paise).sum();
    let rows = expense_rows(&expenses);
    let category_rows: Vec<Vec<String>> = report_repo::expense_categories_between(
        &connection, &start, &end,
    )?
    .iter()
    .map(|(category, amount)| vec![category.clone(), format_pkr(*amount)])
    .collect();

    let mut pdf = PdfReport::new("Bismi Complex - Expense Report")?;
    pdf.title("Expense report");
    pdf.key_value("Period", &format!("{start} to {end}"));
    pdf.key_value("Entries", &expenses.len().to_string());
    pdf.money_row("Total", total);
    pdf.section("By category");
    pdf.table(&["Category", "Amount"], &category_rows, &[3.0, 2.0]);
    pdf.section("Entries");
    pdf.table(
        &["Date", "Category", "Description", "Amount"],
        &rows,
        &[2.0, 2.0, 5.0, 2.0],
    );
    finish_in(pdf, "expenses", output_dir)
}

pub fn day_book_report(db_path: &Path, date: &str) -> Result<PathBuf, AppError> {
    day_book_report_in(db_path, date, None)
}

fn day_book_report_in(
    db_path: &Path,
    date: &str,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    let date = parse_date(date)?.format("%Y-%m-%d").to_string();
    let day = daily_record_service::detail(db_path, &date)?;
    let record = &day.record;

    let mut pdf = PdfReport::new("Bismi Complex - Day Book")?;
    pdf.title("Day Book");
    pdf.key_value("Business date", &date);
    pdf.key_value("Status", &record.status);
    if let Some(name) = record.finalized_by.as_deref() {
        pdf.key_value("Finalized by", name);
    }
    if let Some(at) = record.finalized_at.as_deref() {
        pdf.key_value("Finalized at", at);
    }
    if let Some(reason) = record.reopened_reason.as_deref() {
        pdf.key_value("Reopened reason", reason);
    }

    pdf.section("Cash summary");
    pdf.money_row("Opening balance", record.opening_balance_paise);
    pdf.money_row("Patient charges", day.charge_income_paise);
    pdf.money_row("Other income", day.misc_income_paise);
    pdf.money_row("Total income", record.total_income_paise);
    pdf.money_row("Expenses", record.total_expense_paise);
    pdf.money_row("Payroll", record.total_payroll_paise);
    pdf.money_row("Closing balance", record.closing_balance_paise);
    pdf.note("Opening + income - expenses - payroll = closing. Totals freeze when finalized.");

    pdf.section("Shifts");
    pdf.table(
        &["ID", "Shift", "Opened by", "Opening cash", "Status"],
        &day.shifts
            .iter()
            .map(|shift| {
                vec![
                    shift.id.to_string(),
                    shift.shift_type.clone(),
                    shift.opened_by.clone().unwrap_or_else(|| "—".into()),
                    format_pkr(shift.opening_cash_paise),
                    if shift.closed { "Closed" } else { "Open" }.into(),
                ]
            })
            .collect::<Vec<_>>(),
        &[1.0, 2.0, 3.0, 2.5, 2.0],
    );

    pdf.section("Other income");
    pdf.table(
        &["Source", "Description", "Method", "Amount"],
        &day.misc_income
            .iter()
            .map(|income| {
                vec![
                    income.source.clone(),
                    income.description.clone(),
                    income.payment_method.clone(),
                    format_pkr(income.amount_paise),
                ]
            })
            .collect::<Vec<_>>(),
        &[2.0, 4.0, 2.0, 2.0],
    );

    pdf.section("Expenses");
    pdf.table(
        &["Date", "Category", "Description", "Amount"],
        &day.expenses
            .iter()
            .map(|expense| {
                vec![
                    expense.spent_on.clone(),
                    expense.category.clone(),
                    expense.description.clone(),
                    format_pkr(expense.amount_paise),
                ]
            })
            .collect::<Vec<_>>(),
        &[2.0, 2.0, 5.0, 2.0],
    );

    pdf.section("Payroll");
    pdf.table(
        &["Staff", "Month", "Method", "Amount"],
        &day.payroll
            .iter()
            .map(|payment| {
                vec![
                    payment.staff_name.clone(),
                    payment.month.clone(),
                    payment.payment_method.clone(),
                    format_pkr(payment.amount_paise),
                ]
            })
            .collect::<Vec<_>>(),
        &[4.0, 2.0, 2.0, 2.0],
    );

    if let Some(notes) = record.notes.as_deref() {
        pdf.section("Day notes");
        pdf.paragraph(notes);
    }
    pdf.section("Signatures");
    pdf.signature_lines();
    finish_in(pdf, "day_book", output_dir)
}

pub fn payslip_report(db_path: &Path, input: PayslipInput) -> Result<PathBuf, AppError> {
    payslip_report_in(db_path, input, None)
}

fn payslip_report_in(
    db_path: &Path,
    input: PayslipInput,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    salary_service::validate_month(&input.month)?;
    if input.staff_id <= 0 {
        return Err(AppError::Validation("staffId must be positive".into()));
    }
    let connection = db::open(db_path)?;
    let staff = staff_repo::find_by_id(&connection, input.staff_id)?
        .ok_or_else(|| AppError::NotFound(format!("staff {}", input.staff_id)))?;
    let payment = salary_payment_repo::by_staff_and_month(&connection, input.staff_id, &input.month)?
        .ok_or_else(|| {
            AppError::NotFound(format!("{} payment for {}", input.month, staff.name))
        })?;

    let mut pdf = PdfReport::new("Bismi Complex - Payslip")?;
    pdf.title("Payslip");
    pdf.key_value("Staff", &staff.name);
    pdf.key_value("Role", &staff.role);
    pdf.key_value("Month", &payment.month);
    pdf.key_value("Paid on", &payment.paid_on);
    pdf.key_value("Method", &payment.payment_method);
    pdf.section("Salary");
    pdf.money_row("Monthly salary", staff.monthly_salary_paise);
    pdf.money_row("Amount paid", payment.amount_paise);
    if let Some(notes) = payment.notes.as_deref() {
        pdf.section("Notes");
        pdf.paragraph(notes);
    }
    pdf.note("No attendance, leave or advance deductions are tracked in this version.");
    pdf.section("Acknowledgement");
    pdf.signature_lines();
    finish_in(pdf, "payslip", output_dir)
}

pub fn payroll_summary_report(db_path: &Path, month: &str) -> Result<PathBuf, AppError> {
    payroll_summary_report_in(db_path, month, None)
}

fn payroll_summary_report_in(
    db_path: &Path,
    month: &str,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    let (start, end) = month_bounds(month)?;
    let connection = db::open(db_path)?;
    let payments = salary_payment_repo::by_month(&connection, month)?;
    let total = payments.iter().try_fold(0_i64, |sum, payment| {
        sum.checked_add(payment.amount_paise)
            .ok_or_else(|| AppError::InvariantViolated("payroll total overflow".into()))
    })?;

    let mut pdf = PdfReport::new("Bismi Complex - Payroll Summary")?;
    pdf.title("Payroll summary");
    pdf.key_value("Month", month);
    pdf.key_value("Period", &format!("{start} to {end}"));
    pdf.key_value("Payments", &payments.len().to_string());
    pdf.money_row("Total paid", total);
    pdf.note("One salary payment per staff member per month.");
    pdf.section("Payments");
    pdf.table(
        &["Staff", "Paid on", "Method", "Amount"],
        &payments
            .iter()
            .map(|payment| {
                vec![
                    payment.staff_name.clone(),
                    payment.paid_on.clone(),
                    payment.payment_method.clone(),
                    format_pkr(payment.amount_paise),
                ]
            })
            .collect::<Vec<_>>(),
        &[4.0, 2.0, 2.0, 2.0],
    );
    pdf.section("Signatures");
    pdf.signature_lines();
    finish_in(pdf, "payroll_summary", output_dir)
}

fn report_rows(visits: &[crate::models::visit::Visit]) -> Vec<Vec<String>> {
    visits
        .iter()
        .map(|visit| {
            vec![
                visit.id.to_string(),
                visit.patient_name.clone(),
                visit.doctor_name.clone().unwrap_or_else(|| "—".into()),
                visit.status.clone(),
                format_pkr(visit.total_paise),
            ]
        })
        .collect()
}

fn expense_rows(expenses: &[crate::models::expense::Expense]) -> Vec<Vec<String>> {
    expenses
        .iter()
        .map(|expense| {
            vec![
                expense.spent_on.clone(),
                expense.category.clone(),
                expense.description.clone(),
                format_pkr(expense.amount_paise),
            ]
        })
        .collect()
}

fn doctor_table(rows: &[(String, i64, i64, i64)]) -> Vec<Vec<String>> {
    rows.iter()
        .map(|(name, visits, revenue, cash)| {
            vec![
                name.clone(),
                visits.to_string(),
                format_pkr(*revenue),
                format_pkr(*cash),
            ]
        })
        .collect()
}

fn parse_date(value: &str) -> Result<NaiveDate, AppError> {
    NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map_err(|_| AppError::Validation("date must be YYYY-MM-DD".into()))
}

fn validate_range(range: DateRange) -> Result<(String, String), AppError> {
    let start = parse_date(&range.start_date)?;
    let end = parse_date(&range.end_date)?;
    if start > end {
        return Err(AppError::Validation(
            "start date must be on or before end date".into(),
        ));
    }
    Ok((
        start.format("%Y-%m-%d").to_string(),
        end.format("%Y-%m-%d").to_string(),
    ))
}

fn month_bounds(month: &str) -> Result<(String, String), AppError> {
    let parts: Vec<&str> = month.split('-').collect();
    let (year, month_number) = match parts.as_slice() {
        [year, month] => (year.parse::<i32>().ok(), month.parse::<u32>().ok()),
        _ => (None, None),
    };
    let (Some(year), Some(month_number)) = (year, month_number) else {
        return Err(AppError::Validation("month must be YYYY-MM".into()));
    };
    if !(1..=12).contains(&month_number) {
        return Err(AppError::Validation("month must be YYYY-MM".into()));
    }
    let start = NaiveDate::from_ymd_opt(year, month_number, 1)
        .ok_or_else(|| AppError::Validation("invalid month".into()))?;
    let (next_year, next_month) = if month_number == 12 {
        (year + 1, 1)
    } else {
        (year, month_number + 1)
    };
    let end = NaiveDate::from_ymd_opt(next_year, next_month, 1)
        .ok_or_else(|| AppError::Validation("invalid month".into()))?
        .pred_opt()
        .ok_or_else(|| AppError::Validation("invalid month".into()))?;
    Ok((
        start.format("%Y-%m-%d").to_string(),
        end.format("%Y-%m-%d").to_string(),
    ))
}

fn output_path(report_type: &str) -> Result<PathBuf, AppError> {
    let directory = db::database_path()?
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("reports");
    output_path_in(&directory, report_type)
}

fn output_path_in(directory: &Path, report_type: &str) -> Result<PathBuf, AppError> {
    std::fs::create_dir_all(directory)?;
    let stamp = Local::now().format("%Y%m%d_%H%M%S_%3f");
    Ok(directory.join(format!("{report_type}_{stamp}.pdf")))
}

fn finish_in(
    mut pdf: PdfReport,
    report_type: &str,
    output_dir: Option<&Path>,
) -> Result<PathBuf, AppError> {
    pdf.rule();
    pdf.note(&format!(
        "Generated {}",
        Local::now().format("%Y-%m-%d %H:%M:%S")
    ));
    let path = match output_dir {
        Some(directory) => output_path_in(directory, report_type)?,
        None => output_path(report_type)?,
    };
    pdf.save(&path)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn month_bounds_covers_full_month() {
        assert_eq!(
            month_bounds("2026-02").expect("bounds"),
            ("2026-02-01".to_string(), "2026-02-28".to_string())
        );
        assert_eq!(
            month_bounds("2024-02").expect("bounds"),
            ("2024-02-01".to_string(), "2024-02-29".to_string())
        );
        assert!(month_bounds("2026-13").is_err());
    }

    #[test]
    fn generates_all_eight_reports_from_seeded_data() {
        use std::time::{SystemTime, UNIX_EPOCH};

        use crate::models::doctor::CreateDoctor;
        use crate::models::expense::CreateExpense;
        use crate::models::patient::CreatePatient;
        use crate::models::salary_payment::CreateSalaryPayment;
        use crate::models::shift::{CloseShift, OpenShift};
        use crate::models::staff::CreateStaff;
        use crate::models::visit::{CreateVisit, CreateVisitCharge, SetVisitStatus};
        use crate::services::{
            doctor_service, expense_service, patient_service, salary_service, shift_service,
            staff_service, visit_service,
        };

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let base = std::env::temp_dir().join(format!("bismi-report-test-{nanos}"));
        let db_path = base.join("test.db");
        let output_dir = base.join("reports");
        std::fs::create_dir_all(&base).expect("temp directory");
        db::run_migrations(&db_path).expect("migrations");

        let shift = shift_service::open(
            &db_path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: Some("admin".into()),
                opening_cash_paise: 10_000,
            },
        )
        .expect("open shift");
        let doctor = doctor_service::create(
            &db_path,
            CreateDoctor {
                name: "Dr. Rao".into(),
                specialty: Some("General".into()),
                default_fee_paise: 30_000,
            },
        )
        .expect("doctor");
        let patient = patient_service::create_or_find(
            &db_path,
            CreatePatient {
                name: "Test Patient".into(),
                phone: None,
                alt_phone: None,
                gender: Some("male".into()),
                date_of_birth: None,
                age_years: Some(30),
                address: None,
                blood_group: None,
                allergies: None,
                chronic_conditions: None,
                notes: None,
            },
        )
        .expect("patient");
        let visit = visit_service::create(
            &db_path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: patient.id,
                doctor_id: Some(doctor.id),
                notes: None,
            },
        )
        .expect("visit");

        // Derive the report date from the database so UTC/local conversion cannot
        // make the test flaky near midnight.
        let connection = db::open(&db_path).expect("connection");
        let day: String = connection
            .query_row(
                "SELECT date(created_at, 'localtime') FROM visits LIMIT 1",
                [],
                |row| row.get(0),
            )
            .expect("visit date");
        drop(connection);
        let month = day[..7].to_string();

        visit_service::add_charge(
            &db_path,
            CreateVisitCharge {
                visit_id: visit.id,
                category: "doctor_fee".into(),
                description: "Consultation".into(),
                amount_paise: 30_000,
                paid_method: Some("cash".into()),
            },
        )
        .expect("charge");
        visit_service::set_status(
            &db_path,
            visit.id,
            SetVisitStatus {
                status: "completed".into(),
            },
            Some("admin"),
        )
        .expect("complete visit");
        expense_service::create(
            &db_path,
            CreateExpense {
                shift_id: Some(shift.id),
                category: "supplies".into(),
                description: "Dressings".into(),
                amount_paise: 5_000,
                spent_on: "2026-11-26".into(),
            },
        )
        .expect("expense");
        let staff = staff_service::create(
            &db_path,
            CreateStaff {
                name: "Sana".into(),
                role: "receptionist".into(),
                phone: None,
                monthly_salary_paise: 30_000,
                joined_on: None,
                notes: None,
            },
        )
        .expect("staff");
        salary_service::create(
            &db_path,
            CreateSalaryPayment {
                staff_id: staff.id,
                month: month.clone(),
                amount_paise: 30_000,
                paid_on: day.clone(),
                payment_method: "cash".into(),
                notes: None,
            },
        )
        .expect("salary payment");
        shift_service::close(
            &db_path,
            CloseShift {
                shift_id: shift.id,
                actual_cash_paise: 35_000,
                notes: None,
            },
            "admin",
        )
        .expect("close shift");

        let range = DateRange {
            start_date: day.clone(),
            end_date: day.clone(),
        };

        let generated = vec![
            shift_report_in(&db_path, shift.id, Some(&output_dir)).expect("shift report"),
            daily_report_in(&db_path, &day, Some(&output_dir)).expect("daily report"),
            day_book_report_in(&db_path, &day, Some(&output_dir)).expect("day book report"),
            monthly_report_in(&db_path, &month, Some(&output_dir)).expect("monthly report"),
            payslip_report_in(
                &db_path,
                PayslipInput {
                    staff_id: staff.id,
                    month: month.clone(),
                },
                Some(&output_dir),
            )
            .expect("payslip"),
            payroll_summary_report_in(&db_path, &month, Some(&output_dir))
                .expect("payroll summary"),
            doctor_performance_report_in(&db_path, range.clone(), Some(&output_dir))
                .expect("doctor report"),
            expense_report_in(&db_path, range, Some(&output_dir)).expect("expense report"),
        ];
        assert_eq!(generated.len(), 8);
        for path in generated {
            assert!(path.exists(), "missing {}", path.display());
            assert!(
                std::fs::metadata(&path).expect("metadata").len() > 1000,
                "empty PDF {}",
                path.display()
            );
        }
        std::fs::remove_dir_all(&base).ok();
    }
}
