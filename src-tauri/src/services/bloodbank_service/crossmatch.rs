//! Cross-match, second verification and issue. Every step re-checks the unit
//! (status, expiry) and the ABO/Rh matrix on the server; a batch is all or
//! nothing and a refusal names every failing bag.

use std::collections::HashSet;
use std::path::Path;

use rusqlite::Connection;

use super::{clean, compat, domain, ensure_enabled, is_expired, iso, present, requests, today};
use crate::db::{
    self,
    repositories::{blood_request_repo, blood_unit_repo, cross_match_repo, donor_screening_repo},
};
use crate::errors::AppError;
use crate::models::bloodbank::{
    BloodRequest, BloodUnit, CrossMatch, MatchCandidates, MatchUnitsInput, UnitCandidate,
};
use crate::models::user::SessionUser;
use crate::services::audit_service;

const METHODS: [&str; 4] = ["immediate_spin", "gel_card", "tube", "iAT"];
const RESULTS: [&str; 3] = ["compatible", "incompatible", "inconclusive"];

/// The patient's recorded group, or the bench's when the record has none.
fn patient_group(
    connection: &Connection,
    request: &BloodRequest,
    tested: Option<&str>,
) -> Result<(String, bool), AppError> {
    let recorded = blood_request_repo::visit_patient(connection, request.visit_id)?
        .and_then(|(_, group, _)| clean(group.as_deref()));
    let tested = clean(tested);
    if let Some(group) = tested.as_deref() {
        compat::ensure_group(group)?;
    }
    match (recorded, tested) {
        (Some(recorded), Some(tested)) if recorded != tested => Err(domain(
            "BLOOD_GROUP_MISMATCH",
            format!("The patient record says {recorded} but the lab found {tested}. Resolve the grouping before cross-matching."),
        )),
        (Some(recorded), _) => {
            compat::ensure_group(&recorded)?;
            Ok((recorded, false))
        }
        (None, Some(tested)) => Ok((tested, true)),
        (None, None) => Err(domain(
            "PATIENT_BLOOD_GROUP_MISSING",
            "Enter the patient's blood group from the grouping test first",
        )),
    }
}

/// Why this unit cannot be cross-matched for this patient, if anything.
fn unit_problem(unit: &BloodUnit, request: &BloodRequest, group: &str) -> Result<Option<String>, AppError> {
    let bag = &unit.bag_number;
    if unit.component != request.component {
        return Ok(Some(format!(
            "Bag {bag}: is {}, the request is for {}",
            compat::component_label(&unit.component),
            compat::component_label(&request.component)
        )));
    }
    if is_expired(&unit.expiry_on, today()) || unit.status == "expired" {
        return Ok(Some(format!("Bag {bag}: EXPIRED on {}", unit.expiry_on)));
    }
    if unit.status != "available" {
        return Ok(Some(format!("Bag {bag}: not available ({})", unit.status)));
    }
    if !compat::is_compatible(group, &unit.component, &unit.blood_group)? {
        return Ok(Some(format!(
            "Bag {bag}: {}",
            compat::incompatibility_reason(group, &unit.component, &unit.blood_group)
        )));
    }
    Ok(None)
}

pub fn match_candidates(
    db_path: &Path,
    actor: &SessionUser,
    request_id: i64,
    tested_group: Option<&str>,
) -> Result<MatchCandidates, AppError> {
    let connection = db::open(db_path)?;
    let request = requests::find(&connection, request_id)?;
    let group = patient_group(&connection, &request, tested_group).ok().map(|(group, _)| group);
    let mut candidates = Vec::new();
    for unit in blood_unit_repo::available(&connection, &request.component, &iso(today()))? {
        let reason = match group.as_deref() {
            Some(group) => unit_problem(&unit, &request, group)?,
            None => Some("Patient blood group not recorded".into()),
        };
        candidates.push(UnitCandidate { compatible: reason.is_none(), reason, unit: present(unit, Some(actor)) });
    }
    candidates.sort_by_key(|candidate| !candidate.compatible);
    Ok(MatchCandidates { request, patient_blood_group: group, candidates })
}

fn refused(failures: Vec<String>) -> AppError {
    domain("CROSSMATCH_REFUSED", format!("Nothing was saved. {}", failures.join("; ")))
}

