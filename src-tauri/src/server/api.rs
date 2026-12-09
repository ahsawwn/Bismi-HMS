use std::collections::HashMap;

use axum::body::{Body, Bytes};
use axum::extract::DefaultBodyLimit;
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::IntoResponse as _;
use axum::middleware::{from_fn, from_fn_with_state};
use axum::response::Response;
use axum::routing::{delete, get, post};
use axum::{Extension, Json, Router};
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::auth;
use crate::db::AppState;
use crate::models::queue::{QueueDisplay, QueueQuery};
use crate::models::session::LoginResponse;
use crate::models::user::{AuthStatus, ChangePassword, LoginInput, SessionUser, SetupAdmin};
use crate::services::reports::pdf::{invoice_receipt, iv_slip, token_slip};
use crate::services::walkin_lab_service;
use crate::services::{
    auth_service, bloodbank_service, gynec_service, ot_service, patient_summary_service, pdf_save_service, queue_service, report_service,
    session_service, shift_service,
};

use super::auth::{bearer, lan_only, require_auth, AuthUser, ClientIp};
use super::dispatch;
use super::{document_routes, notification_routes, payment_routes, roster_routes, sse};
use super::error::ApiError;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RestoreBody {
    token: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SavePdfBody {
    bytes: Vec<u8>,
    default_name: String,
}

/// Tauri passes named command arguments as an object with an `input` key. The
/// web client sends the identical envelope so both front doors reach the same
/// service with the same value. Direct bodies are accepted for older clients.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub(crate) enum InputBody<T> {
    Wrapped { input: T },
    Direct(T),
}

impl<T> InputBody<T> {
    fn into_inner(self) -> T {
        match self {
            Self::Wrapped { input } => input,
            Self::Direct(input) => input,
        }
    }
}

#[derive(Debug, Deserialize)]
struct QueueDisplayQuery {
    #[serde(alias = "businessDate")]
    business_date: String,
    #[serde(alias = "doctorId")]
    doctor_id: Option<i64>,
}

pub fn router(state: AppState) -> Router<AppState> {
    let commands = Router::new()
        .route("/notifications", get(notification_routes::list))
        .route("/notifications/unread-count", get(notification_routes::unread_count))
        .route("/notifications/{id}/read", post(notification_routes::mark_read))
        .route("/call-staff", post(notification_routes::call_staff))
        .route("/push/register", post(notification_routes::register_phone))
        .route("/payments", post(payment_routes::record))
        .route("/payments/summary", get(payment_routes::summary))
        .route("/payments/raast-qr", post(payment_routes::raast_qr))
        .route("/payments/{id}/reverse", post(payment_routes::reverse))
        .route("/charges/{id}/state", get(payment_routes::charge_state))
        .route("/visits/{id}/payments", get(payment_routes::for_visit))
        .route("/roster", get(roster_routes::list).post(roster_routes::save))
        .route("/roster/bulk", post(roster_routes::bulk))
        .route("/roster/me", get(roster_routes::mine))
        .route("/roster/{id}", delete(roster_routes::delete))
        .route("/patients/{id}/documents", get(document_routes::for_patient))
        .route("/visits/{id}/documents", get(document_routes::for_visit))
        .route("/documents/{id}/download", get(document_routes::download))
        .route("/documents/{id}", delete(document_routes::remove))
        .route(
            "/documents/save",
            post(document_routes::save).layer(DefaultBodyLimit::max(26 * 1024 * 1024)),
        )
        .route("/{command}", get(dispatch_handler).post(dispatch_handler))
        .layer(from_fn_with_state(state.clone(), require_auth));

    // Public: the liveness probe and the waiting-room display. Every other
    // route, the session status and login included, is LAN-only.
    let public = Router::new()
        .route("/auth/status", get(liveness))
        // Public waiting-room feed: named separately so it never passes through
        // bearer auth or the generic command dispatcher.
        .route("/queue/display", get(queue_display));

    let lan = Router::new()
        .route("/auth/session", get(auth_status))
        .route("/auth/setup", post(setup))
        .route("/auth/login", post(login))
        .route("/auth/restore", post(restore))
        .route("/auth/logout", post(logout))
        .route("/auth/change-password", post(change_password))
        .route("/pdf/save", post(save_pdf_bytes_route))
        // SSE authenticates itself (header or ?token=), so it sits outside
        // the bearer-only command layer but still behind the LAN guard.
        .route("/events", get(sse::events))
        .route("/print-packet/{visit_id}", get(print_packet_download))
        .route("/patient-summary/{id}", get(patient_summary_download))
        .route("/patient-statement/{id}", get(patient_statement_download))
        .route("/print-request/{id}/pdf", get(print_request_download))
        .route("/thermal/token/{visit_id}", get(token_slip_download))
        .route("/thermal/invoice/{visit_id}", get(invoice_receipt_download))
        .route("/thermal/iv/{visit_id}", get(iv_slip_download))
        .route("/thermal/walkin-lab/{visit_id}", get(walkin_lab_escpos_download))
        .route("/walkin-lab/{visit_id}/receipt-pdf", get(walkin_lab_receipt_download))
        .route("/thermal/blood-issue/{request_id}", get(blood_issue_slip_download))
        .route("/thermal/ot-booking/{surgery_id}", get(ot_booking_slip_download))
        .route("/ot/operative-notes/{surgery_id}", get(operative_notes_download))
        .route("/ultrasound-report/{report_id}", get(ultrasound_report_download))
        .route("/ot/checklist/{surgery_id}", get(surgical_checklist_download))
        .route("/blood/crossmatch-report/{request_id}", get(crossmatch_report_download))
        .route("/blood/transfusion-record/{id}", get(transfusion_record_download))
        .route(
            "/invoice/{visit_id}/document/{format}",
            get(invoice_document_download),
        )
        .merge(commands)
        .layer(from_fn(lan_only));

    public.merge(lan).fallback(api_not_found)
}

