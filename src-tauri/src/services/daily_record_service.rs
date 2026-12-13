use std::path::Path;

use chrono::NaiveDate;
use rusqlite::Connection;

use crate::db::{
    self,
    repositories::{
        daily_record_repo, expense_repo, income_repo, payment_repo, salary_payment_repo,
    },
};
use crate::errors::AppError;
use crate::models::daily_record::{
    DailyRecord, DailyRecordDetail, FinalizeDailyRecord, ReopenDailyRecord,
};
use crate::services::audit_service;

#[derive(Debug, Clone, Copy)]
struct Totals {
    opening: i64,
    income: i64,
    expense: i64,
    payroll: i64,
    closing: i64,
}

pub fn list(db_path: &Path) -> Result<Vec<DailyRecord>, AppError> {
    daily_record_repo::list(&db::open(db_path)?)
}

/// Opening a day creates its draft record on first use. Drafts are recalculated
/// on every read; finalized records are returned exactly as stored.
pub fn detail(db_path: &Path, date: &str) -> Result<DailyRecordDetail, AppError> {
    validate_date(date)?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;

    let mut record = match daily_record_repo::find_by_date(&transaction, date)? {
        Some(record) => record,
        None => {
            let opening = opening_balance(&transaction, date)?;
            daily_record_repo::create(&transaction, date, opening)?
        }
    };
    if record.status == "draft" {
        let totals = calculate_totals(&transaction, date)?;
        record = daily_record_repo::update_totals(
            &transaction,
            record.id,
            totals.opening,
            totals.income,
            totals.expense,
            totals.payroll,
            totals.closing,
        )?;
    }

    let detail = assemble(&transaction, record, date)?;
    transaction.commit()?;
    Ok(detail)
}

/// Read-only view for reports: never creates or recalculates a draft record.
pub fn snapshot(db_path: &Path, date: &str) -> Result<DailyRecordDetail, AppError> {
    validate_date(date)?;
    let connection = db::open(db_path)?;
    let record =
        daily_record_repo::find_by_date(&connection, date)?.ok_or_else(|| AppError::Domain {
            code: "DAY_RECORD_NOT_FOUND",
            message: format!("No daily record for {date}. Open Daily Records first."),
        })?;
    assemble(&connection, record, date)
}

