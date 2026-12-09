//! The document kinds the library accepts, which of them carry money, and
//! how a reference is written into a file name.

/// Every kind a client may save. Anything else is refused.
pub const KINDS: [&str; 18] = [
    "prescription", "lab_report", "invoice_a4", "invoice_a4_half", "invoice_80mm", "token",
    "iv_slip", "us_report", "operative_notes", "surgical_checklist", "ot_booking",
    "transfusion", "cross_match", "blood_issue", "patient_statement", "patient_summary",
    "visit_packet", "walkin_lab_receipt",
];

/// Kinds that print amounts: only desk and finance logins save, list or open
/// them (doctors, lab and nurses never see money).
const MONEY_KINDS: [&str; 8] = [
    "invoice_a4", "invoice_a4_half", "invoice_80mm", "token", "patient_statement",
    "patient_summary", "visit_packet", "walkin_lab_receipt",
];

pub fn is_known(kind: &str) -> bool {
    KINDS.contains(&kind)
}

pub fn has_money(kind: &str) -> bool {
    MONEY_KINDS.contains(&kind)
}

/// `visit-142`, `order-38`, … — the `{ref}` part of `{date}_{kind}_{ref}.pdf`.
pub fn ref_label(table: &str, id: i64) -> Option<String> {
    let prefix = match table {
        "visit" => "visit",
        "patient" => "patient",
        "lab_order" => "order",
        "surgery" => "surgery",
        "ultrasound_report" => "us",
        "blood_request" => "request",
        "transfusion" => "transfusion",
        _ => return None,
    };
    Some(format!("{prefix}-{id}"))
}
