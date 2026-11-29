//! User-editable POS-80 receipt appearance, loaded from saved settings.

use rusqlite::Connection;

use crate::db::repositories::settings_repo;
use crate::errors::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HospitalFont {
    Regular,
    Bold,
    DoubleHeight,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThermalStyle {
    pub logo_enabled: bool,
    pub hospital_font: HospitalFont,
    pub line_gap_dots: u8,
    pub columns: usize,
}

impl Default for ThermalStyle {
    fn default() -> Self {
        Self {
            logo_enabled: true,
            hospital_font: HospitalFont::Bold,
            line_gap_dots: 4,
            columns: 48,
        }
    }
}

impl ThermalStyle {
    /// Unknown or legacy values fall back to the verified hybrid receipt.
    pub fn from_connection(connection: &Connection) -> Result<Self, AppError> {
        let get = |key: &str| settings_repo::get(connection, key);
        let flag = |key: &str, fallback: bool| -> Result<bool, AppError> {
            Ok(get(key)?
                .as_deref()
                .map(|value| value.eq_ignore_ascii_case("true"))
                .unwrap_or(fallback))
        };
        let hospital_font = match get("print.thermal_hospital_font")?.as_deref() {
            Some("regular") => HospitalFont::Regular,
            Some("double-height") => HospitalFont::DoubleHeight,
            _ => HospitalFont::Bold,
        };
        let line_gap_dots = get("print.thermal_line_gap_dots")?
            .as_deref()
            .and_then(|value| value.trim().parse::<u8>().ok())
            .unwrap_or(4)
            .min(8);
        let columns = if get("print.thermal_paper_width")?.as_deref() == Some("58mm") {
            32
        } else {
            48
        };
        Ok(Self {
            logo_enabled: flag("print.thermal_logo_enabled", true)?,
            hospital_font,
            line_gap_dots,
            columns,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{self, repositories::settings_repo};
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn falls_back_then_reads_saved_receipt_style() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("bch-style-{nanos}.db"));
        db::run_migrations(&path).expect("migrations");
        let connection = db::open(&path).expect("open");
        assert_eq!(
            ThermalStyle::from_connection(&connection).unwrap(),
            ThermalStyle::default()
        );

        settings_repo::set(&connection, "print.thermal_logo_enabled", "false").unwrap();
        settings_repo::set(&connection, "print.thermal_hospital_font", "double-height").unwrap();
        settings_repo::set(&connection, "print.thermal_line_gap_dots", "9").unwrap();
        settings_repo::set(&connection, "print.thermal_paper_width", "58mm").unwrap();
        let style = ThermalStyle::from_connection(&connection).unwrap();
        assert!(!style.logo_enabled);
        assert_eq!(style.hospital_font, HospitalFont::DoubleHeight);
        assert_eq!(style.line_gap_dots, 8);
        assert_eq!(style.columns, 32);
        drop(connection);
        std::fs::remove_file(path).ok();
    }
}
