//! Windows (or CUPS, dev-only) printer discovery, status and test prints,
//! plus the document-routing safety gate (`check_before_print`). Every
//! physical print in the app calls that gate first, so a missing/offline
//! printer fails loudly with a stable code instead of silently dropping or
//! mis-sending a job. See `docs/features.md` for the routing table design.

use std::path::Path;
use std::process::Command;

use serde::Deserialize;

use crate::errors::AppError;
use crate::models::printer::{routing_kind, PrinterInfo, PrinterListResult, PrinterStatus, PrinterTarget, TestPrintResult};
use crate::services::{pdf_spool, raw_print, report_service, settings_service};

#[derive(Debug, Deserialize)]
struct RawPrinter {
    #[serde(rename = "Name")]
    name: Option<String>,
    #[serde(rename = "PrinterStatus")]
    printer_status: Option<String>,
    #[serde(rename = "DriverName")]
    driver_name: Option<String>,
    #[serde(rename = "PortName")]
    port_name: Option<String>,
}

/// `Get-Printer` status names. It is a flag set, so several can be joined with
/// commas ("Offline, PaperOut"); the most serious one decides.
fn status_from_text(text: &str) -> PrinterStatus {
    let mut result = PrinterStatus::Unknown;
    for flag in text.split(',').map(|flag| flag.trim().to_lowercase()) {
        let status = match flag.as_str() {
            "" | "serverunknown" => continue,
            "normal" | "idle" | "ready" | "printing" | "busy" | "processing" | "ioactive" | "waiting"
            | "initializing" | "warmingup" | "powersave" | "tonerlow" | "manualfeed" => PrinterStatus::Ready,
            "offline" | "serveroffline" | "notavailable" => PrinterStatus::Offline,
            "paused" => PrinterStatus::Paused,
            _ => PrinterStatus::Error,
        };
        let rank = |status: PrinterStatus| match status {
            PrinterStatus::Unknown => 0,
            PrinterStatus::Ready => 1,
            PrinterStatus::Paused => 2,
            PrinterStatus::Error => 3,
            PrinterStatus::Offline => 4,
        };
        if rank(status) > rank(result) {
            result = status;
        }
    }
    result
}

/// Asked for by name: as a number, Windows' status codes are easy to misread.
#[cfg(target_os = "windows")]
const LIST_SCRIPT: &str = "[Console]::OutputEncoding = [Text.Encoding]::UTF8; \
    Get-Printer | Select-Object Name,DriverName,PortName,@{n='PrinterStatus';e={\"$($_.PrinterStatus)\"}} | \
    ConvertTo-Json -Compress";

/// Keeps PowerShell from flashing a console window over the app on each print.
#[cfg(target_os = "windows")]
pub(crate) const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[cfg(target_os = "windows")]
fn list_from_os() -> Result<Vec<PrinterInfo>, String> {
    use std::os::windows::process::CommandExt;
    let output = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            LIST_SCRIPT,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if detail.is_empty() {
            "PowerShell could not list the Windows printers.".into()
        } else {
            detail
        });
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let trimmed = stdout.trim_start_matches('\u{feff}').trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    // Get-Printer | ConvertTo-Json emits a bare object, not a one-item array,
    // when there is exactly one printer installed.
    let raw: Vec<RawPrinter> = if trimmed.starts_with('[') {
        serde_json::from_str(trimmed).map_err(|error| error.to_string())?
    } else {
        vec![serde_json::from_str(trimmed).map_err(|error| error.to_string())?]
    };
    let default = raw_print::default_printer();
    Ok(raw
        .into_iter()
        .filter_map(|printer| {
            let name = printer.name?;
            Some(PrinterInfo {
                is_default: default.as_deref() == Some(name.as_str()),
                name,
                status: status_from_text(&printer.printer_status.unwrap_or_default()),
                driver_name: printer.driver_name.unwrap_or_default(),
                port_name: printer.port_name.unwrap_or_default(),
            })
        })
        .collect())
}

