//! IV slip drawn for the 80mm PDF fallback and as raw ESC/POS for the desk printer.

use super::{IvSlip, IvSlipItem};
use crate::services::reports::escpos_writer::EscPos;
use crate::services::reports::pdf::pdf_thermal::{ThermalDoc, FONT_BODY, FONT_SMALL, THERMAL_WIDTH_MM};
use crate::services::reports::thermal_style::ThermalStyle;

pub(super) const TITLE: &str = "IV MEDICATION SLIP";
pub(super) const PRESENT: &str = "Present this slip at pharmacy to collect medication";

/// "Token A-012 · 02 Dec 2026 · 10:30 AM", without a token when none was issued.
pub(super) fn meta_line(slip: &IvSlip) -> String {
    let mut parts = Vec::new();
    if let Some(token) = slip.token_label.as_deref() {
        parts.push(format!("Token {token}"));
    }
    parts.push(slip.date.clone());
    parts.push(slip.time.clone());
    parts.join(" · ")
}

pub(super) fn patient_line(slip: &IvSlip) -> String {
    match slip.cnic.as_deref() {
        Some(cnic) => format!("{} · {cnic}", slip.patient_name),
        None => slip.patient_name.clone(),
    }
}

pub(super) fn fluid_line(item: &IvSlipItem) -> String {
    match item.volume.as_deref() {
        Some(volume) => format!("{} {volume}", item.fluid),
        None => item.fluid.clone(),
    }
}

/// "Rate: 100 ml/hr · Duration: 4 hr", or None when neither was given.
pub(super) fn rate_line(item: &IvSlipItem) -> Option<String> {
    let parts: Vec<String> = [
        item.rate.as_deref().map(|rate| format!("Rate: {rate}")),
        item.duration.as_deref().map(|duration| format!("Duration: {duration}")),
    ]
    .into_iter()
    .flatten()
    .collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

pub fn build(slip: &IvSlip) -> ThermalDoc {
    let mut doc = ThermalDoc::new(THERMAL_WIDTH_MM);
    doc.draw_centered(&slip.hospital_name, FONT_SMALL, false);
    doc.draw_centered(TITLE, 10.0, true);
    doc.draw_dashed_divider();
    doc.draw_paragraph(&meta_line(slip), FONT_BODY);
    doc.draw_paragraph(&patient_line(slip), 9.0);
    doc.draw_paragraph(&format!("Doctor: {}", slip.doctor_name), FONT_BODY);
    doc.draw_dashed_divider();
    doc.draw_section("Prescribed IV:");
    for item in &slip.items {
        doc.blank(0.6);
        doc.draw_bold_paragraph(&fluid_line(item), 9.0);
        if let Some(rate) = rate_line(item) {
            doc.draw_paragraph(&rate, FONT_BODY);
        }
        for additive in &item.additives {
            doc.draw_indented(&format!("+ {additive}"), FONT_BODY, 3.0);
        }
        if let Some(notes) = item.notes.as_deref() {
            doc.draw_indented(notes, FONT_SMALL, 3.0);
        }
    }
    doc.draw_dashed_divider();
    doc.draw_centered(PRESENT, FONT_SMALL, false);
    doc.draw_centered(&format!("Verification code: {}", slip.verification_code), FONT_SMALL, true);
    doc.draw_dashed_divider();
    doc
}

pub fn escpos(slip: &IvSlip, style: ThermalStyle) -> Vec<u8> {
    let mut out = EscPos::styled(style);
    out.align(1);
    out.fitted_line(&slip.hospital_name);
    out.bold(true);
    out.line(TITLE);
    out.bold(false);
    out.align(0);
    out.rule('-');
    out.paragraph(&meta_line(slip));
    out.paragraph(&patient_line(slip));
    out.paragraph(&format!("Doctor: {}", slip.doctor_name));
    out.rule('-');
    out.section("PRESCRIBED IV:");
    for item in &slip.items {
        out.bold(true);
        out.paragraph(&fluid_line(item));
        out.bold(false);
        if let Some(rate) = rate_line(item) {
            out.paragraph(&rate);
        }
        for additive in &item.additives {
            out.paragraph(&format!("  + {additive}"));
        }
        if let Some(notes) = item.notes.as_deref() {
            out.paragraph(&format!("  {notes}"));
        }
    }
    out.rule('-');
    out.align(1);
    out.paragraph(PRESENT);
    out.bold(true);
    out.line(&format!("Verification code: {}", slip.verification_code));
    out.bold(false);
    out.align(0);
    out.rule('-');
    out.finish()
}
