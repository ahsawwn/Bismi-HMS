//! ABO/Rh compatibility. HARD SAFETY REQUIREMENT: every cross-match, issue and
//! transfusion start goes through `is_compatible`. Any change here must keep
//! `compat_tests.rs` (all 8 × 8 × 5 combinations) passing.
//!
//! - Whole blood / PRBC: the donor's red cells must carry no antigen (A, B, D)
//!   the recipient lacks.
//! - FFP: the donor's plasma must carry no antibody against the recipient's
//!   cells, i.e. the donor's ABO antigens include the recipient's. Rh is not
//!   matched for plasma. An O recipient may receive any group's plasma; AB
//!   plasma is universal.
//! - Platelets and cryo: ABO preferred, not required.

use crate::errors::AppError;

pub const BLOOD_GROUPS: [&str; 8] = ["A+", "A-", "B+", "B-", "AB+", "AB-", "O+", "O-"];
pub const COMPONENTS: [&str; 5] = ["whole", "prbc", "ffp", "platelets", "cryo"];

pub fn is_compatible(recipient: &str, donor_component: &str, donor_group: &str) -> Result<bool, AppError> {
    ensure_group(recipient)?;
    ensure_group(donor_group)?;
    match donor_component {
        "whole" | "prbc" => Ok(accepted_groups(recipient).contains(&donor_group)),
        "ffp" => Ok(accepted_plasma_groups(recipient).contains(&donor_group)),
        "platelets" | "cryo" => Ok(true),
        _ => Err(AppError::Domain {
            code: "INVALID_COMPONENT",
            message: format!("Unknown blood component '{donor_component}'"),
        }),
    }
}

pub fn ensure_group(group: &str) -> Result<(), AppError> {
    if BLOOD_GROUPS.contains(&group) {
        Ok(())
    } else {
        Err(AppError::Domain {
            code: "INVALID_BLOOD_GROUP",
            message: format!("'{group}' is not a blood group (use A+, A-, B+, B-, AB+, AB-, O+ or O-)"),
        })
    }
}

pub fn ensure_component(component: &str) -> Result<(), AppError> {
    if COMPONENTS.contains(&component) {
        Ok(())
    } else {
        Err(AppError::Domain {
            code: "INVALID_COMPONENT",
            message: format!("Unknown blood component '{component}'"),
        })
    }
}

/// Red cells (whole blood, PRBC): groups the recipient may receive.
fn accepted_groups(recipient: &str) -> &'static [&'static str] {
    match recipient {
        "O-" => &["O-"],
        "O+" => &["O-", "O+"],
        "A-" => &["O-", "A-"],
        "A+" => &["O-", "O+", "A-", "A+"],
        "B-" => &["O-", "B-"],
        "B+" => &["O-", "O+", "B-", "B+"],
        "AB-" => &["O-", "A-", "B-", "AB-"],
        "AB+" => &["O-", "O+", "A-", "A+", "B-", "B+", "AB-", "AB+"],
        _ => &[],
    }
}

/// Plasma (FFP): groups whose plasma the recipient may receive.
fn accepted_plasma_groups(recipient: &str) -> &'static [&'static str] {
    match recipient {
        "O-" | "O+" => &["O-", "O+", "A-", "A+", "B-", "B+", "AB-", "AB+"],
        "A-" | "A+" => &["A-", "A+", "AB-", "AB+"],
        "B-" | "B+" => &["B-", "B+", "AB-", "AB+"],
        "AB-" | "AB+" => &["AB-", "AB+"],
        _ => &[],
    }
}

/// Plain-words reason shown to the bench when a unit is refused.
pub fn incompatibility_reason(recipient: &str, component: &str, donor_group: &str) -> String {
    // "an A+", "an AB-", "an O+", but "a B+".
    let article = if recipient.starts_with('B') { "a" } else { "an" };
    format!(
        "Incompatible: {donor_group} {} cannot be given to {article} {recipient} patient",
        component_label(component)
    )
}

pub fn component_label(component: &str) -> &'static str {
    match component {
        "whole" => "whole blood",
        "prbc" => "PRBC",
        "ffp" => "FFP",
        "platelets" => "platelets",
        "cryo" => "cryo",
        _ => "unit",
    }
}

/// Maximum shelf life from collection, in days.
pub fn shelf_life_days(component: &str) -> Result<i64, AppError> {
    ensure_component(component)?;
    Ok(match component {
        "whole" => 35,
        "prbc" => 42,
        "platelets" => 5,
        _ => 365, // ffp, cryo (frozen)
    })
}

#[cfg(test)]
#[path = "compat_tests.rs"]
mod tests;