/// Dev-only: `lpstat -p` gives name + enabled/disabled, nothing finer.
#[cfg(not(target_os = "windows"))]
fn list_from_os() -> Result<Vec<PrinterInfo>, String> {
    let output = Command::new("lpstat")
        .arg("-p")
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Ok(Vec::new());
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(text
        .lines()
        .filter_map(|line| {
            let rest = line.strip_prefix("printer ")?;
            let name = rest.split_whitespace().next()?.to_owned();
            let status = if line.contains("disabled") {
                PrinterStatus::Offline
            } else {
                PrinterStatus::Unknown
            };
            Some(PrinterInfo { name, is_default: false, status, driver_name: String::new(), port_name: String::new() })
        })
        .collect())
}

/// Lists Windows' own printers plus which configured name(s) are/aren't
/// among them, so the Settings page can show "Configured printer not found
/// in Windows" without a second round trip.
pub fn list_printers(db_path: &Path) -> Result<PrinterListResult, AppError> {
    let (printers, error) = match list_from_os() {
        Ok(list) => (list, None),
        Err(message) => (Vec::new(), Some(message)),
    };
    let configured_thermal = settings_service::thermal_printer_name(db_path)?;
    let configured_desk = settings_service::desk_printer_name(db_path)?;
    let found = |configured: &Option<String>| match configured {
        Some(name) => printers.iter().any(|printer| &printer.name == name),
        None => true,
    };
    let thermal_found = found(&configured_thermal);
    let desk_found = found(&configured_desk);
    Ok(PrinterListResult {
        printers,
        error,
        configured_thermal,
        configured_desk,
        thermal_found,
        desk_found,
    })
}

/// Opens Windows' own "Printers & scanners" page. No-op elsewhere.
pub fn open_windows_printer_settings() -> Result<(), AppError> {
    #[cfg(target_os = "windows")]
    {
        Command::new("cmd")
            .args(["/C", "start", "", "ms-settings:printers"])
            .spawn()
            .map_err(|error| AppError::Domain {
                code: "OPEN_SETTINGS_FAILED",
                message: format!("Could not open Windows printer settings: {error}"),
            })?;
    }
    Ok(())
}

/// Configured-name + Windows-existence check for an already-decided target
/// (thermal or desk), with no "disabled" semantics — used when the caller,
/// not the routing table, picked the target explicitly (the per-invoice
/// 80mm/half-A4 override, or a Test Print).
pub fn check_target(db_path: &Path, target: PrinterTarget) -> Result<String, AppError> {
    let kind_label = if target == PrinterTarget::Thermal { "thermal" } else { "A4" };
    let configured = match target {
        PrinterTarget::Thermal => settings_service::thermal_printer_name(db_path)?,
        PrinterTarget::Desk => settings_service::desk_printer_name(db_path)?,
        PrinterTarget::None => None,
    };
    let Some(name) = configured else {
        return Err(AppError::Domain {
            code: "PRINT_NOT_CONFIGURED",
            message: format!("No {kind_label} printer configured. Go to Settings → Printing."),
        });
    };
    // Best-effort: if Windows can't be asked right now, don't block the
    // print on that account — the raw/spool attempt below surfaces its own
    // actionable OS error if the name really is gone.
    if let Ok(list) = list_from_os() {
        if !list.is_empty() && !list.iter().any(|printer| printer.name == name) {
            return Err(AppError::Domain {
                code: "PRINT_PRINTER_NOT_FOUND",
                message: format!(
                    "{name} is not available in Windows. Check the printer or pick another in Settings → Printing."
                ),
            });
        }
    }
    Ok(name)
}

/// The gate every physical print path calls first. Resolves `kind` (see
/// `models::printer::ROUTING_KINDS`) through `print.routing`, then refuses
/// with a stable code if printing is disabled for that kind, no printer
/// name is saved, or the saved name is not among Windows' own printers.
pub fn check_before_print(db_path: &Path, kind: &str) -> Result<(PrinterTarget, String), AppError> {
    let route = settings_service::routing_for(db_path, kind)?;
    let target = PrinterTarget::parse(&route).unwrap_or(PrinterTarget::None);
    if target == PrinterTarget::None {
        let label = routing_kind(kind).map(|row| row.label).unwrap_or(kind);
        return Err(AppError::Domain {
            code: "PRINT_DISABLED",
            message: format!("Printing is disabled for {label} — Settings → Printing."),
        });
    }
    let name = check_target(db_path, target)?;
    Ok((target, name))
}

