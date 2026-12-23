//! Send raw ESC/POS bytes straight to a thermal printer. No PDF reader or
//! browser is involved: Windows receives a RAW job, CUPS receives raw `lp`.

use crate::errors::AppError;

/// Print to the OS default printer.
pub fn print(bytes: &[u8]) -> Result<(), AppError> {
    platform::print(bytes, None)
}

/// Print to a configured printer name, falling back to the OS default.
pub fn print_to(bytes: &[u8], printer: Option<&str>) -> Result<(), AppError> {
    match printer.map(str::trim).filter(|name| !name.is_empty()) {
        Some(name) => platform::print(bytes, Some(name)),
        None => print(bytes),
    }
}

/// Name of the Windows default printer, if there is one.
#[cfg(target_os = "windows")]
pub fn default_printer() -> Option<String> {
    platform::default_printer().ok()
}

fn raw_error(message: impl Into<String>) -> AppError {
    AppError::Domain {
        code: "PRINT_RAW_FAILED",
        message: format!(
            "Could not send the receipt to the printer: {}",
            message.into()
        ),
    }
}

fn no_printer() -> AppError {
    AppError::Domain {
        code: "PRINT_NO_PRINTER",
        message: "No default printer is set. Choose the POS-80 printer in Windows Settings, then try again.".into(),
    }
}

#[cfg(target_os = "windows")]
mod platform {
    use std::ffi::c_void;
    use std::ptr;

    use super::{no_printer, raw_error};
    use crate::errors::AppError;

    #[repr(C)]
    #[allow(non_snake_case)]
    struct DOC_INFO_1W {
        pDocName: *mut u16,
        pOutputFile: *mut u16,
        pDatatype: *mut u16,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetLastError() -> u32;
    }

    #[link(name = "winspool")]
    extern "system" {
        fn GetDefaultPrinterW(buffer: *mut u16, size: *mut u32) -> i32;
        fn OpenPrinterW(name: *const u16, handle: *mut *mut c_void, defaults: *mut c_void) -> i32;
        fn ClosePrinter(handle: *mut c_void) -> i32;
        fn StartDocPrinterW(handle: *mut c_void, level: u32, info: *const DOC_INFO_1W) -> i32;
        fn StartPagePrinter(handle: *mut c_void) -> i32;
        fn WritePrinter(
            handle: *mut c_void,
            bytes: *const c_void,
            length: u32,
            written: *mut u32,
        ) -> i32;
        fn EndPagePrinter(handle: *mut c_void) -> i32;
        fn EndDocPrinter(handle: *mut c_void) -> i32;
    }

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(Some(0)).collect()
    }

    pub(super) fn default_printer() -> Result<String, AppError> {
        let mut length = 0u32;
        let result = unsafe { GetDefaultPrinterW(ptr::null_mut(), &mut length) };
        if result == 0 && unsafe { GetLastError() } != 122 {
            return Err(no_printer());
        }
        if length == 0 {
            return Err(no_printer());
        }
        let mut buffer = vec![0u16; length as usize];
        if unsafe { GetDefaultPrinterW(buffer.as_mut_ptr(), &mut length) } == 0 {
            return Err(no_printer());
        }
        let end = buffer
            .iter()
            .position(|&unit| unit == 0)
            .unwrap_or(buffer.len());
        Ok(String::from_utf16_lossy(&buffer[..end]))
    }

    pub(super) fn print(bytes: &[u8], printer: Option<&str>) -> Result<(), AppError> {
        let label = match printer.map(str::trim).filter(|name| !name.is_empty()) {
            Some(name) => name.to_owned(),
            None => default_printer()?,
        };
        let name = wide(&label);
        let mut handle = ptr::null_mut();
        if unsafe { OpenPrinterW(name.as_ptr(), &mut handle, ptr::null_mut()) } == 0 {
            let code = unsafe { GetLastError() };
            return Err(raw_error(format!(
                "Windows could not open '{label}' (error {code}). Check the printer name in Settings."
            )));
        }

        let mut doc_name = wide("Bismi 80mm receipt");
        let mut data_type = wide("RAW");
        let info = DOC_INFO_1W {
            pDocName: doc_name.as_mut_ptr(),
            pOutputFile: ptr::null_mut(),
            pDatatype: data_type.as_mut_ptr(),
        };
        let outcome = (|| {
            if unsafe { StartDocPrinterW(handle, 1, &info) } == 0 {
                let code = unsafe { GetLastError() };
                return Err(raw_error(format!(
                    "Windows could not start a raw print job (error {code})."
                )));
            }
            if unsafe { StartPagePrinter(handle) } == 0 {
                let code = unsafe { GetLastError() };
                let _ = unsafe { EndDocPrinter(handle) };
                return Err(raw_error(format!(
                    "The printer did not accept the receipt page (error {code})."
                )));
            }
            let mut written = 0u32;
            let write = unsafe {
                WritePrinter(
                    handle,
                    bytes.as_ptr().cast::<c_void>(),
                    bytes.len() as u32,
                    &mut written,
                )
            };
            let page = unsafe { EndPagePrinter(handle) };
            let document = unsafe { EndDocPrinter(handle) };
            if write == 0 || written as usize != bytes.len() {
                let code = unsafe { GetLastError() };
                return Err(raw_error(format!(
                    "The printer did not receive the whole receipt (error {code})."
                )));
            }
            if page == 0 || document == 0 {
                let code = unsafe { GetLastError() };
                return Err(raw_error(format!(
                    "Windows could not finish the print job (error {code})."
                )));
            }
            Ok(())
        })();
        let _ = unsafe { ClosePrinter(handle) };
        outcome
    }
}

#[cfg(not(target_os = "windows"))]
mod platform {
    use std::process::Command;

    use super::raw_error;
    use crate::errors::AppError;

    pub(super) fn print(bytes: &[u8], printer: Option<&str>) -> Result<(), AppError> {
        let path = std::env::temp_dir().join(format!("bch-receipt-{}.bin", uuid::Uuid::new_v4()));
        std::fs::write(&path, bytes).map_err(|error| raw_error(error.to_string()))?;
        let mut command = Command::new("lp");
        command.args(["-o", "raw"]);
        if let Some(name) = printer.map(str::trim).filter(|name| !name.is_empty()) {
            command.args(["-d", name]);
        }
        let output = command
            .arg(&path)
            .output()
            .map_err(|error| raw_error(error.to_string()))?;
        let _ = std::fs::remove_file(&path);
        if output.status.success() {
            Ok(())
        } else {
            let detail = String::from_utf8_lossy(&output.stderr).trim().to_string();
            Err(raw_error(if detail.is_empty() {
                format!("lp exited with {}", output.status)
            } else {
                detail
            }))
        }
    }
}
