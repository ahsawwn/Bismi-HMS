use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("file system error: {0}")]
    Io(#[from] std::io::Error),

    #[error("invalid input: {0}")]
    Validation(String),

    #[error("record not found: {0}")]
    NotFound(String),

    #[error("password hashing error: {0}")]
    PasswordHash(#[from] argon2::password_hash::Error),

    #[error("pdf generation error: {0}")]
    Pdf(#[from] printpdf::Error),

    #[error("invariant violated: {0}")]
    InvariantViolated(String),

    /// The phone or CNIC already belongs to other patient records. The IDs
    /// travel with the error so the desk can choose; never auto-merge.
    #[error("{message}")]
    PatientMatch {
        code: &'static str,
        message: String,
        ids: Vec<i64>,
    },

    #[error("{message}")]
    Domain { code: &'static str, message: String },

    /// A domain error whose JSON `data` tells the client what to do next
    /// (e.g. `SHIFT_ALREADY_OPEN` names the shift and its state).
    #[error("{message}")]
    WithData {
        code: &'static str,
        message: String,
        data: serde_json::Value,
    },
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Database(_) => "DATABASE_ERROR",
            Self::Io(_) => "FILE_SYSTEM_ERROR",
            Self::Validation(_) => "VALIDATION_ERROR",
            Self::NotFound(_) => "NOT_FOUND",
            Self::PasswordHash(_) => "PASSWORD_ERROR",
            Self::Pdf(_) => "PDF_ERROR",
            Self::InvariantViolated(_) => "INVARIANT_VIOLATED",
            Self::PatientMatch { code, .. } => code,
            Self::Domain { code, .. } => code,
            Self::WithData { code, .. } => code,
        }
    }

    pub fn with_data(code: &'static str, message: impl Into<String>, data: serde_json::Value) -> Self {
        Self::WithData { code, message: message.into(), data }
    }

    /// Structured detail attached to the error, if any.
    pub fn data(&self) -> Option<&serde_json::Value> {
        match self {
            Self::WithData { data, .. } => Some(data),
            _ => None,
        }
    }
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    code: &'static str,
    message: &'a str,
    /// Same spelling as the HTTP body; the SPA reads `patientIds` on both doors.
    #[serde(rename = "patientIds", skip_serializing_if = "Option::is_none")]
    patient_ids: Option<&'a [i64]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<&'a serde_json::Value>,
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let patient_ids = match self {
            Self::PatientMatch { ids, .. } => Some(ids.as_slice()),
            _ => None,
        };
        ErrorBody {
            code: self.code(),
            message: &self.to_string(),
            patient_ids,
            data: self.data(),
        }
        .serialize(serializer)
    }
}

impl AppError {
    /// Patient IDs attached to the error, if any.
    pub fn patient_ids(&self) -> Option<&[i64]> {
        match self {
            Self::PatientMatch { ids, .. } => Some(ids),
            _ => None,
        }
    }
}
