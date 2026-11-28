//! Variable-height 80mm invoice receipt. Profiles are shown as one bundled
//! row with their member tests indented, never as separate priced rows.

use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::db::{
    self,
    repositories::{doctor_repo, lab_repo, patient_repo, settings_repo, shift_repo, visit_repo},
};
use crate::errors::AppError;
use crate::models::visit::VisitCharge;
use crate::reports::pdf::format_pkr;
use crate::services::reports::pdf::pdf_thermal::{
    receipt_path, ThermalDoc, FONT_BODY, FONT_SMALL, FONT_SUBTITLE, FONT_TITLE,
    THERMAL_WIDTH_MM,
};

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

fn build(connection: &Connection, visit_id: i64) -> Result<ThermalDoc, AppError> {
    let detail = visit_repo::find_detail(connection, visit_id)?
        .ok_or_else(|| AppError::NotFound(format!("visit {visit_id}")))?;
    let Some(invoice_number) = detail.visit.invoice_number.as_deref() else {
        return Err(AppError::Domain {
            code: "INVOICE_NOT_ISSUED",
            message: "Complete the visit and issue its invoice before printing a receipt".into(),
        });
    };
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
    let hospital = setting("hospital.name", "BISMI COMPLEX HOSPITAL")?;
    let address = setting("hospital.address", "")?;
    let phone = setting("hospital.phone", "")?;
    let reg_no = setting("hospital.reg_no", "")?;
    let gst_no = setting("hospital.gst_no", "")?;
    let footer = setting("print.thermal_footer_message", "Thank you for visiting!")?;

    let charges: Vec<VisitCharge> = detail
        .charges
        .into_iter()
        .filter(|charge| charge.voided_at.is_none())
        .collect();
    let subtotal: i64 = charges.iter().map(|charge| charge.amount_paise).sum();
    let profiles = profile_lines(connection, visit_id)?;

    let mut doc = ThermalDoc::new(THERMAL_WIDTH_MM);
    doc.draw_double_divider();
    doc.draw_centered(&hospital, FONT_TITLE, true);
    if !address.trim().is_empty() {
        doc.draw_centered(&address, FONT_SUBTITLE, false);
    }
    if !phone.trim().is_empty() {
        doc.draw_centered(&format!("Tel: {phone}"), FONT_SMALL, false);
    }
    let registration = [reg_no, gst_no]
        .into_iter()
        .filter(|value| !value.trim().is_empty())
        .collect::<Vec<_>>()
        .join("  ");
    if !registration.is_empty() {
        doc.draw_centered(&registration, FONT_SMALL, false);
    }
    doc.draw_double_divider();
    doc.draw_row("Invoice", invoice_number, FONT_BODY, true);
    doc.draw_row("Date", &detail.visit.invoice_generated_at.unwrap_or_default(), FONT_BODY, false);
    doc.draw_divider();
    doc.draw_row("Patient", &detail.visit.patient_name, FONT_BODY, true);
    doc.draw_row(
        "CNIC",
        patient.as_ref().and_then(|value| value.cnic.as_deref()).unwrap_or("no CNIC"),
        FONT_BODY,
        false,
    );
    doc.draw_row(
        "Phone",
        patient.as_ref().and_then(|value| value.phone.as_deref()).unwrap_or("-"),
        FONT_BODY,
        false,
    );
    if let Some(doctor) = doctor {
        doc.draw_row("Doctor", &doctor.name, FONT_BODY, false);
    }
    doc.draw_divider();
    doc.draw_row("ITEM", "AMOUNT", FONT_BODY, true);
    doc.draw_divider();

    for charge in &charges {
        if let Some(profile) = profiles.iter().find(|line| line.name == charge.description) {
            doc.draw_item_row(&profile.name, "1", &format_pkr(charge.amount_paise));
            for test in &profile.tests {
                doc.draw_indented(&format!("- {test}"), FONT_SMALL, 3.0);
            }
        } else {
            doc.draw_item_row(&charge.description, "1", &format_pkr(charge.amount_paise));
        }
    }

    doc.draw_divider();
    doc.draw_row("SUBTOTAL", &format_pkr(subtotal), FONT_BODY, true);
    for method in ["cash", "card", "online"] {
        let paid: i64 = charges
            .iter()
            .filter(|charge| charge.paid_method.as_deref() == Some(method))
            .map(|charge| charge.amount_paise)
            .sum();
        if paid > 0 {
            let label = format!("PAID ({})", capitalize(method));
            doc.draw_row(&label, &format_pkr(paid), FONT_BODY, false);
        }
    }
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
    if balance > 0 {
        doc.blank(1.0);
        doc.draw_double_divider();
        doc.draw_row("BALANCE DUE", &format_pkr(balance), FONT_BODY, true);
        doc.draw_double_divider();
    }
    doc.draw_divider();
    if let Some(shift) = shift {
        doc.draw_row("Cashier", shift.opened_by.as_deref().unwrap_or("-"), FONT_SMALL, false);
        doc.draw_row("Shift", &shift.shift_type, FONT_SMALL, false);
    }
    doc.draw_double_divider();
    doc.blank(2.0);
    for line in footer.replace("\\n", "\n").lines() {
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

fn profile_lines(connection: &rusqlite::Connection, visit_id: i64) -> Result<Vec<ProfileLine>, AppError> {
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
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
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
