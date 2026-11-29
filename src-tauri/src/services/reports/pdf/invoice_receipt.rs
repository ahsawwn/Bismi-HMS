//! Variable-height 80mm invoice receipt. Profiles are shown as one bundled
//! row with their member tests indented, never as separate priced rows.

use std::path::{Path, PathBuf};

use chrono::NaiveDateTime;
use rusqlite::Connection;

use crate::db::{
    self,
    repositories::{doctor_repo, lab_repo, patient_repo, settings_repo, shift_repo, visit_repo},
};
use crate::errors::AppError;
use crate::models::visit::VisitCharge;
use crate::reports::pdf::format_pkr;
use crate::services::reports::escpos_receipt;
use crate::services::reports::html_receipt::{self, InvoiceItem, InvoiceReceipt};
use crate::services::reports::pdf::pdf_thermal::{
    receipt_path, ThermalDoc, FONT_BODY, FONT_SMALL, FONT_SUBTITLE, FONT_TITLE, THERMAL_WIDTH_MM,
};
use crate::services::reports::thermal_style::ThermalStyle;

pub fn generate(db_path: &Path, visit_id: i64) -> Result<PathBuf, AppError> {
    let connection = db::open(db_path)?;
    let document = build(&connection, visit_id)?;
    let path = receipt_path(db_path, "invoice", visit_id)?;
    document.save(&path)?;
    Ok(path)
}

/// Bytes for authenticated LAN clients; no server-local path is exposed.
pub fn bytes(db_path: &Path, visit_id: i64) -> Result<Vec<u8>, AppError> {
    build(&db::open(db_path)?, visit_id)?.into_bytes()
}

/// Premium HTML kept for manual side-by-side verification of the 80mm layout.
#[allow(dead_code)]
pub fn html(db_path: &Path, visit_id: i64) -> Result<String, AppError> {
    Ok(html_receipt::invoice_html(&model(
        &db::open(db_path)?,
        visit_id,
    )?))
}

/// Raw hybrid logo/text stream for the default 80mm printer.
pub fn escpos(db_path: &Path, visit_id: i64) -> Result<Vec<u8>, AppError> {
    let connection = db::open(db_path)?;
    let style = ThermalStyle::from_connection(&connection)?;
    Ok(escpos_receipt::invoice_bytes_with_style(
        &model(&connection, visit_id)?,
        style,
    ))
}

