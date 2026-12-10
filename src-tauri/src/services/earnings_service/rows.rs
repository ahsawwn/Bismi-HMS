//! Turning a day's totals and the rate in force into an earnings row.

use crate::db::repositories::earnings_repo::{config::Rate, DayTotals};
use crate::models::earnings::{Compensation, EarningsRow};

/// The newest rate that started on or before `day`; None before the first one.
pub fn rate_on<'a>(rates: &'a [Rate], day: &str) -> Option<&'a Rate> {
    rates.iter().rev().find(|rate| rate.effective_from.as_str() <= day)
}

/// Integer paise, rounded half away from zero. Percent is 0–100.
pub fn share_of(billed_paise: i64, percent: f64) -> i64 {
    if billed_paise <= 0 || percent <= 0.0 {
        return 0;
    }
    (billed_paise as f64 * percent / 100.0).round() as i64
}

fn base(subject: &Compensation, day: &str, rate: Option<&Rate>) -> EarningsRow {
    let rate = rate.filter(|r| r.enabled).cloned().unwrap_or_default();
    EarningsRow {
        subject_type: subject.subject_type.clone(),
        subject_id: subject.subject_id,
        name: subject.name.clone(),
        role: subject.role.clone(),
        date: day.to_owned(),
        share_enabled: rate.enabled,
        consultation_percent: rate.consultation,
        lab_percent: rate.lab,
        home_visit_percent: rate.home_visit,
        base_salary_monthly_paise: subject.base_salary_paise,
        ..Default::default()
    }
}

pub fn doctor_row(doctor: &Compensation, t: &DayTotals, rate: Option<&Rate>) -> EarningsRow {
    let mut row = base(doctor, &t.day, rate);
    row.consultation_billed_paise = t.consult_billed;
    row.consultation_collected_paise = t.consult_collected;
    row.lab_billed_paise = t.lab_billed;
    row.lab_collected_paise = t.lab_collected;
    row.home_visit_billed_paise = t.home_billed;
    row.home_visit_collected_paise = t.home_collected;
    row.consultation_share_paise = share_of(t.consult_billed, row.consultation_percent);
    row.lab_share_paise = share_of(t.lab_billed, row.lab_percent);
    row.home_visit_share_paise = share_of(t.home_billed, row.home_visit_percent);
    row.total_share_paise = row.consultation_share_paise + row.lab_share_paise + row.home_visit_share_paise;
    row
}

/// Staff lab share: a percent of the whole day's lab revenue.
pub fn staff_row(staff: &Compensation, t: &DayTotals, rate: Option<&Rate>) -> EarningsRow {
    let mut row = base(staff, &t.day, rate);
    row.consultation_percent = 0.0;
    row.home_visit_percent = 0.0;
    row.lab_billed_paise = t.lab_billed;
    row.lab_collected_paise = t.lab_collected;
    row.lab_share_paise = share_of(t.lab_billed, row.lab_percent);
    row.total_share_paise = row.lab_share_paise;
    row
}

/// A staff member reads their share, not the hospital's lab revenue.
pub fn hide_revenue(row: &mut EarningsRow) {
    row.lab_billed_paise = 0;
    row.lab_collected_paise = 0;
    row.revenue_hidden = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rate(from: &str, lab: f64) -> Rate {
        Rate { effective_from: from.into(), enabled: true, lab, ..Default::default() }
    }

    #[test]
    fn picks_the_rate_in_force_and_none_before_the_first() {
        let rates = [rate("2026-12-01", 5.0), rate("2026-12-10", 8.0)];
        assert!(rate_on(&rates, "2026-11-30").is_none());
        assert_eq!(rate_on(&rates, "2026-12-09").map(|r| r.lab), Some(5.0));
        assert_eq!(rate_on(&rates, "2026-12-10").map(|r| r.lab), Some(8.0));
    }

    #[test]
    fn shares_round_to_whole_paise() {
        assert_eq!(share_of(50_000, 30.0), 15_000);
        assert_eq!(share_of(120_000, 10.0), 12_000);
        assert_eq!(share_of(333, 50.0), 167);
        assert_eq!(share_of(-500, 50.0), 0);
        assert_eq!(share_of(500, 0.0), 0);
    }
}