pub fn match_units(db_path: &Path, actor: &SessionUser, input: MatchUnitsInput) -> Result<Vec<CrossMatch>, AppError> {
    let method = input.method.as_deref().unwrap_or("immediate_spin");
    if !METHODS.contains(&method) {
        return Err(AppError::Validation("Method must be immediate_spin, gel_card, tube or iAT".into()));
    }
    let mut ids = HashSet::new();
    if input.units.is_empty() || !input.units.iter().all(|unit| ids.insert(unit.unit_id)) {
        return Err(AppError::Validation("Pick each unit once".into()));
    }
    let mut connection = db::open(db_path)?;
    ensure_enabled(&connection)?;
    let request = requests::find(&connection, input.request_id)?;
    requests::ensure_open(&request)?;
    let (group, from_bench) = patient_group(&connection, &request, input.patient_blood_group.as_deref())?;

    let mut failures = Vec::new();
    let mut new_compatible = 0;
    for pick in &input.units {
        let result = pick.result.as_deref().unwrap_or("compatible");
        if !RESULTS.contains(&result) {
            return Err(AppError::Validation("Result must be compatible, incompatible or inconclusive".into()));
        }
        let Some(unit) = blood_unit_repo::find(&connection, pick.unit_id)? else {
            failures.push(format!("Unit #{}: not found", pick.unit_id));
            continue;
        };
        if cross_match_repo::exists(&connection, request.id, unit.id)? {
            failures.push(format!("Bag {}: already cross-matched for this request", unit.bag_number));
        } else if let Some(problem) = unit_problem(&unit, &request, &group)? {
            failures.push(problem);
        } else if result == "compatible" {
            new_compatible += 1;
        }
    }
    if !failures.is_empty() {
        return Err(refused(failures));
    }
    if request.matched_count + new_compatible > request.units_requested {
        return Err(domain(
            "TOO_MANY_UNITS",
            format!("The request is for {} unit(s); {} already matched", request.units_requested, request.matched_count),
        ));
    }

    // Patient HB snapshot: the latest HGB result within 7 days, or "missing"
    // until a manual entry is recorded (DO-NOT list: never skip this fallback).
    let patient_hb = match request.patient_id {
        Some(patient_id) => cross_match_repo::latest_patient_hb(&connection, patient_id)?,
        None => None,
    };
    let patient_hb_source = if patient_hb.is_some() { "lab_result" } else { "missing" };

    let transaction = connection.transaction()?;
    if from_bench {
        if let Some(patient_id) = request.patient_id {
            blood_request_repo::set_patient_blood_group(&transaction, patient_id, &group)?;
            audit_service::record_in(&transaction, "patient.blood_group_set", "patient", Some(&patient_id.to_string()),
                &format!("Blood group {group} recorded from cross-match grouping"), Some(&actor.username))?;
        }
    }
    for pick in &input.units {
        let result = pick.result.as_deref().unwrap_or("compatible");
        cross_match_repo::insert(&transaction, &cross_match_repo::NewCrossMatch {
            request_id: request.id,
            unit_id: pick.unit_id,
            patient_blood_group: &group,
            compatibility: result,
            method: Some(method),
            by: actor.id,
            notes: clean(pick.notes.as_deref()).as_deref(),
            patient_hb,
            patient_hb_source,
            patient_hb_source_ref: None,
        })?;
        if result == "compatible"
            && !blood_unit_repo::set_status(&transaction, pick.unit_id, "available", "crossmatched", Some(actor.id), None)?
        {
            return Err(domain("UNIT_CHANGED", "A unit was taken meanwhile; reload and try again"));
        }
    }
    requests::refresh_status(&transaction, request.id)?;
    audit_service::record_in(&transaction, "bloodbank.crossmatch", "blood_request", Some(&request.id.to_string()),
        &format!("{} unit(s) cross-matched ({method}) for a {group} patient", input.units.len()), Some(&actor.username))?;
    transaction.commit()?;
    cross_match_repo::for_request(&connection, request.id)
}

/// A standing, compatible cross-match whose unit is still usable.
pub(super) fn usable(connection: &Connection, cross_match: &CrossMatch) -> Result<Option<String>, AppError> {
    let bag = &cross_match.bag_number;
    if cross_match.released_at.is_some() {
        return Ok(Some(format!("Bag {bag}: cross-match was released")));
    }
    if cross_match.compatibility != "compatible" {
        return Ok(Some(format!("Bag {bag}: cross-match result is {}", cross_match.compatibility)));
    }
    if is_expired(&cross_match.expiry_on, today()) {
        return Ok(Some(format!("Bag {bag}: EXPIRED on {}", cross_match.expiry_on)));
    }
    if !compat::is_compatible(&cross_match.patient_blood_group, &cross_match.component, &cross_match.unit_blood_group)? {
        return Ok(Some(format!("Bag {bag}: {}", compat::incompatibility_reason(
            &cross_match.patient_blood_group, &cross_match.component, &cross_match.unit_blood_group))));
    }
    let request = requests::find(connection, cross_match.blood_request_id)?;
    let current = blood_request_repo::visit_patient(connection, request.visit_id)?.and_then(|(_, group, _)| clean(group.as_deref()));
    if current.as_deref() != Some(cross_match.patient_blood_group.as_str()) {
        return Ok(Some(format!("Bag {bag}: the patient's recorded group changed since the cross-match; cross-match again")));
    }
    Ok(None)
}