fn model(connection: &Connection, visit_id: i64) -> Result<InvoiceReceipt, AppError> {
    let detail = visit_repo::find_detail(connection, visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
    let invoice_number = detail
        .visit
        .invoice_number
        .clone()
        .ok_or_else(|| AppError::Domain {
            code: "INVOICE_NOT_ISSUED",
            message: "Complete the visit and issue its invoice before printing a receipt".into(),
        })?;
    let patient = detail
        .visit
        .patient_id
        .and_then(|id| patient_repo::find_by_id(connection, id).transpose())
        .transpose()?;
    let doctor = detail
        .visit
        .doctor_id
        .and_then(|id| doctor_repo::find_by_id(connection, id).transpose())
        .transpose()?;
    let shift = shift_repo::find_by_id(connection, detail.visit.shift_id)?;
    let setting = |key: &str, fallback: &str| -> Result<String, AppError> {
        Ok(settings_repo::get(connection, key)?.unwrap_or_else(|| fallback.to_owned()))
    };
    let charges: Vec<VisitCharge> = detail
        .charges
        .into_iter()
        .filter(|charge| charge.voided_at.is_none())
        .collect();
    let subtotal: i64 = charges.iter().map(|charge| charge.amount_paise).sum();
    let profiles = profile_lines(connection, visit_id)?;
    let items = charges
        .iter()
        .map(|charge| {
            let profile = profiles.iter().find(|line| line.name == charge.description);
            InvoiceItem {
                name: profile.map_or_else(|| charge.description.clone(), |line| line.name.clone()),
                qty: "1".into(),
                amount: format_pkr(charge.amount_paise),
                tests: profile.map_or_else(Vec::new, |line| line.tests.clone()),
            }
        })
        .collect();
    let payments = ["cash", "card", "online"]
        .into_iter()
        .filter_map(|method| {
            let paid: i64 = charges
                .iter()
                .filter(|charge| charge.paid_method.as_deref() == Some(method))
                .map(|charge| charge.amount_paise)
                .sum();
            (paid > 0).then(|| (format!("Paid ({})", capitalize(method)), format_pkr(paid)))
        })
        .collect();
    let balance: i64 = charges
        .iter()
        .filter(|charge| {
            charge
                .paid_method
                .as_deref()
                .is_none_or(|value| value == "unpaid")
        })
        .map(|charge| charge.amount_paise)
        .sum();
    let registration = [
        setting("hospital.reg_no", "")?,
        setting("hospital.gst_no", "")?,
    ]
    .into_iter()
    .filter(|value| !value.trim().is_empty())
    .collect::<Vec<_>>()
    .join("  ");
    let shift_type = shift.as_ref().map(|value| value.shift_type.clone());
    let cashier = shift.and_then(|value| value.opened_by);
    Ok(InvoiceReceipt {
        hospital: setting("hospital.name", "BISMI COMPLEX HOSPITAL")?,
        address: setting("hospital.address", "")?,
        phone: setting("hospital.phone", "")?,
        registration,
        invoice_number,
        date: display_invoice_date(
            detail
                .visit
                .invoice_generated_at
                .as_deref()
                .unwrap_or_default(),
        ),
        patient: detail.visit.patient_name,
        cnic: patient
            .as_ref()
            .and_then(|value| value.cnic.as_deref())
            .unwrap_or("no CNIC")
            .to_owned(),
        patient_phone: patient
            .as_ref()
            .and_then(|value| value.phone.as_deref())
            .unwrap_or("-")
            .to_owned(),
        doctor: doctor.map(|value| value.name),
        shift: shift_type,
        items,
        payments,
        subtotal: format_pkr(subtotal),
        amount_due: (balance > 0).then(|| format_pkr(balance)),
        cashier,
        footer: setting("print.thermal_footer_message", "Thank you for visiting!")?
            .replace("\\n", "\n"),
    })
}

fn build(connection: &Connection, visit_id: i64) -> Result<ThermalDoc, AppError> {
    let r = model(connection, visit_id)?;
    let mut doc = ThermalDoc::new(THERMAL_WIDTH_MM);
    doc.draw_double_divider();
    doc.draw_centered(&r.hospital, FONT_TITLE, true);
    if !r.address.trim().is_empty() {
        doc.draw_centered(&r.address, FONT_SUBTITLE, false);
    }
    if !r.phone.trim().is_empty() {
        doc.draw_centered(&format!("Tel: {}", r.phone), FONT_SMALL, false);
    }
    if !r.registration.is_empty() {
        doc.draw_centered(&r.registration, FONT_SMALL, false);
    }
    doc.draw_double_divider();

    doc.draw_section("Invoice");
    doc.draw_emphasis(&r.invoice_number, 10.5, true);
    doc.draw_row("Date", &r.date, FONT_SMALL, false);
    doc.draw_section("Bill to");
    doc.draw_label_value("Patient", &r.patient, FONT_BODY);
    doc.draw_row("CNIC", &r.cnic, FONT_SMALL, false);
    doc.draw_row("Phone", &r.patient_phone, FONT_SMALL, false);
    if let Some(doctor) = r.doctor.as_deref() {
        doc.draw_label_value("Doctor", doctor, FONT_BODY);
    }
    if let Some(shift) = r.shift.as_deref() {
        doc.draw_row("Shift", shift, FONT_SMALL, false);
    }

    doc.draw_section("Charges");
    for item in &r.items {
        doc.draw_item_row(&item.name, &item.qty, &item.amount);
        for test in &item.tests {
            doc.draw_indented(&format!("- {test}"), FONT_SMALL, 3.0);
        }
    }

    doc.draw_section("Summary");
    doc.draw_row("Subtotal", &r.subtotal, FONT_BODY, true);
    for (label, amount) in &r.payments {
        doc.draw_row(label, amount, FONT_BODY, false);
    }
    match &r.amount_due {
        Some(due) => doc.draw_emphasis(&format!("DUE {due}"), 10.0, true),
        None => doc.draw_emphasis("PAID IN FULL", 9.5, true),
    }

    doc.draw_solid_divider();
    if let Some(cashier) = r.cashier.as_deref() {
        doc.draw_row("Cashier", cashier, FONT_SMALL, false);
    }
    if let Some(shift) = r.shift.as_deref() {
        doc.draw_row("Shift", shift, FONT_SMALL, false);
    }
    doc.draw_double_divider();
    doc.blank(0.5);
    for line in r.footer.lines() {
        if !line.trim().is_empty() {
            doc.draw_centered(line, FONT_BODY, false);
        }
    }
    doc.draw_double_divider();
    Ok(doc)
}

struct ProfileLine {
    name: String,
    tests: Vec<String>,
}

fn profile_lines(
    connection: &rusqlite::Connection,
    visit_id: i64,
) -> Result<Vec<ProfileLine>, AppError> {
    let mut lines: Vec<ProfileLine> = Vec::new();
    for order in lab_repo::list_visit_orders(connection, visit_id)? {
        let profile_ids: Vec<i64> = order
            .items
            .iter()
            .filter_map(|item| item.ordered_via_profile_id)
            .collect();
        for profile_id in profile_ids {
            let Some(profile) = lab_repo::find_profile(connection, profile_id)? else {
                continue;
            };
            if lines.iter().any(|line| line.name == profile.name) {
                continue;
            }
            let mut tests = Vec::new();
            for test_id in &profile.test_ids {
                if let Some(test) = lab_repo::find_test(connection, *test_id)? {
                    tests.push(test.name);
                }
            }
            lines.push(ProfileLine {
                name: profile.name,
                tests,
            });
        }
    }
    Ok(lines)
}

fn capitalize(value: &str) -> String {
    let mut characters = value.chars();
    match characters.next() {
        Some(first) => first.to_uppercase().collect::<String>() + characters.as_str(),
        None => String::new(),
    }
}

/// Keep the date short enough for the right column of a compact 80mm row.
fn display_invoice_date(value: &str) -> String {
    NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S")
        .map(|date| date.format("%d %b %Y").to_string())
        .unwrap_or_else(|_| value.to_owned())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    use crate::db;
    use crate::models::patient::CreatePatient;
    use crate::models::shift::OpenShift;
    use crate::models::visit::{CreateVisit, CreateVisitCharge, SetVisitStatus};
    use crate::services::{patient_service, shift_service, visit_service};

    use super::*;

    fn test_db() -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bismi-invoice-receipt-{nanos}.db"))
    }

    #[test]
    fn refuses_a_visit_without_an_invoice() {
        let path = test_db();
        db::run_migrations(&path).expect("migrations");
        let patient = patient_service::create_or_find(
            &path,
            CreatePatient {
                name: "Test".into(),
                phone: None,
                alt_phone: None,
                cnic: None,
                cnic_reason: Some(patient_service::WALK_IN_REASON.into()),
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
        .expect("patient");
        let shift = shift_service::open(
            &path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-28".into(),
                opened_by: Some("Fatima".into()),
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
        let visit = visit_service::create(
            &path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: patient.id,
                doctor_id: None,
                notes: None,
            },
        )
        .expect("visit");
        let error = generate(&path, visit.id).expect_err("no invoice");
        assert_eq!(error.code(), "INVOICE_NOT_ISSUED");
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn prints_mixed_payments_and_balance_due() {
        let path = test_db();
        db::run_migrations(&path).expect("migrations");
        let patient = patient_service::create_or_find(
            &path,
            CreatePatient {
                name: "Test".into(),
                phone: None,
                alt_phone: None,
                cnic: None,
                cnic_reason: Some(patient_service::WALK_IN_REASON.into()),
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
        .expect("patient");
        let shift = shift_service::open(
            &path,
            OpenShift {
                shift_type: "morning".into(),
                business_date: "2026-11-28".into(),
                opened_by: Some("Fatima".into()),
                opening_cash_paise: 0,
            },
        )
        .expect("shift");
        let visit = visit_service::create(
            &path,
            CreateVisit {
                shift_id: shift.id,
                patient_id: patient.id,
                doctor_id: None,
                notes: None,
            },
        )
        .expect("visit");
        visit_service::add_charge(
            &path,
            CreateVisitCharge {
                visit_id: visit.id,
                category: "doctor_fee".into(),
                description: "Consultation fee".into(),
                amount_paise: 50_000,
                paid_method: Some("cash".into()),
            },
            "tester",
        )
        .expect("cash charge");
        visit_service::add_charge(
            &path,
            CreateVisitCharge {
                visit_id: visit.id,
                category: "lab".into(),
                description: "CBC".into(),
                amount_paise: 30_000,
                paid_method: Some("card".into()),
            },
            "tester",
        )
        .expect("card charge");
        visit_service::add_charge(
            &path,
            CreateVisitCharge {
                visit_id: visit.id,
                category: "other".into(),
                description: "Saline".into(),
                amount_paise: 15_000,
                paid_method: None,
            },
            "tester",
        )
        .expect("unpaid charge");
        visit_service::set_status(
            &path,
            visit.id,
            SetVisitStatus {
                status: "completed".into(),
            },
            Some("tester"),
        )
        .expect("invoice");
        let output = generate(&path, visit.id).expect("receipt");
        assert!(output.is_file());
        std::fs::remove_file(output).ok();
        std::fs::remove_file(&path).ok();
    }
}
