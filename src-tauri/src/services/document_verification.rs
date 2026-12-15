//! Anti-forgery verification QR for printed documents (prescriptions, lab
//! reports): a short payload of `{prefix}:{id}:{hash}` that a reader can
//! recompute and compare against what is printed, to catch a casually
//! tampered copy. This is not a security boundary — the key lives in the
//! binary and anyone with the source can recompute the hash too.

use ring::hmac;

use crate::errors::AppError;
use crate::services::qr_png;

// Fixed application-level key for the tamper-check HMAC above. Not a secret
// the user supplies, and not meant to resist a determined attacker — just to
// make a hand-edited or photocopied-and-altered document visibly fail the
// check when someone re-scans it.
const VERIFICATION_KEY: &[u8] = b"bismi-complex-hospital-document-verification-v1";

/// 12 hex characters, deterministic and sensitive to both `prefix` and `id`.
pub fn hash(prefix: &str, id: i64) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA256, VERIFICATION_KEY);
    let tag = hmac::sign(&key, format!("{prefix}:{id}").as_bytes());
    let hex: String = tag.as_ref().iter().map(|byte| format!("{byte:02x}")).collect();
    hex[..12].to_owned()
}

/// `data:image/png;base64,…` QR encoding `"{prefix}:{id}:{hash}"`.
pub fn qr(prefix: &str, id: i64) -> Result<String, AppError> {
    let payload = format!("{prefix}:{id}:{}", hash(prefix, id));
    qr_png::to_data_uri(&payload)
}

#[cfg(test)]
#[path = "document_verification_tests.rs"]
mod tests;
