//! Spool ordinary PDFs through the OS print verb. 80mm receipts no longer use
//! this path; they are sent as raw ESC/POS bytes by `raw_print`.

use std::path::Path;
use std::process::Command;

use crate::errors::AppError;

fn spool_error(message: String) -> AppError {
    AppError::Domain {
        code: "PRINT_SPOOL_FAILED",
        message: format!("Could not send the PDF to the printer: {message}"),
    }
}

/// Keep spool failures short and actionable; PowerShell stack traces and
/// `At line:…` blocks must never reach a receptionist as a toast.
fn clean_detail(output: &std::process::Output) -> String {
    let raw = command_detail(output);
    let first_line = raw
        .lines()
        .map(str::trim)
        .find(|line| {
            !line.is_empty()
                && !line.starts_with("At line:")
                && !line.starts_with("+")
                && !line.starts_with("CategoryInfo")
                && !line.starts_with("FullyQualifiedErrorId")
        })
        .unwrap_or("")
        .trim_start_matches(|c: char| c == '+' || c.is_whitespace())
        .to_string();
    let mut detail = first_line.replace('\r', " ");
    if detail.chars().count() > 160 {
        detail = detail.chars().take(157).collect::<String>() + "...";
    }
    detail
}

/// `printer` is optional: when set, it is made the Windows default for the
/// duration of the print verb (there is no way to target `Start-Process
/// -Verb Print` at a non-default printer directly), then the previous
/// default is restored even if printing fails.
#[cfg(target_os = "windows")]
fn powershell_print_script(path: &Path, printer: Option<&str>) -> String {
    let escaped = path.to_string_lossy().replace('\'', "''");
    let target = printer.map(|name| name.replace('\'', "''")).unwrap_or_default();
    format!(
        "$ErrorActionPreference='Stop'\n\
         $pdf = '{escaped}'\n\
         $target = '{target}'\n\
         $network = New-Object -ComObject WScript.Network\n\
         $prior = (Get-CimInstance Win32_Printer | Where-Object {{ $_.Default }}).Name\n\
         try {{\n\
         \x20 if ($target -ne '') {{\n\
         \x20 \x20 if (-not (Get-Printer -Name $target -ErrorAction SilentlyContinue)) {{\n\
         \x20 \x20 \x20 'PRINTER_NOT_FOUND'\n\
         \x20 \x20 \x20 exit 6\n\
         \x20 \x20 }}\n\
         \x20 \x20 $network.SetDefaultPrinter($target)\n\
         \x20 }}\n\
         \x20 if (-not @(Get-CimInstance Win32_Printer | Where-Object {{ $_.Default }}).Count) {{\n\
         \x20 \x20 'NO_DEFAULT_PRINTER'\n\
         \x20 \x20 exit 3\n\
         \x20 }}\n\
         \x20 try {{\n\
         \x20 \x20 Start-Process -LiteralPath $pdf -Verb Print -ErrorAction Stop | Out-Null\n\
         \x20 \x20 exit 0\n\
         \x20 }} catch {{\n\
         \x20 \x20 $shell = New-Object -ComObject Shell.Application\n\
         \x20 \x20 $folder = $shell.Namespace([System.IO.Path]::GetDirectoryName($pdf))\n\
         \x20 \x20 $item = $folder.ParseName([System.IO.Path]::GetFileName($pdf))\n\
         \x20 \x20 $verb = @($item.Verbs() | Where-Object {{ ($_.Name -replace '&', '') -eq 'Print' }})[0]\n\
         \x20 \x20 if (-not $verb) {{ 'NO_PDF_READER'; exit 4 }}\n\
         \x20 \x20 try {{\n\
         \x20 \x20 \x20 $verb.DoIt()\n\
         \x20 \x20 \x20 exit 0\n\
         \x20 \x20 }} catch {{\n\
         \x20 \x20 \x20 'PRINT_FAILED: ' + $_.Exception.Message\n\
         \x20 \x20 \x20 exit 5\n\
         \x20 \x20 }}\n\
         \x20 }}\n\
         }} finally {{\n\
         \x20 if ($target -ne '' -and $prior -and $prior -ne $target) {{\n\
         \x20 \x20 $network.SetDefaultPrinter($prior)\n\
         \x20 }}\n\
         }}\n"
    )
}

