use serde::Serialize;

/// Non-sensitive printing choices that reception needs during a visit.
/// Deliberately excludes host paths, server ports and every money setting.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PrintPreferences {
    pub auto_token_slip: bool,
    pub auto_invoice_receipt: bool,
    pub display_show_full_name: bool,
}
