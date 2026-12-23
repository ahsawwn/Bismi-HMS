use serde::{Deserialize, Serialize};

/// A printer target: ESC/POS raw bytes (80mm) or a spooled PDF (A4/desk).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrinterTarget {
    Thermal,
    Desk,
    None,
}

impl PrinterTarget {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "thermal" => Some(Self::Thermal),
            "desk" => Some(Self::Desk),
            "none" => Some(Self::None),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PrinterStatus {
    Ready,
    Offline,
    Paused,
    Error,
    Unknown,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrinterInfo {
    pub name: String,
    pub is_default: bool,
    pub status: PrinterStatus,
    pub driver_name: String,
    pub port_name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrinterListResult {
    pub printers: Vec<PrinterInfo>,
    pub error: Option<String>,
    pub configured_thermal: Option<String>,
    pub configured_desk: Option<String>,
    pub thermal_found: bool,
    pub desk_found: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TestPrintResult {
    pub printer_name: String,
    pub message: String,
}

/// One row of the document → printer routing table.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoutingKindInfo {
    pub kind: &'static str,
    pub label: &'static str,
    /// Targets this document kind can sensibly be sent to. ESC/POS-only
    /// slips can never go to an arbitrary A4 printer (they are raw bytes),
    /// so they omit `desk`.
    pub allowed: &'static [&'static str],
    pub default: &'static str,
}

pub const ROUTING_KINDS: &[RoutingKindInfo] = &[
    RoutingKindInfo { kind: "token_80mm", label: "Token slip (80mm)", allowed: &["thermal", "none"], default: "thermal" },
    RoutingKindInfo { kind: "iv_slip", label: "IV slip (80mm)", allowed: &["thermal", "none"], default: "thermal" },
    RoutingKindInfo { kind: "walkin_lab_receipt", label: "Walk-in lab receipt (80mm)", allowed: &["thermal", "none"], default: "thermal" },
    RoutingKindInfo { kind: "blood_issue_slip", label: "Blood issue slip (80mm)", allowed: &["thermal", "none"], default: "thermal" },
    RoutingKindInfo { kind: "ot_booking_slip", label: "OT booking slip (80mm)", allowed: &["thermal", "none"], default: "thermal" },
    RoutingKindInfo { kind: "invoice", label: "Invoice receipt", allowed: &["thermal", "desk", "none"], default: "thermal" },
    RoutingKindInfo { kind: "prescription", label: "Prescription (A4)", allowed: &["desk", "none"], default: "desk" },
    RoutingKindInfo { kind: "lab_report", label: "Lab report (A4)", allowed: &["desk", "none"], default: "desk" },
    RoutingKindInfo { kind: "packet", label: "Report packet (A4)", allowed: &["desk", "none"], default: "desk" },
];

pub fn routing_kind(kind: &str) -> Option<&'static RoutingKindInfo> {
    ROUTING_KINDS.iter().find(|row| row.kind == kind)
}