fn command_detail(output: &std::process::Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    [stderr, stdout]
        .into_iter()
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Spools to a named printer (made the Windows default only for the
/// duration of the print verb), or to the current default when `printer`
/// is `None`/empty.
pub fn spool_to(path: &Path, printer: Option<&str>) -> Result<(), AppError> {
    let printer = printer.map(str::trim).filter(|name| !name.is_empty());
    #[cfg(target_os = "windows")]
    use std::os::windows::process::CommandExt;
    #[cfg(target_os = "windows")]
    let output = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
        ])
        .arg(powershell_print_script(path, printer))
        .creation_flags(crate::services::printer_service::CREATE_NO_WINDOW)
        .output()
        .map_err(|error| spool_error(error.to_string()))?;
    #[cfg(not(target_os = "windows"))]
    let output = {
        let mut command = Command::new("lp");
        if let Some(name) = printer {
            command.args(["-d", name]);
        }
        command
            .arg(path)
            .output()
            .map_err(|error| spool_error(error.to_string()))?
    };

    #[cfg(target_os = "windows")]
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if stdout.contains("PRINTER_NOT_FOUND") {
            return Err(AppError::Domain {
                code: "PRINT_PRINTER_NOT_FOUND",
                message: "That printer is not available in Windows. Check the printer or pick another in Settings → Printing.".into(),
            });
        }
        if stdout.contains("NO_DEFAULT_PRINTER") {
            return Err(AppError::Domain {
                code: "PRINT_NO_PRINTER",
                message:
                    "No default printer is set. Choose one in Windows Settings, then try again."
                        .into(),
            });
        }
        if stdout.contains("NO_PDF_READER") {
            return Err(AppError::Domain {
                code: "PRINT_READER_MISSING",
                message: "No PDF reader is registered for printing. Install a PDF reader (for example SumatraPDF), or open the PDF and print it from there.".into(),
            });
        }
    }

    if output.status.success() {
        Ok(())
    } else {
        let detail = clean_detail(&output);
        Err(spool_error(if detail.is_empty() {
            #[cfg(target_os = "windows")]
            let fallback = format!("print command exited with {}", output.status);
            #[cfg(not(target_os = "windows"))]
            let fallback = format!("lp exited with {}", output.status);
            fallback
        } else {
            detail
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(target_os = "windows")]
    use std::os::windows::process::ExitStatusExt;

    #[test]
    fn clean_detail_keeps_only_the_first_error_line() {
        #[cfg(target_os = "windows")]
        let status = std::process::ExitStatus::from_raw(1u32);
        #[cfg(not(target_os = "windows"))]
        let status = std::process::ExitStatus::from(256i32);
        let output = std::process::Output {
            status,
            stdout: Vec::new(),
            stderr: b"Print failed: access denied\r\nAt line:1 char:2\r\n+ throw 'x'\r\nFullyQualifiedErrorId: x".to_vec(),
        };
        assert_eq!(clean_detail(&output), "Print failed: access denied");
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn powershell_print_script_uses_actionable_sentinels() {
        let script = powershell_print_script(Path::new(r"C:\Hospital's reports\rx.pdf"), None);
        assert!(script.contains("'C:\\Hospital''s reports\\rx.pdf'"));
        assert!(script.contains("-Verb Print"));
        assert!(script.contains("NO_DEFAULT_PRINTER"));
        assert!(script.contains("NO_PDF_READER"));
        assert!(script.contains("$verb.DoIt()"));
        assert!(!script.contains("throw 'No PDF print verb"));
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn powershell_print_script_targets_a_named_printer_and_restores_the_prior_default() {
        let script = powershell_print_script(Path::new(r"C:\rx.pdf"), Some("POS-80"));
        assert!(script.contains("$target = 'POS-80'"));
        assert!(script.contains("$network.SetDefaultPrinter($target)"));
        assert!(script.contains("PRINTER_NOT_FOUND"));
        assert!(script.contains("$network.SetDefaultPrinter($prior)"));
    }
}
