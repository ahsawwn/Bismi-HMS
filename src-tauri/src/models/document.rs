use serde::{Deserialize, Serialize};

/// One generated PDF kept in the patient's document library. `filePath` is
/// relative to `documents/patients/`; `createdAt` is UTC `YYYY-MM-DD HH:MM:SS`.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedDocument {
    pub id: i64,
    pub patient_id: i64,
    pub visit_id: Option<i64>,
    pub kind: String,
    pub ref_table: Option<String>,
    pub ref_id: Option<i64>,
    pub file_path: String,
    pub file_name: String,
    pub size_bytes: i64,
    pub created_at: String,
    pub created_by_name: Option<String>,
}

/// What a client says it just generated. The server works out the patient and
/// visit from the reference, so clients never choose where a file lands.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveDocumentInput {
    pub kind: String,
    pub ref_table: String,
    pub ref_id: i64,
}

/// A library row with the patient's name, for lists across patients.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentDocument {
    #[serde(flatten)]
    pub document: SavedDocument,
    pub patient_name: Option<String>,
}
