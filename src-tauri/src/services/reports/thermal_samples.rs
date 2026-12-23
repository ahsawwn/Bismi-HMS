//! Writes every 80mm slip (raw printer bytes and PDF) from a database copy to a
//! folder, so they can be looked at without using paper. Nothing is printed.
//!
//! `BCH_THERMAL_DB=copy.db BCH_THERMAL_OUT=dir cargo test --lib thermal_samples -- --ignored`
//! Ids default to 1: `BCH_THERMAL_VISIT`, `BCH_THERMAL_REQUEST`, `BCH_THERMAL_SURGERY`.

use std::path::PathBuf;

use super::pdf::{invoice_receipt, iv_slip, token_slip};
use crate::services::{bloodbank_service, ot_service, walkin_lab_service};

fn id(key: &str) -> i64 {
    std::env::var(key).ok().and_then(|value| value.parse().ok()).unwrap_or(1)
}

#[test]
#[ignore = "needs BCH_THERMAL_DB, a copy of a hospital database"]
fn write_every_slip() {
    let db = PathBuf::from(std::env::var("BCH_THERMAL_DB").expect("BCH_THERMAL_DB"));
    let out = PathBuf::from(std::env::var("BCH_THERMAL_OUT").expect("BCH_THERMAL_OUT"));
    std::fs::create_dir_all(&out).expect("output folder");
    crate::db::run_migrations(&db).expect("migrations");
    let (visit, request, surgery) = (id("BCH_THERMAL_VISIT"), id("BCH_THERMAL_REQUEST"), id("BCH_THERMAL_SURGERY"));
    let receipt = &walkin_lab_service::receipt::escpos_for;
    let slips = [
        ("token", token_slip::escpos(&db, visit), token_slip::bytes(&db, visit)),
        ("invoice", invoice_receipt::escpos(&db, visit), invoice_receipt::bytes(&db, visit)),
        ("iv", iv_slip::escpos_for(&db, visit), iv_slip::bytes(&db, visit)),
        ("walkin", receipt(&db, visit), walkin_lab_service::receipt::bytes(&db, visit)),
        ("blood", bloodbank_service::print::issue_slip_escpos(&db, request), bloodbank_service::print::issue_slip_bytes(&db, request)),
        ("ot", ot_service::print::booking_slip_escpos(&db, surgery), ot_service::print::booking_slip_bytes(&db, surgery)),
    ];
    for (name, raw, pdf) in slips {
        std::fs::write(out.join(format!("{name}.bin")), raw.expect(name)).expect("write");
        std::fs::write(out.join(format!("{name}.pdf")), pdf.expect(name)).expect("write");
    }
}