fn no_printer_configured() -> AppError {
    AppError::Domain {
        code: "NO_PRINTER",
        message: "No printer is configured. Pick one above, then Save.".into(),
    }
}

/// A short test job on the given printer kind, using exactly the delivery
/// path (`raw_print` / `pdf_spool`) real documents use.
pub fn test_print(db_path: &Path, target: &str) -> Result<TestPrintResult, AppError> {
    let target = PrinterTarget::parse(target)
        .filter(|value| *value != PrinterTarget::None)
        .ok_or_else(|| AppError::Validation("target must be 'thermal' or 'desk'".into()))?;
    let name = match target {
        PrinterTarget::Thermal => settings_service::thermal_printer_name(db_path)?,
        PrinterTarget::Desk => settings_service::desk_printer_name(db_path)?,
        PrinterTarget::None => None,
    }
    .ok_or_else(no_printer_configured)?;

    match target {
        PrinterTarget::Thermal => {
            let mut receipt = crate::services::reports::escpos_writer::EscPos::styled(
                crate::services::reports::thermal_style::ThermalStyle::from_connection(&crate::db::open(db_path)?)?,
            );
            receipt.align(1);
            receipt.bold(true);
            receipt.line("TEST PRINT");
            receipt.bold(false);
            receipt.align(0);
            receipt.rule('-');
            receipt.line(&format!("Printer: {name}"));
            receipt.line("If you can read this clearly, the");
            receipt.line("80mm printer is set up correctly.");
            let bytes = receipt.finish();
            raw_print::print_to(&bytes, Some(&name))?;
        }
        PrinterTarget::Desk => {
            let mut pdf = crate::reports::pdf::PdfReport::new("Test print")?;
            pdf.section("Test print");
            pdf.key_value("Printer", &name);
            pdf.paragraph("If you can read this page, the A4 printer is set up correctly.");
            let bytes = pdf.into_bytes()?;
            let path = report_service::save_print_request_bytes(&bytes)?;
            pdf_spool::spool_to(&path, Some(&name))?;
        }
        PrinterTarget::None => unreachable!(),
    }
    Ok(TestPrintResult { printer_name: name, message: "Test print sent.".into() })
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;
    use crate::db;
    use crate::db::repositories::settings_repo;

    fn temp_db_path(label: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        std::env::temp_dir().join(format!("bch-printer-service-{label}-{nanos}.db"))
    }

    #[test]
    fn status_from_text_maps_the_common_windows_strings() {
        assert_eq!(status_from_text("Normal"), PrinterStatus::Ready);
        assert_eq!(status_from_text("Offline"), PrinterStatus::Offline);
        assert_eq!(status_from_text("Paused"), PrinterStatus::Paused);
        assert_eq!(status_from_text("Error"), PrinterStatus::Error);
        assert_eq!(status_from_text("DoorOpen"), PrinterStatus::Error);
        assert_eq!(status_from_text("Printing, TonerLow"), PrinterStatus::Ready);
        assert_eq!(status_from_text("PaperOut, Offline"), PrinterStatus::Offline);
        assert_eq!(status_from_text(""), PrinterStatus::Unknown);
    }

    /// Reads this computer's printers and prints nothing on them:
    /// `cargo test --lib this_computers_printers -- --ignored --nocapture`
    #[test]
    #[ignore = "depends on the printers installed here"]
    fn shows_this_computers_printers() {
        for printer in list_from_os().expect("printers") {
            println!("{printer:?}");
        }
    }

    #[test]
    fn check_before_print_refuses_a_disabled_kind() {
        let path = temp_db_path("disabled");
        db::run_migrations(&path).expect("migrations");
        let connection = db::open(&path).expect("open");
        settings_repo::set(&connection, "print.routing", r#"{"token_80mm":"none"}"#)
            .expect("set routing");
        drop(connection);

        let error = check_before_print(&path, "token_80mm").expect_err("disabled");
        assert_eq!(error.code(), "PRINT_DISABLED");
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn check_before_print_refuses_a_kind_with_no_printer_name_saved() {
        let path = temp_db_path("unconfigured");
        db::run_migrations(&path).expect("migrations");

        let error = check_before_print(&path, "token_80mm").expect_err("not configured");
        assert_eq!(error.code(), "PRINT_NOT_CONFIGURED");
        std::fs::remove_file(&path).ok();
    }
}
