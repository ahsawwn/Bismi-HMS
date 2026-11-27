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

    #[error("{message}")]
    Domain { code: &'static str, message: String },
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
            Self::Domain { code, .. } => code,
        }
    }
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    code: &'static str,
    message: &'a str,
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        ErrorBody {
            code: self.code(),
            message: &self.to_string(),
        }
        .serialize(serializer)
    }
}