/// Public probe for the connect screen and the LAN self-test. The body is
/// exactly `{"ok":true}`: no address, version, user count or schema details
/// reach a caller that has not passed the LAN guard.
pub async fn liveness() -> Json<Value> {
    Json(liveness_body())
}

fn liveness_body() -> Value {
    serde_json::json!({ "ok": true })
}

/// Session status for the SPA's boot (setup needed? who is signed in?).
pub async fn auth_status(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<AuthStatus>, ApiError> {
    let token = bearer(&headers).ok();
    let current_user = session_service::status_for_token(&state.db_path, token)?;
    let must_change_password = match &current_user {
        Some(user) => auth_service::must_change_password(&state.db_path, user.id)?,
        None => false,
    };
    Ok(Json(AuthStatus {
        has_users: auth_service::has_users(&state.db_path)?,
        current_user,
        must_change_password,
    }))
}

/// pdfme renders in the browser; this authenticated route only persists the
/// resulting bytes on the host so desktop staff can open them immediately.
async fn save_pdf_bytes_route(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<SavePdfBody>,
) -> Result<Json<String>, ApiError> {
    let token = bearer(&headers)?.to_owned();
    session_service::authorize(&state.db_path, &token, &auth::ALL_ROLES)?;
    Ok(Json(pdf_save_service::save(
        &body.bytes,
        &body.default_name,
    )?))
}

pub async fn setup(
    State(state): State<AppState>,
    Extension(ClientIp(client_ip)): Extension<ClientIp>,
    Json(body): Json<InputBody<SetupAdmin>>,
) -> Result<Json<LoginResponse>, ApiError> {
    Ok(Json(auth_service::setup_admin(
        &state.db_path,
        body.into_inner(),
        client_ip,
    )?))
}

pub async fn login(
    State(state): State<AppState>,
    Extension(ClientIp(client_ip)): Extension<ClientIp>,
    Json(body): Json<InputBody<LoginInput>>,
) -> Result<Json<LoginResponse>, ApiError> {
    Ok(Json(auth_service::login(
        &state.db_path,
        body.into_inner(),
        client_ip,
    )?))
}

pub async fn restore(
    State(state): State<AppState>,
    Json(body): Json<RestoreBody>,
) -> Result<Json<Option<SessionUser>>, ApiError> {
    Ok(Json(session_service::status_for_token(
        &state.db_path,
        Some(&body.token),
    )?))
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<bool>, ApiError> {
    let token = bearer(&headers)?.to_owned();
    let user = session_service::authorize(&state.db_path, &token, &auth::ALL_ROLES)?;
    session_service::revoke_token(&state.db_path, &token)?;
    shift_service::pause_after_logout(&state.db_path, &user);
    Ok(Json(true))
}

pub async fn change_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<InputBody<ChangePassword>>,
) -> Result<Json<bool>, ApiError> {
    let token = bearer(&headers)?.to_owned();
    let user = session_service::authorize(&state.db_path, &token, &auth::ALL_ROLES)?;
    auth_service::change_password(&state.db_path, user.id, body.into_inner())?;
    Ok(Json(true))
}

async fn queue_display(
    State(state): State<AppState>,
    Query(query): Query<QueueDisplayQuery>,
) -> Result<Json<QueueDisplay>, ApiError> {
    Ok(Json(queue_service::display(
        &state.db_path,
        QueueQuery {
            business_date: query.business_date,
            doctor_id: query.doctor_id,
        },
    )?))
}

/// The web front door needs bytes (the browser cannot open a server-local
/// path), so this named route shares the reception-only readiness gate.
async fn print_packet_download(
    State(state): State<AppState>,
    Path(visit_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let token = bearer(&headers)?.to_owned();
    session_service::authorize(&state.db_path, &token, &auth::DESK_ROLES)?;
    let bytes = report_service::print_packet_bytes(&state.db_path, visit_id)?;
    pdf_response(bytes, &format!("packet-{visit_id}.pdf"))
}

async fn patient_summary_download(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let token = bearer(&headers)?.to_owned();
    session_service::authorize(&state.db_path, &token, &auth::DESK_ROLES)?;
    let bytes = patient_summary_service::bytes(&state.db_path, id)?;
    pdf_response(bytes, &format!("patient-{id}-summary.pdf"))
}

async fn patient_statement_download(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let token = bearer(&headers)?.to_owned();
    session_service::authorize(&state.db_path, &token, &auth::FINANCE_ROLES)?;
    let range = crate::models::patient_billing::StatementRange {
        patient_id: id,
        from_date: query.get("from").cloned().unwrap_or_default(),
        to_date: query.get("to").cloned().unwrap_or_default(),
    };
    let bytes = crate::services::patient_billing_service::statement_bytes(&state.db_path, range)?;
    pdf_response(bytes, &format!("patient-{id}-statement.pdf"))
}

/// The reception print inbox downloads one released job by request id.
/// Desk-only, and the service re-checks that the job is approved.
async fn print_request_download(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let token = bearer(&headers)?.to_owned();
    session_service::authorize(&state.db_path, &token, &auth::DESK_ROLES)?;
    let bytes = report_service::print_request_bytes(&state.db_path, id)?;
    pdf_response(bytes, &format!("print-request-{id}.pdf"))
}

/// Desk clients download the exact 80mm token slip generated on the host.
async fn token_slip_download(
    State(state): State<AppState>,
    Path(visit_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let token = bearer(&headers)?.to_owned();
    let user = session_service::authorize(&state.db_path, &token, &auth::DESK_ROLES)?;
    let bytes = token_slip::bytes(&state.db_path, visit_id)?;
    token_slip::mark_printed(&state.db_path, visit_id, "token", &user)?;
    pdf_response(bytes, &format!("token-{visit_id}.pdf"))
}

/// Desk clients download the 80mm IV pharmacy slip. It carries no prices.
async fn iv_slip_download(
    State(state): State<AppState>,
    Path(visit_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let token = bearer(&headers)?.to_owned();
    session_service::authorize(&state.db_path, &token, &auth::DESK_ROLES)?;
    let bytes = iv_slip::bytes(&state.db_path, visit_id)?;
    pdf_response(bytes, &format!("iv-slip-{visit_id}.pdf"))
}

/// The 80mm walk-in lab receipt as a PDF (LAN desks, phones).
async fn walkin_lab_receipt_download(
    State(state): State<AppState>,
    Path(visit_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let token = bearer(&headers)?.to_owned();
    session_service::authorize(&state.db_path, &token, &auth::DESK_ROLES)?;
    let bytes = walkin_lab_service::receipt::bytes(&state.db_path, visit_id)?;
    pdf_response(bytes, &format!("walkin-lab-{visit_id}.pdf"))
}

/// The same receipt as raw ESC/POS, for a phone that drives a Bluetooth printer.
async fn walkin_lab_escpos_download(
    State(state): State<AppState>,
    Path(visit_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let token = bearer(&headers)?.to_owned();
    session_service::authorize(&state.db_path, &token, &auth::DESK_ROLES)?;
    let bytes = walkin_lab_service::receipt::escpos_for(&state.db_path, visit_id)?;
    Ok(([(axum::http::header::CONTENT_TYPE, "application/octet-stream")], bytes).into_response())
}

/// OT paper for LAN clients; the surgery read scope applies (nurses ward-scoped).
fn ot_reader(state: &AppState, headers: &HeaderMap, surgery_id: i64) -> Result<(), ApiError> {
    let user = session_service::authorize(&state.db_path, bearer(headers)?, &auth::OT_READ_ROLES)?;
    ot_service::get_surgery(&state.db_path, &user, surgery_id)?;
    Ok(())
}

async fn ot_booking_slip_download(
    State(state): State<AppState>,
    Path(surgery_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    ot_reader(&state, &headers, surgery_id)?;
    pdf_response(ot_service::booking_slip_bytes(&state.db_path, surgery_id)?, &format!("ot-booking-{surgery_id}.pdf"))
}

/// A4 ultrasound report for LAN clients; the patient read scope applies.
async fn ultrasound_report_download(
    State(state): State<AppState>,
    Path(report_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let user = session_service::authorize(&state.db_path, bearer(&headers)?, &auth::GYNEC_READ_ROLES)?;
    gynec_service::get_ultrasound_report(&state.db_path, &user, report_id)?;
    pdf_response(gynec_service::ultrasound_report_bytes(&state.db_path, report_id)?, &format!("ultrasound-{report_id}.pdf"))
}

async fn operative_notes_download(
    State(state): State<AppState>,
    Path(surgery_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    ot_reader(&state, &headers, surgery_id)?;
    pdf_response(ot_service::operative_notes_bytes(&state.db_path, surgery_id)?, &format!("operative-notes-{surgery_id}.pdf"))
}

async fn surgical_checklist_download(
    State(state): State<AppState>,
    Path(surgery_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    ot_reader(&state, &headers, surgery_id)?;
    pdf_response(ot_service::checklist_bytes(&state.db_path, surgery_id)?, &format!("surgical-checklist-{surgery_id}.pdf"))
}

/// Blood bank paper for LAN clients (lab and desk). No prices on any of them.
async fn blood_issue_slip_download(
    State(state): State<AppState>,
    Path(request_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    session_service::authorize(&state.db_path, bearer(&headers)?, &auth::BLOODBANK_ROLES)?;
    let bytes = bloodbank_service::issue_slip_bytes(&state.db_path, request_id)?;
    pdf_response(bytes, &format!("blood-issue-{request_id}.pdf"))
}

async fn crossmatch_report_download(
    State(state): State<AppState>,
    Path(request_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    session_service::authorize(&state.db_path, bearer(&headers)?, &auth::BLOODBANK_ROLES)?;
    let bytes = bloodbank_service::crossmatch_report_bytes(&state.db_path, request_id)?;
    pdf_response(bytes, &format!("crossmatch-{request_id}.pdf"))
}

async fn transfusion_record_download(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    session_service::authorize(&state.db_path, bearer(&headers)?, &auth::BLOODBANK_ROLES)?;
    let bytes = bloodbank_service::transfusion_record_bytes(&state.db_path, id)?;
    pdf_response(bytes, &format!("transfusion-{id}.pdf"))
}

/// Finance/desk clients download the exact 80mm invoice receipt generated on the host.
async fn invoice_receipt_download(
    State(state): State<AppState>,
    Path(visit_id): Path<i64>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let token = bearer(&headers)?.to_owned();
    let user = session_service::authorize(&state.db_path, &token, &auth::FINANCE_ROLES)?;
    let bytes = invoice_receipt::bytes(&state.db_path, visit_id)?;
    token_slip::mark_printed(&state.db_path, visit_id, "invoice", &user)?;
    pdf_response(bytes, &format!("invoice-{visit_id}.pdf"))
}

/// Finance clients download either invoice paper format from the host.
async fn invoice_document_download(
    State(state): State<AppState>,
    Path((visit_id, format)): Path<(i64, String)>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let token = bearer(&headers)?.to_owned();
    let user = session_service::authorize(&state.db_path, &token, &auth::FINANCE_ROLES)?;
    let bytes = report_service::invoice_document_bytes(&state.db_path, visit_id, Some(&format))?;
    token_slip::mark_printed(&state.db_path, visit_id, "invoice", &user)?;
    pdf_response(bytes, &format!("invoice-{visit_id}-{format}.pdf"))
}

fn pdf_response(bytes: Vec<u8>, filename: &str) -> Result<Response, ApiError> {
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/pdf")
        .header(header::CACHE_CONTROL, "no-store")
        .header(
            header::CONTENT_DISPOSITION,
            format!("inline; filename=\"{filename}\""),
        )
        .body(Body::from(bytes))
        .map_err(|_| {
            ApiError::bad_request("PDF_RESPONSE_FAILED", "Could not build the PDF response")
        })
}

async fn dispatch_handler(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Extension(ClientIp(client_ip)): Extension<ClientIp>,
    Path(command): Path<String>,
    Query(query): Query<HashMap<String, String>>,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    let mut args = if body.is_empty() {
        Map::new()
    } else {
        serde_json::from_slice::<Value>(&body)?
            .as_object()
            .cloned()
            .ok_or_else(|| {
                ApiError::bad_request("INVALID_ARGUMENT", "Body must be a JSON object")
            })?
    };
    for (key, value) in query {
        args.insert(key, query_value(value));
    }
    Ok(Json(dispatch::call(
        &state,
        &user.0,
        client_ip,
        &command,
        Value::Object(args),
    )?))
}

fn query_value(raw: String) -> Value {
    match raw.as_str() {
        "true" => Value::Bool(true),
        "false" => Value::Bool(false),
        "null" => Value::Null,
        _ => raw
            .parse::<i64>()
            .map(Value::from)
            .or_else(|_| raw.parse::<f64>().map(Value::from))
            .unwrap_or(Value::String(raw)),
    }
}

pub async fn api_not_found() -> Result<Json<Value>, ApiError> {
    Err(ApiError::not_found())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn login_body_accepts_the_tauri_envelope() {
        let payload = serde_json::json!({ "input": { "username": "owner", "password": "secret" } });
        let body: InputBody<LoginInput> = serde_json::from_value(payload).expect("wrapped body");
        let input = body.into_inner();
        assert_eq!(input.username, "owner");
        assert_eq!(input.password, "secret");
    }

    #[test]
    fn login_body_still_accepts_a_direct_body() {
        let payload = serde_json::json!({ "username": "owner", "password": "secret" });
        let body: InputBody<LoginInput> = serde_json::from_value(payload).expect("direct body");
        assert_eq!(body.into_inner().username, "owner");
    }

    #[test]
    fn public_status_probe_is_exactly_ok_true() {
        assert_eq!(
            serde_json::to_string(&liveness_body()).expect("json"),
            r#"{"ok":true}"#
        );
    }
}
