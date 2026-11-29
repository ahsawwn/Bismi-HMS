use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::errors::AppError;

/// Persists bytes already rendered by pdfme. This service deliberately knows
/// nothing about PDF structure — it only chooses a safe host file name.
pub fn save(bytes: &[u8], default_name: &str) -> Result<String, AppError> {
    if bytes.is_empty() {
        return Err(AppError::Validation("PDF bytes are empty".into()));
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    let safe_name = safe_file_name(default_name);
    let directory = print_directory();
    std::fs::create_dir_all(&directory)?;
    let path = directory.join(format!("{stamp}-{safe_name}"));
    std::fs::write(&path, bytes)?;
    Ok(path.to_string_lossy().into_owned())
}

fn print_directory() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE")
                .map(|home| PathBuf::from(home).join("AppData").join("Roaming"))
        })
        .unwrap_or_else(std::env::temp_dir)
        .join("bismi-complex-hospital")
        .join("prints")
}

pub(crate) fn safe_file_name(input: &str) -> String {
    let stem = Path::new(input)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or("document");
    let filtered: String = stem
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                character
            } else {
                '-'
            }
        })
        .take(80)
        .collect();
    let cleaned = filtered.trim_matches('-');
    format!(
        "{}.pdf",
        if cleaned.is_empty() {
            "document"
        } else {
            cleaned
        }
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_payloads() {
        assert!(save(&[], "x.pdf").is_err());
    }

    #[test]
    fn sanitizes_file_names() {
        assert_eq!(safe_file_name("../evil name!.pdf"), "evil-name.pdf");
    }
}
