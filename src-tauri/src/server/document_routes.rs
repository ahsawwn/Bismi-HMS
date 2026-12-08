use std::collections::HashMap;

use axum::body::{Body, Bytes};
use axum::extract::{Path, Query, State};
use axum::http::{header, StatusCode};
use axum::response::Response;
use axum::{Extension, Json};
use serde_json::{json, Value};

use crate::auth;
use crate::db::AppState;
use crate::models::document::SaveDocumentInput;
use crate::models::role::Capability;
use crate::services::document_service;

use super::auth::{AuthUser, ClientIp};
use super::dispatch;
use super::error::ApiError;

// REST routes for the patient document library. Lists and deletes go through
// `dispatch::call`; the two byte routes call `document_service` directly
// after the same capability check, since their bodies are raw PDF bytes.

pub async fn for_patient(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Extension(ClientIp(ip)): Extension<ClientIp>,
    Path(id): Path<i64>,
    Query(query): Query<HashMap<String, String>>,
) -> Result<Json<Value>, ApiError> {
    let args = json!({ "patientId": id, "kind": query.get("kind") });
    Ok(Json(dispatch::call(&state, &user.0, ip, "list_patient_documents", args)?))
}

pub async fn for_visit(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Extension(ClientIp(ip)): Extension<ClientIp>,
    Path(id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(dispatch::call(&state, &user.0, ip, "list_visit_documents", json!({ "visitId": id }))?))
}

pub async fn remove(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Extension(ClientIp(ip)): Extension<ClientIp>,
    Path(id): Path<i64>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(dispatch::call(&state, &user.0, ip, "delete_document", json!({ "documentId": id }))?))
}

fn ensure_document_role(user: &AuthUser) -> Result<(), ApiError> {
    let permitted = auth::DOCUMENT_ROLES.iter().any(|capability| {
        user.0.permissions.contains(capability) && Capability::allowed_for(user.0.role, *capability)
    });
    if permitted { Ok(()) } else { Err(ApiError::forbidden()) }
}

/// The stored PDF, for phones and LAN browsers that have no copy yet.
pub async fn download(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Path(id): Path<i64>,
) -> Result<Response, ApiError> {
    ensure_document_role(&user)?;
    let (doc, bytes) = document_service::document_bytes(&state.db_path, &user.0, id)?;
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/pdf")
        .header(header::CACHE_CONTROL, "private, max-age=0")
        .header(header::CONTENT_DISPOSITION, format!("inline; filename=\"{}\"", doc.file_name))
        .body(Body::from(bytes))
        .map_err(|_| ApiError::bad_request("PDF_RESPONSE_FAILED", "Could not build the PDF response"))
}

/// `POST /documents/save?kind=&refTable=&refId=` with the raw PDF as the body,
/// so large reports skip the JSON number-array encoding.
pub async fn save(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    Query(query): Query<HashMap<String, String>>,
    body: Bytes,
) -> Result<Json<Value>, ApiError> {
    ensure_document_role(&user)?;
    let field = |name: &str| query.get(name).cloned().unwrap_or_default();
    let input = SaveDocumentInput {
        kind: field("kind"),
        ref_table: field("refTable"),
        ref_id: field("refId").parse().map_err(|_| ApiError::bad_request("INVALID_ARGUMENT", "refId must be a number"))?,
    };
    let path = document_service::save_generated(&state.db_path, &user.0, &body, &input)?;
    Ok(Json(Value::String(path)))
}
