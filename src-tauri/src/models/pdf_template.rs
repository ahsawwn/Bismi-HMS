use serde::{Deserialize, Serialize};

/// One row per PDF kind. Built-ins are synthesised by the service until a
/// staff member saves an override, so the table only stores corrections.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PdfTemplate {
    pub id: i64,
    pub kind: String,
    pub name: String,
    pub paper_width_mm: f64,
    pub paper_height_mm: f64,
    pub template_json: String,
    pub is_builtin: bool,
    pub is_active: bool,
    pub version: i64,
    pub updated_at: String,
    pub updated_by: Option<i64>,
    /// Developer credit for this kind, filled only by `get` (render time);
    /// `None` when switched off or for clinical/legal kinds.
    pub credit: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavePdfTemplate {
    pub name: String,
    pub paper_width_mm: f64,
    pub paper_height_mm: f64,
    pub template_json: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatePdfTemplate {
    pub kind: String,
    pub name: String,
    pub paper_width_mm: f64,
    pub paper_height_mm: f64,
    pub template_json: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuplicatePdfTemplate {
    pub new_name: String,
}