pub fn verify_crossmatch(db_path: &Path, actor: &SessionUser, cross_match_id: i64) -> Result<CrossMatch, AppError> {
    let connection = db::open(db_path)?;
    ensure_enabled(&connection)?;
    let cross_match = cross_match_repo::find(&connection, cross_match_id)?
        .ok_or_else(|| AppError::NotFound(format!("cross-match {cross_match_id}")))?;
    if cross_match.verified_at.is_some() {
        return Err(domain("ALREADY_VERIFIED", "This cross-match is already verified"));
    }
    if cross_match.cross_matched_by == actor.id {
        return Err(domain("SAME_USER", "A different lab user must verify this cross-match"));
    }
    if let Some(problem) = usable(&connection, &cross_match)? {
        return Err(domain("CROSSMATCH_NOT_USABLE", problem));
    }
    if cross_match.unit_status != "crossmatched" {
        return Err(domain("UNIT_NOT_CROSSMATCHED", format!("Bag {} is {}", cross_match.bag_number, cross_match.unit_status)));
    }
    if !cross_match_repo::verify(&connection, cross_match_id, actor.id)? {
        return Err(domain("UNIT_CHANGED", "This cross-match changed meanwhile; reload and try again"));
    }
    audit_service::record(db_path, "bloodbank.crossmatch.verify", "cross_match", Some(&cross_match_id.to_string()),
        &format!("Cross-match of bag {} verified", cross_match.bag_number), Some(&actor.username))?;
    cross_match_repo::find(&connection, cross_match_id)?
        .ok_or_else(|| AppError::InvariantViolated("cross-match disappeared".into()))
}

pub fn issue_units(
    db_path: &Path,
    actor: &SessionUser,
    request_id: i64,
    unit_ids: &[i64],
) -> Result<Vec<CrossMatch>, AppError> {
    let mut seen = HashSet::new();
    if unit_ids.is_empty() || !unit_ids.iter().all(|id| seen.insert(*id)) {
        return Err(AppError::Validation("Pick each unit once".into()));
    }
    let mut connection = db::open(db_path)?;
    let settings = ensure_enabled(&connection)?;
    let request = requests::find(&connection, request_id)?;
    requests::ensure_open(&request)?;
    let standing = cross_match_repo::for_request(&connection, request_id)?;
    let mut picked = Vec::new();
    let mut failures = Vec::new();
    for unit_id in unit_ids {
        let Some(cross_match) = standing.iter().find(|row| row.blood_unit_id == *unit_id && row.released_at.is_none()) else {
            failures.push(format!("Unit #{unit_id}: no cross-match on this request"));
            continue;
        };
        // Hard safety gates: checked before anything else, each with its own
        // code (DO-NOT list: never issue a unit that is unscreened or reactive).
        match donor_screening_repo::find_by_unit(&connection, cross_match.blood_unit_id)? {
            None => {
                return Err(domain(
                    "SAMPLE_NOT_SCREENED",
                    format!("Bag {}: donor screening has not been recorded for this unit; it cannot be issued", cross_match.bag_number),
                ));
            }
            Some(screening) if screening.is_reactive() => {
                return Err(domain(
                    "BLOOD_UNIT_REACTIVE",
                    format!("Bag {}: donor screening is reactive/positive; this unit cannot be issued", cross_match.bag_number),
                ));
            }
            Some(_) => {}
        }
        if let Some(problem) = usable(&connection, cross_match)? {
            failures.push(problem);
        } else if cross_match.unit_status != "crossmatched" {
            failures.push(format!("Bag {}: is {}", cross_match.bag_number, cross_match.unit_status));
        } else if settings.require_second_verification && cross_match.verified_at.is_none() {
            failures.push(format!("Bag {}: cross-match not verified yet", cross_match.bag_number));
        } else {
            picked.push(cross_match.clone());
        }
    }
    if !failures.is_empty() {
        return Err(domain("ISSUE_REFUSED", format!("Nothing was issued. {}", failures.join("; "))));
    }
    let transaction = connection.transaction()?;
    for cross_match in &picked {
        if !blood_unit_repo::set_status(&transaction, cross_match.blood_unit_id, "crossmatched", "issued", Some(actor.id), None)?
            || !cross_match_repo::mark_issued(&transaction, cross_match.id, actor.id)?
        {
            return Err(domain("UNIT_CHANGED", "A unit changed meanwhile; reload and try again"));
        }
    }
    requests::refresh_status(&transaction, request_id)?;
    audit_service::record_in(&transaction, "bloodbank.issue", "blood_request", Some(&request_id.to_string()),
        &format!("Issued {}", picked.iter().map(|row| format!("bag {}", row.bag_number)).collect::<Vec<_>>().join(", ")),
        Some(&actor.username))?;
    transaction.commit()?;
    cross_match_repo::for_request(&connection, request_id)
}
