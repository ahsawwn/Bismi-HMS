//! Ultrasound images live on disk beside the database
//! (`us-images/{patient_id}/{report_id}-{n}.jpg|png`); the report row keeps
//! only their relative paths. Up to 4 per report, JPEG or PNG, 5 MB each.

use std::fs;
use std::path::{Path, PathBuf};

use base64::Engine;

use super::{access, ultrasound::{ensure_unsigned, find}};
use crate::db::{self, repositories::ultrasound_repo};
use crate::errors::AppError;
use crate::models::gynec::{UltrasoundImage, UltrasoundImageInput, UltrasoundReport};
use crate::models::user::SessionUser;

pub const MAX_IMAGES: usize = 4;
const MAX_BYTES: usize = 5 * 1024 * 1024;

/// The folder images are saved under: next to the database.
pub fn root(db_path: &Path) -> PathBuf {
    db_path.parent().map(Path::to_path_buf).unwrap_or_default()
}

/// Sniffs the bytes, never trusting the declared mime alone.
pub fn kind_of(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some("png")
    } else {
        None
    }
}

fn decode(input: &UltrasoundImageInput) -> Result<(Vec<u8>, &'static str), AppError> {
    if !input.mime.trim().is_empty() && !input.mime.starts_with("image/") {
        return Err(AppError::Validation("Images must be JPG or PNG".into()));
    }
    let data = input.data.split_once("base64,").map(|(_, rest)| rest).unwrap_or(&input.data);
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data.trim())
        .map_err(|_| AppError::Validation("Image data is not valid base64".into()))?;
    if bytes.len() > MAX_BYTES {
        return Err(AppError::Validation("Each image must be 5 MB or smaller".into()));
    }
    let kind = kind_of(&bytes).ok_or_else(|| AppError::Validation("Images must be JPG or PNG".into()))?;
    Ok((bytes, kind))
}

pub fn add_ultrasound_images(
    db_path: &Path,
    actor: &SessionUser,
    report_id: i64,
    images: Vec<UltrasoundImageInput>,
) -> Result<UltrasoundReport, AppError> {
    let conn = db::open(db_path)?;
    let report = find(&conn, report_id)?;
    access::ensure_patient_write(&conn, actor, report.values.patient_id)?;
    ensure_unsigned(&report)?;
    if images.is_empty() {
        return Err(AppError::Validation("Choose at least one image".into()));
    }
    if report.image_paths.len() + images.len() > MAX_IMAGES {
        return Err(AppError::Domain { code: "TOO_MANY_IMAGES", message: format!("At most {MAX_IMAGES} images per report") });
    }
    let decoded = images.iter().map(decode).collect::<Result<Vec<_>, _>>()?;
    let folder = format!("us-images/{}", report.values.patient_id);
    fs::create_dir_all(root(db_path).join(&folder))?;
    let mut paths = report.image_paths.clone();
    let stamp = chrono::Utc::now().timestamp_millis();
    for (index, (bytes, kind)) in decoded.into_iter().enumerate() {
        let relative = format!("{folder}/{report_id}-{stamp}-{index}.{kind}");
        fs::write(root(db_path).join(&relative), bytes)?;
        paths.push(relative);
    }
    ultrasound_repo::set_images(&conn, report_id, &paths)?;
    find(&conn, report_id)
}

/// Unlinks the image from the report; the file stays on disk as a record.
pub fn remove_ultrasound_image(db_path: &Path, actor: &SessionUser, report_id: i64, index: usize) -> Result<UltrasoundReport, AppError> {
    let conn = db::open(db_path)?;
    let report = find(&conn, report_id)?;
    access::ensure_patient_write(&conn, actor, report.values.patient_id)?;
    ensure_unsigned(&report)?;
    if index >= report.image_paths.len() {
        return Err(AppError::NotFound(format!("image {index}")));
    }
    let mut paths = report.image_paths.clone();
    paths.remove(index);
    ultrasound_repo::set_images(&conn, report_id, &paths)?;
    find(&conn, report_id)
}

/// Bytes of one stored image, if the file is still there.
pub(super) fn read_image(db_path: &Path, relative: &str) -> Option<(Vec<u8>, &'static str)> {
    if relative.contains("..") {
        return None;
    }
    let bytes = fs::read(root(db_path).join(relative)).ok()?;
    let kind = kind_of(&bytes)?;
    Some((bytes, kind))
}

pub fn ultrasound_image(db_path: &Path, actor: &SessionUser, report_id: i64, index: usize) -> Result<UltrasoundImage, AppError> {
    let conn = db::open(db_path)?;
    let report = find(&conn, report_id)?;
    access::ensure_patient_read(&conn, actor, report.values.patient_id)?;
    let relative = report.image_paths.get(index).ok_or_else(|| AppError::NotFound(format!("image {index}")))?;
    let (bytes, kind) = read_image(db_path, relative)
        .ok_or_else(|| AppError::NotFound("The image file is missing from this computer".into()))?;
    Ok(UltrasoundImage {
        index,
        mime: if kind == "png" { "image/png".into() } else { "image/jpeg".into() },
        data: base64::engine::general_purpose::STANDARD.encode(bytes),
    })
}