pub fn finalize(
    db_path: &Path,
    date: &str,
    input: FinalizeDailyRecord,
    actor: &str,
) -> Result<DailyRecord, AppError> {
    validate_date(date)?;
    let finalized_by = input.finalized_by.trim();
    if finalized_by.is_empty() || finalized_by.len() > 100 {
        return Err(AppError::Validation(
            "finalizedBy must be 1-100 characters".into(),
        ));
    }
    let notes = normalize_notes(input.notes)?;

    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;

    let record = match daily_record_repo::find_by_date(&transaction, date)? {
        Some(record) => record,
        None => {
            let opening = opening_balance(&transaction, date)?;
            daily_record_repo::create(&transaction, date, opening)?
        }
    };
    if record.status == "finalized" {
        return Err(AppError::Domain {
            code: "ALREADY_FINALIZED",
            message: "This day is already finalized. Reopen it before changing totals.".into(),
        });
    }

    let open_shift_ids = daily_record_repo::open_shift_ids(&transaction, date)?;
    if !open_shift_ids.is_empty() {
        let ids = open_shift_ids
            .iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        return Err(AppError::Domain {
            code: "OPEN_SHIFTS_EXIST",
            message: format!("Close these shifts before finalizing: {ids}"),
        });
    }

    let totals = calculate_totals(&transaction, date)?;
    let finalized = daily_record_repo::finalize(
        &transaction,
        record.id,
        finalized_by,
        notes.as_deref(),
        totals.opening,
        totals.income,
        totals.expense,
        totals.payroll,
        totals.closing,
    )?;
    audit_service::record_in(
        &transaction,
        "daily_record.finalize",
        "daily_record",
        Some(&record.id.to_string()),
        &format!(
            "Finalized {date} as {finalized_by} with closing balance {} paisa",
            totals.closing
        ),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(finalized)
}

pub fn reopen(
    db_path: &Path,
    date: &str,
    input: ReopenDailyRecord,
    actor: &str,
) -> Result<DailyRecord, AppError> {
    validate_date(date)?;
    let reason = input.reason.trim();
    if reason.is_empty() || reason.len() > 300 {
        return Err(AppError::Validation(
            "reason must be 1-300 characters".into(),
        ));
    }
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let record = daily_record_repo::find_by_date(&transaction, date)?
        .ok_or_else(|| AppError::NotFound(format!("daily record for {date}")))?;
    if record.status != "finalized" {
        return Err(AppError::Domain {
            code: "NOT_FINALIZED",
            message: "Only a finalized day can be reopened".into(),
        });
    }
    let reopened = daily_record_repo::reopen(&transaction, record.id, reason)?;
    audit_service::record_in(
        &transaction,
        "daily_record.reopen",
        "daily_record",
        Some(&record.id.to_string()),
        &format!("Reopened {date}: {reason}"),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(reopened)
}

pub fn update_notes(
    db_path: &Path,
    date: &str,
    notes: Option<String>,
    actor: &str,
) -> Result<DailyRecord, AppError> {
    validate_date(date)?;
    let notes = normalize_notes(notes)?;
    let mut connection = db::open(db_path)?;
    let transaction = connection.transaction()?;
    let record = daily_record_repo::find_by_date(&transaction, date)?
        .ok_or_else(|| AppError::NotFound(format!("daily record for {date}")))?;
    if record.status == "finalized" {
        return Err(AppError::Domain {
            code: "DAY_FINALIZED",
            message: "Reopen this day before editing its notes".into(),
        });
    }
    let updated = daily_record_repo::update_notes(&transaction, record.id, notes.as_deref())?;
    audit_service::record_in(
        &transaction,
        "daily_record.notes_updated",
        "daily_record",
        Some(&record.id.to_string()),
        &format!(
            "Updated notes for {date}: {}",
            notes.as_deref().unwrap_or("(cleared)")
        ),
        Some(actor),
    )?;
    transaction.commit()?;
    Ok(updated)
}

fn assemble(
    connection: &Connection,
    record: DailyRecord,
    date: &str,
) -> Result<DailyRecordDetail, AppError> {
    let receipts_by_method = payment_repo::totals_for_date(connection, date)?;
    Ok(DailyRecordDetail {
        record,
        shifts: daily_record_repo::shifts(connection, date)?,
        open_shift_ids: daily_record_repo::open_shift_ids(connection, date)?,
        charge_income_paise: receipts_by_method.total(),
        receipts_by_method,
        misc_income_paise: daily_record_repo::misc_income_total(connection, date)?,
        misc_income: income_repo::by_date(connection, date)?,
        expenses: expense_repo::by_date(connection, date)?,
        payroll: salary_payment_repo::by_paid_on(connection, date)?,
        suggested_finalized_by: daily_record_repo::first_shift_opened_by(connection, date)?,
    })
}

fn calculate_totals(connection: &Connection, date: &str) -> Result<Totals, AppError> {
    let totals = Totals {
        opening: opening_balance(connection, date)?,
        income: daily_record_repo::charge_income_total(connection, date)?
            .checked_add(daily_record_repo::misc_income_total(connection, date)?)
            .ok_or_else(|| AppError::InvariantViolated("income overflow".into()))?,
        expense: daily_record_repo::expense_total(connection, date)?,
        payroll: daily_record_repo::payroll_total(connection, date)?,
        closing: 0,
    };
    let closing = totals
        .opening
        .checked_add(totals.income)
        .and_then(|value| value.checked_sub(totals.expense))
        .and_then(|value| value.checked_sub(totals.payroll))
        .ok_or_else(|| AppError::InvariantViolated("closing balance overflow".into()))?;
    let totals = Totals { closing, ..totals };
    assert_balanced(&totals)?;
    Ok(totals)
}

fn opening_balance(connection: &Connection, date: &str) -> Result<i64, AppError> {
    if let Some(closing) = daily_record_repo::previous_closing_balance(connection, date)? {
        return Ok(closing);
    }
    daily_record_repo::shift_opening_total(connection, date)
}

fn assert_balanced(totals: &Totals) -> Result<(), AppError> {
    let expected = totals
        .opening
        .checked_add(totals.income)
        .and_then(|value| value.checked_sub(totals.expense))
        .and_then(|value| value.checked_sub(totals.payroll));
    if expected == Some(totals.closing) {
        return Ok(());
    }
    debug_assert!(
        false,
        "opening + income - expense - payroll must equal closing"
    );
    Err(AppError::InvariantViolated(
        "opening + income - expense - payroll must equal closing".into(),
    ))
}

fn normalize_notes(notes: Option<String>) -> Result<Option<String>, AppError> {
    match notes {
        Some(value) if value.trim().len() > 500 => Err(AppError::Validation(
            "notes must be at most 500 characters".into(),
        )),
        Some(value) if value.trim().is_empty() => Ok(None),
        Some(value) => Ok(Some(value.trim().to_string())),
        None => Ok(None),
    }
}

fn validate_date(date: &str) -> Result<(), AppError> {
    if date.len() != 10
        || date.as_bytes()[4] != b'-'
        || date.as_bytes()[7] != b'-'
        || NaiveDate::parse_from_str(date, "%Y-%m-%d").is_err()
    {
        return Err(AppError::Validation("date must be YYYY-MM-DD".into()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::db::repositories::{shift_repo, staff_repo};
    use crate::models::expense::CreateExpense;
    use crate::models::income::CreateIncome;
    use crate::models::patient::CreatePatient;
    use crate::models::salary_payment::CreateSalaryPayment;
    use crate::models::shift::{CloseShift, OpenShift};
    use crate::models::staff::CreateStaff;
    use crate::models::visit::{CreateVisit, CreateVisitCharge};
    use crate::services::patient_service;
    use crate::services::visit_service;

    fn new_patient(path: &std::path::Path, name: &str) -> i64 {
        patient_service::create_or_find(
            path,
            CreatePatient {
                name: name.into(),
                phone: None,
                alt_phone: None,
                cnic: None,
                cnic_reason: None,
                gender: None,
                date_of_birth: None,
                age_years: None,
                address: None,
                blood_group: None,
                allergies: None,
                chronic_conditions: None,
                notes: None,
            },
        )
        .expect("patient")
        .id
    }

    fn test_db_path() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-daily-test-{nanos}.db"))
    }

    #[test]
    fn draft_recomputes_totals_and_finalize_requires_closed_shifts() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let connection = db::open(&path).expect("connection");

        let shift = shift_repo::open(
            &connection,
            &OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: Some("cashier-1".into()),
                opening_cash_paise: 10_000,
            },
        )
        .expect("open shift");
        income_repo::create(
            &connection,
            &CreateIncome {
                source: "Donation".into(),
                description: "Collection".into(),
                amount_paise: 25_000,
                payment_method: "cash".into(),
                received_on: "2026-11-26".into(),
            },
        )
        .expect("income");
        expense_repo::create(
            &connection,
            &CreateExpense {
                shift_id: None,
                category: "supplies".into(),
                description: "Gloves".into(),
                amount_paise: 5_000,
                spent_on: "2026-11-26".into(),
                ..Default::default()
            },
        )
        .expect("expense");
        drop(connection);

        let day = detail(&path, "2026-11-26").expect("detail");
        assert_eq!(day.record.status, "draft");
        assert_eq!(day.record.opening_balance_paise, 10_000);
        assert_eq!(day.record.total_income_paise, 25_000);
        assert_eq!(day.record.total_expense_paise, 5_000);
        assert_eq!(day.record.closing_balance_paise, 30_000);
        assert_eq!(day.suggested_finalized_by.as_deref(), Some("cashier-1"));

        let blocked = finalize(
            &path,
            "2026-11-26",
            FinalizeDailyRecord {
                finalized_by: "manager-1".into(),
                notes: None,
            },
            "admin",
        )
        .expect_err("open shift should block finalize");
        match blocked {
            AppError::Domain { code, message } => {
                assert_eq!(code, "OPEN_SHIFTS_EXIST");
                assert!(message.contains(&shift.id.to_string()));
            }
            other => panic!("unexpected error: {other:?}"),
        }

        let connection = db::open(&path).expect("connection");
        shift_repo::close(
            &connection,
            &CloseShift {
                shift_id: shift.id,
                actual_cash_paise: 35_000,
                notes: None,
                otp_code: None,
                qr_code: None,
            },
            "manager-1",
        )
        .expect("close shift");
        drop(connection);

        let finalized = finalize(
            &path,
            "2026-11-26",
            FinalizeDailyRecord {
                finalized_by: "manager-1".into(),
                notes: Some("Verified".into()),
            },
            "admin",
        )
        .expect("finalize");
        assert_eq!(finalized.status, "finalized");
        assert_eq!(finalized.closing_balance_paise, 30_000);

        let frozen = detail(&path, "2026-11-26").expect("detail after finalize");
        assert_eq!(frozen.record.closing_balance_paise, 30_000);

        std::fs::remove_file(path).ok();
    }

    #[test]
    fn reopen_allows_late_entries_and_recompute() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let connection = db::open(&path).expect("connection");
        let staff = staff_repo::create(
            &connection,
            &CreateStaff {
                name: "Sana".into(),
                role: "receptionist".into(),
                phone: None,
                monthly_salary_paise: 30_000,
                joined_on: None,
                notes: None,
                assigned_ward_id: None,
            },
        )
        .expect("staff");
        drop(connection);

        finalize(
            &path,
            "2026-11-25",
            FinalizeDailyRecord {
                finalized_by: "manager".into(),
                notes: None,
            },
            "admin",
        )
        .expect("finalize empty day");

        let connection = db::open(&path).expect("connection");
        salary_payment_repo::create(
            &connection,
            &CreateSalaryPayment {
                staff_id: staff.id,
                month: "2026-11".into(),
                amount_paise: 30_000,
                paid_on: "2026-11-25".into(),
                payment_method: "cash".into(),
                notes: None,
            },
        )
        .expect("late salary payment");
        drop(connection);

        let frozen = detail(&path, "2026-11-25").expect("frozen detail");
        assert_eq!(frozen.record.total_payroll_paise, 0);

        reopen(
            &path,
            "2026-11-25",
            ReopenDailyRecord {
                reason: "Late payroll entry".into(),
            },
            "admin",
        )
        .expect("reopen");
        let recomputed = detail(&path, "2026-11-25").expect("recomputed detail");
        assert_eq!(recomputed.record.status, "draft");
        assert_eq!(recomputed.record.total_payroll_paise, 30_000);
        assert_eq!(recomputed.record.closing_balance_paise, -30_000);
        assert_eq!(
            recomputed.record.reopened_reason.as_deref(),
            Some("Late payroll entry")
        );

        let re_finalized = finalize(
            &path,
            "2026-11-25",
            FinalizeDailyRecord {
                finalized_by: "manager".into(),
                notes: None,
            },
            "admin",
        )
        .expect("re-finalize");
        assert_eq!(re_finalized.status, "finalized");
        assert_eq!(re_finalized.total_payroll_paise, 30_000);

        std::fs::remove_file(path).ok();
    }

    #[test]
    fn day_lifecycle_writes_are_audited_with_the_authenticated_actor() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        finalize(
            &path,
            "2026-11-26",
            FinalizeDailyRecord {
                finalized_by: "manager".into(),
                notes: None,
            },
            "admin",
        )
        .expect("finalize");
        reopen(
            &path,
            "2026-11-26",
            ReopenDailyRecord {
                reason: "Late entry".into(),
            },
            "admin",
        )
        .expect("reopen");
        update_notes(&path, "2026-11-26", Some("Rechecked".into()), "admin").expect("notes");
        finalize(
            &path,
            "2026-11-26",
            FinalizeDailyRecord {
                finalized_by: "manager".into(),
                notes: None,
            },
            "admin",
        )
        .expect("re-finalize");

        let connection = db::open(&path).expect("open");
        let count = |event: &str| -> i64 {
            connection
                .query_row(
                    "SELECT COUNT(*) FROM audit_log WHERE event_type = ?1 AND actor = 'admin'",
                    [event],
                    |row| row.get(0),
                )
                .expect("audit count")
        };
        assert_eq!(count("daily_record.finalize"), 2);
        assert_eq!(count("daily_record.reopen"), 1);
        assert_eq!(count("daily_record.notes_updated"), 1);
        drop(connection);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn opening_balance_comes_from_previous_day_closing() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let connection = db::open(&path).expect("connection");
        income_repo::create(
            &connection,
            &CreateIncome {
                source: "Donation".into(),
                description: "Collection".into(),
                amount_paise: 12_000,
                payment_method: "cash".into(),
                received_on: "2026-11-24".into(),
            },
        )
        .expect("income");
        drop(connection);

        finalize(
            &path,
            "2026-11-24",
            FinalizeDailyRecord {
                finalized_by: "manager".into(),
                notes: None,
            },
            "admin",
        )
        .expect("finalize prior day");
        let next = detail(&path, "2026-11-25").expect("next day detail");
        assert_eq!(next.record.opening_balance_paise, 12_000);

        std::fs::remove_file(path).ok();
    }

    #[test]
    fn only_paid_charges_on_the_shift_date_count_as_income() {
        let path = test_db_path();
        db::run_migrations(&path).expect("migrations");
        let connection = db::open(&path).expect("connection");

        let shift = shift_repo::open(
            &connection,
            &OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-26".into(),
                opened_by: Some("cashier".into()),
                opening_cash_paise: 10_000,
            },
        )
        .expect("shift");
        let paid_cash = visit_service::create(
            &path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: new_patient(&path, "Cash patient"),
                doctor_id: None,
                notes: None,
            },
        )
        .expect("cash visit");
        visit_service::add_charge(
            &path,
            CreateVisitCharge {
                visit_id: paid_cash.id,
                category: "doctor_fee".into(),
                description: "Paid cash".into(),
                amount_paise: 10_000,
                paid_method: Some("cash".into()),
                paid_reference: None,
            },
            "tester",
        )
        .expect("cash charge");
        let paid_card = visit_service::create(
            &path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: new_patient(&path, "Card patient"),
                doctor_id: None,
                notes: None,
            },
        )
        .expect("card visit");
        visit_service::add_charge(
            &path,
            CreateVisitCharge {
                visit_id: paid_card.id,
                category: "doctor_fee".into(),
                description: "Paid card".into(),
                amount_paise: 5_000,
                paid_method: Some("card".into()),
                paid_reference: Some("A1".into()),
            },
            "tester",
        )
        .expect("card charge");
        let unpaid = visit_service::create(
            &path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: new_patient(&path, "Unpaid patient"),
                doctor_id: None,
                notes: None,
            },
        )
        .expect("unpaid visit");
        visit_service::add_charge(
            &path,
            CreateVisitCharge {
                visit_id: unpaid.id,
                category: "doctor_fee".into(),
                description: "Not paid".into(),
                amount_paise: 7_000,
                paid_method: Some("unpaid".into()),
                paid_reference: None,
            },
            "tester",
        )
        .expect("unpaid charge");
        shift_repo::close(
            &connection,
            &CloseShift {
                shift_id: shift.id,
                actual_cash_paise: 10_000,
                notes: None,
                otp_code: None,
                qr_code: None,
            },
            "manager",
        )
        .expect("close first shift");

        let other_shift = shift_repo::open(
            &connection,
            &OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-27".into(),
                opened_by: None,
                opening_cash_paise: 0,
            },
        )
        .expect("other date shift");
        let other_visit = visit_service::create(
            &path,
            CreateVisit {
                shift_id: other_shift.id,
                patient_id: new_patient(&path, "Other date"),
                doctor_id: None,
                notes: None,
            },
        )
        .expect("other date visit");
        visit_service::add_charge(
            &path,
            CreateVisitCharge {
                visit_id: other_visit.id,
                category: "doctor_fee".into(),
                description: "Other date".into(),
                amount_paise: 9_000,
                paid_method: Some("cash".into()),
                paid_reference: None,
            },
            "tester",
        )
        .expect("other date charge");
        drop(connection);

        let day = detail(&path, "2026-11-26").expect("detail");
        assert_eq!(day.charge_income_paise, 15_000);
        assert_eq!(day.misc_income_paise, 0);
        assert_eq!(day.record.total_income_paise, 15_000);
        assert_eq!(day.record.closing_balance_paise, 25_000);

        std::fs::remove_file(path).ok();
    }
}
