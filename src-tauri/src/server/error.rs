use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::{json, Value};

use crate::errors::AppError;

#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: String,
    pub message: String,
    pub data: Option<Value>,
}

impl ApiError {
    pub fn new(status: StatusCode, code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            status,
            code: code.into(),
            message: message.into(),
            data: None,
        }
    }

    pub fn bad_request(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, code, message)
    }

    pub fn unauthorized() -> Self {
        Self::new(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "Please sign in to continue",
        )
    }

    pub fn forbidden() -> Self {
        Self::new(
            StatusCode::FORBIDDEN,
            "FORBIDDEN",
            "Your role does not allow this action",
        )
    }

    /// Same as `forbidden()`, with the capability detail `data` the SPA/
    /// Flutter client reads to name the missing capability (see
    /// `Capability::forbidden_detail`).
    pub fn forbidden_detail(message: impl Into<String>, data: Value) -> Self {
        let mut error = Self::new(StatusCode::FORBIDDEN, "FORBIDDEN", message);
        error.data = Some(json!({ "data": data }));
        error
    }

    pub fn not_found() -> Self {
        Self::new(StatusCode::NOT_FOUND, "NOT_FOUND", "Unknown API command")
    }
}

impl From<AppError> for ApiError {
    fn from(error: AppError) -> Self {
        let status = match error.code() {
            "UNAUTHORIZED" | "SESSION_EXPIRED" | "INVALID_CREDENTIALS" | "INVALID_PASSWORD" => {
                StatusCode::UNAUTHORIZED
            }
            "FORBIDDEN" | "ACCOUNT_INACTIVE" | "LAN_ONLY" | "OTP_SELF_ISSUE" | "NO_WARD_ASSIGNED"
            | "GYNEC_SPECIALTY_REQUIRED" | "TASK_NOT_YOURS" | "CHAT_NOT_MEMBER"
            | "CHAT_NOT_SENDER" | "NOT_ON_HOSPITAL_NETWORK" | "ADMIN_ACTS_DIRECTLY"
            | "PERMISSION_DENIED" | "ADMIN_IMPLICIT" => {
                StatusCode::FORBIDDEN
            }
            "NOT_FOUND" => StatusCode::NOT_FOUND,
            "RATE_LIMITED" | "QR_CODE_LOCKED" => StatusCode::TOO_MANY_REQUESTS,
            "PATIENT_CONFLICT"
            | "PATIENT_EXISTS"
            | "VISIT_ALREADY_OPEN"
            | "PHONE_IN_USE"
            | "CNIC_IN_USE"
            | "USERNAME_TAKEN"
            | "PAYMENT_ALREADY_EXISTS"
            | "SHIFT_ALREADY_OPEN"
            | "SHIFT_ACTIVE"
            | "SHIFT_ALREADY_CLOSED"
            | "DAY_FINALIZED"
            | "ALREADY_FINALIZED"
            | "TOKEN_ALREADY_ISSUED"
            | "TOKEN_ALREADY_CALLED"
            | "TOKEN_ALREADY_CHANGED"
            | "CHARGE_ALREADY_CHANGED"
            | "CHARGE_ALREADY_PAID"
            | "LAB_ALREADY_REFUSED"
            | "INSUFFICIENT_STOCK"
            | "SETUP_ALREADY_DONE"
            | "LAST_ADMIN"
            | "WARD_NAME_TAKEN"
            | "BED_NUMBER_TAKEN"
            | "PATIENT_ALREADY_ADMITTED"
            | "BED_NOT_AVAILABLE"
            | "BED_OCCUPIED"
            | "WARD_HAS_ACTIVE_ADMISSIONS"
            | "ALREADY_CHECKED_IN"
            | "NOT_CHECKED_IN"
            | "QR_ALREADY_USED"
            | "QR_ACTION_REQUIRED"
            | "OVERRIDE_ALREADY_PENDING"
            | "OVERRIDE_DECIDED"
            | "ALREADY_PAUSED"
            | "NOT_PAUSED"
            | "SHIFT_STILL_OPEN"
            | "CHARGE_VOIDED"
            | "VISIT_HAS_PAYMENTS"
            | "PAYMENT_ALREADY_REVERSED"
            | "PAYMENT_IS_REVERSAL"
            | "TROLLEY_ITEM_EXISTS"
            | "BATCH_EXPIRY_MISMATCH"
            | "NIGHT_ITEM_EXISTS"
            | "NIGHT_CYCLE_OPEN"
            | "NIGHT_CYCLE_ALREADY_RAN"
            | "IV_STATUS_INVALID"
            | "PREGNANCY_ALREADY_ACTIVE"
            | "PREGNANCY_NOT_ACTIVE"
            | "ULTRASOUND_SIGNED"
            | "ULTRASOUND_NOT_SIGNED"
            | "TOO_MANY_IMAGES"
            | "TASK_ALREADY_TAKEN"
            | "TASK_NOT_ACTIVE"
            | "CHAT_EDIT_WINDOW"
            | "CHAT_DELETE_WINDOW"
            | "CHAT_MESSAGE_DELETED"
            | "CHAT_GROUP_NAME_TAKEN"
            | "CHAT_ROLE_GROUP" => StatusCode::CONFLICT,
            "VALIDATION_ERROR"
            | "INVALID_ARGUMENT"
            | "SHIFT_CLOSED"
            | "VISIT_CANCELLED"
            | "NO_OPEN_SHIFT"
            | "AMOUNT_EXCEEDS_BALANCE"
            | "PAYMENT_REFERENCE_REQUIRED"
            | "REFUND_CHOICE_REQUIRED"
            | "RAAST_NOT_CONFIGURED"
            | "INVOICE_NOT_ISSUED"
            | "INVOICE_ALREADY_ISSUED"
            | "SHIFT_HAS_OPEN_VISITS"
            | "DAY_RECORD_NOT_FOUND"
            | "NOT_FINALIZED"
            | "INVALID_TOKEN_TRANSITION"
            | "CONSULTATION_COMPLETED"
            | "PRINT_NOT_READY"
            | "LAB_ITEM_REFUSED"
            | "LAB_RESULT_RECORDED"
            | "CANNOT_MODIFY_SELF"
            | "STAFF_INACTIVE"
            | "SESSION_ERROR"
            | "WARD_INACTIVE"
            | "ADMISSION_NOT_ACTIVE"
            | "SAME_BED"
            | "DOCTOR_INACTIVE"
            | "DOCTOR_NOT_ON_DUTY"
            | "EXPIRY_NOT_FUTURE"
            | "TROLLEY_ITEM_INACTIVE"
            | "BATCH_EXPIRED"
            | "BATCH_NOT_EXPIRED"
            | "NOTHING_TO_DISPOSE"
            | "NO_NIGHT_CYCLE"
            | "OUTSIDE_NIGHT_WINDOW"
            | "MAIN_PHARMACY_OPEN"
            | "NIGHT_RETURN_FAILED"
            | "VISIT_PATIENT_MISMATCH"
            | "OTP_INVALID"
            | "OTP_REQUIRED"
            | "OTP_DISABLED"
            | "QR_REQUIRED"
            | "QR_EXPIRED"
            | "QR_INVALID"
            | "QR_DISABLED"
            | "ACTION_NOT_AVAILABLE"
            | "VITALS_REQUIRED"
            | "OPD_VITALS_REQUIRED"
            | "IV_NOT_ON_ADMISSION"
            | "STAFF_LINK_REQUIRED"
            | "WARD_ASSIGNMENT_REQUIRED"
            | "DOCTOR_LINK_REQUIRED"
            | "LMP_IN_FUTURE"
            | "PATIENT_NOT_FEMALE"
            | "PREGNANCY_REQUIRED"
            | "ULTRASOUND_INCOMPLETE" => StatusCode::BAD_REQUEST,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        let mut api = Self::new(status, error.code(), error.to_string());
        api.data = error
            .patient_ids()
            .map(|ids| json!({ "patientIds": ids }))
            .or_else(|| error.data().map(|data| json!({ "data": data })));
        api
    }
}

impl From<serde_json::Error> for ApiError {
    fn from(error: serde_json::Error) -> Self {
        Self::bad_request("INVALID_ARGUMENT", error.to_string())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let mut body = json!({ "code": self.code, "message": self.message });
        if let Some(ids) = self.data.as_ref().and_then(|data| data.get("patientIds")) {
            body["patientIds"] = ids.clone();
        }
        if let Some(data) = self.data.as_ref().and_then(|data| data.get("data")) {
            body["data"] = data.clone();
        }
        (self.status, Json(body)).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::AppError;

    fn domain(code: &'static str) -> ApiError {
        AppError::Domain {
            code,
            message: "test error".into(),
        }
        .into()
    }

    #[test]
    fn auth_failures_use_authentication_status_codes() {
        assert_eq!(
            domain("INVALID_CREDENTIALS").status,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(domain("INVALID_PASSWORD").status, StatusCode::UNAUTHORIZED);
        assert_eq!(domain("ACCOUNT_INACTIVE").status, StatusCode::FORBIDDEN);
    }

    #[test]
    fn trolley_refusals_are_client_errors() {
        assert_eq!(domain("BATCH_EXPIRED").status, StatusCode::BAD_REQUEST);
        assert_eq!(domain("EXPIRY_NOT_FUTURE").status, StatusCode::BAD_REQUEST);
        assert_eq!(domain("BATCH_EXPIRY_MISMATCH").status, StatusCode::CONFLICT);
    }
}
