use std::path::{Path, PathBuf};

use chrono::{Local, NaiveDate};

use crate::db::{self, repositories::{dashboard_repo, report_repo, shift_repo, visit_repo}};
use crate::errors::AppError;
use crate::models::report::DateRange;
use crate::reports::pdf::{format_pkr, PdfReport};

pub fn shift_report(db_path: &Path, shift_id: i64) -> Result<PathBuf, AppError> {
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
    finish(pdf, "shift_close")
}

pub fn daily_report(db_path: &Path, date: &str) -> Result<PathBuf, AppError> {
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
    finish(pdf, "daily")
}

pub fn monthly_report(db_path: &Path, month: &str) -> Result<PathBuf, AppError> {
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
    finish(pdf, "monthly")
}

pub fn doctor_performance_report(
    db_path: &Path,
    range: DateRange,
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
    finish(pdf, "doctor_performance")
}

pub fn expense_report(db_path: &Path, range: DateRange) -> Result<PathBuf, AppError> {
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
    finish(pdf, "expenses")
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
    std::fs::create_dir_all(&directory)?;
    let stamp = Local::now().format("%Y%m%d_%H%M%S_%3f");
    Ok(directory.join(format!("{report_type}_{stamp}.pdf")))
}

fn finish(mut pdf: PdfReport, report_type: &str) -> Result<PathBuf, AppError> {
    pdf.rule();
    pdf.note(&format!(
        "Generated {}",
        Local::now().format("%Y-%m-%d %H:%M:%S")
    ));
    let path = output_path(report_type)?;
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
}
