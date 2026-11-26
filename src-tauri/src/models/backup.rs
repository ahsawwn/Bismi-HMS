use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreResult {
    /// Path of the automatic backup taken before the restore, so a bad backup
    /// file can never destroy the current database without a way back.
    pub safety_backup: String,
}
