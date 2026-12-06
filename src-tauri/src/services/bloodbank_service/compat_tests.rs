//! The safety net for the compatibility matrix: every recipient × donor ×
//! component combination (8 × 8 × 5 = 320) is checked twice — against
//! hand-written truth tables and against an antigen/antibody model written
//! independently of the lookup tables. Failures here kill patients.

use super::*;

/// Rows = recipient, columns = donor, both in `BLOOD_GROUPS` order
/// (A+, A-, B+, B-, AB+, AB-, O+, O-). 1 = may receive.
const RED_CELLS: [&str; 8] = [
    "11000011", // A+  ← A+, A-, O+, O-
    "01000001", // A-  ← A-, O-
    "00110011", // B+  ← B+, B-, O+, O-
    "00010001", // B-  ← B-, O-
    "11111111", // AB+ ← all
    "01010101", // AB- ← A-, B-, AB-, O-
    "00000011", // O+  ← O+, O-
    "00000001", // O-  ← O- only
];

const PLASMA: [&str; 8] = [
    "11001100", // A+  ← A, AB plasma
    "11001100", // A-
    "00111100", // B+  ← B, AB plasma
    "00111100", // B-
    "00001100", // AB+ ← AB plasma only
    "00001100", // AB-
    "11111111", // O+  ← any plasma
    "11111111", // O-
];

fn table(component: &str) -> Option<&'static [&'static str; 8]> {
    match component {
        "whole" | "prbc" => Some(&RED_CELLS),
        "ffp" => Some(&PLASMA),
        _ => None,
    }
}

/// (has A, has B, has D) antigens on the red cells.
fn antigens(group: &str) -> (bool, bool, bool) {
    let abo = group.trim_end_matches(['+', '-']);
    (abo.contains('A'), abo.contains('B'), group.ends_with('+'))
}

/// Independent model: red cells may not bring an antigen the recipient lacks;
/// plasma may not bring an antibody against the recipient's ABO antigens.
fn oracle(recipient: &str, component: &str, donor: &str) -> bool {
    let (ra, rb, rd) = antigens(recipient);
    let (da, db, dd) = antigens(donor);
    match component {
        "whole" | "prbc" => (!da || ra) && (!db || rb) && (!dd || rd),
        "ffp" => (!ra || da) && (!rb || db),
        _ => true,
    }
}

#[test]
fn every_combination_matches_the_truth_tables() {
    let mut checked = 0;
    for (row, recipient) in BLOOD_GROUPS.iter().enumerate() {
        for (column, donor) in BLOOD_GROUPS.iter().enumerate() {
            for component in COMPONENTS {
                let expected = match table(component) {
                    Some(rows) => rows[row].as_bytes()[column] == b'1',
                    None => true,
                };
                let actual = is_compatible(recipient, component, donor).expect("valid input");
                assert_eq!(
                    actual, expected,
                    "recipient {recipient}, donor {donor} {component}: expected {expected}"
                );
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 8 * 8 * 5);
}

#[test]
fn every_combination_matches_the_antigen_model() {
    for recipient in BLOOD_GROUPS {
        for donor in BLOOD_GROUPS {
            for component in COMPONENTS {
                assert_eq!(
                    is_compatible(recipient, component, donor).expect("valid input"),
                    oracle(recipient, component, donor),
                    "recipient {recipient}, donor {donor} {component}"
                );
            }
        }
    }
}

#[test]
fn acceptance_scenarios() {
    // A+ patient, PRBC: A+, A-, O+, O- only.
    for donor in ["A+", "A-", "O+", "O-"] {
        assert!(is_compatible("A+", "prbc", donor).unwrap(), "{donor}");
    }
    for donor in ["B+", "B-", "AB+", "AB-"] {
        assert!(!is_compatible("A+", "prbc", donor).unwrap(), "{donor}");
    }
    // FFP is reverse ABO: A+ may have AB+ plasma, never O+.
    assert!(is_compatible("A+", "ffp", "AB+").unwrap());
    assert!(!is_compatible("A+", "ffp", "O+").unwrap());
    // O- receives only O- red cells, but AB plasma.
    for donor in BLOOD_GROUPS {
        assert_eq!(is_compatible("O-", "prbc", donor).unwrap(), donor == "O-", "{donor}");
        assert_eq!(is_compatible("O-", "whole", donor).unwrap(), donor == "O-", "{donor}");
    }
    assert!(is_compatible("O-", "ffp", "AB-").unwrap());
    assert!(is_compatible("O-", "ffp", "AB+").unwrap());
    // AB+ is the universal red-cell recipient; AB plasma the universal plasma.
    for group in BLOOD_GROUPS {
        assert!(is_compatible("AB+", "prbc", group).unwrap());
        assert!(is_compatible(group, "ffp", "AB+").unwrap());
        assert!(is_compatible(group, "ffp", "AB-").unwrap());
    }
}

#[test]
fn whole_blood_and_prbc_follow_the_same_rule() {
    for recipient in BLOOD_GROUPS {
        for donor in BLOOD_GROUPS {
            assert_eq!(
                is_compatible(recipient, "whole", donor).unwrap(),
                is_compatible(recipient, "prbc", donor).unwrap()
            );
        }
    }
}

#[test]
fn unknown_values_are_errors_never_a_silent_answer() {
    let code = |result: Result<bool, AppError>| result.unwrap_err().code();
    assert_eq!(code(is_compatible("A+", "plasma", "A+")), "INVALID_COMPONENT");
    assert_eq!(code(is_compatible("A", "prbc", "A+")), "INVALID_BLOOD_GROUP");
    assert_eq!(code(is_compatible("A+", "prbc", "a+")), "INVALID_BLOOD_GROUP");
    assert_eq!(code(is_compatible("", "cryo", "A+")), "INVALID_BLOOD_GROUP");
    assert_eq!(code(is_compatible("A+", "platelets", "Bombay")), "INVALID_BLOOD_GROUP");
}

#[test]
fn shelf_life_per_component() {
    assert_eq!(shelf_life_days("whole").unwrap(), 35);
    assert_eq!(shelf_life_days("prbc").unwrap(), 42);
    assert_eq!(shelf_life_days("ffp").unwrap(), 365);
    assert_eq!(shelf_life_days("platelets").unwrap(), 5);
    assert_eq!(shelf_life_days("cryo").unwrap(), 365);
    assert!(shelf_life_days("serum").is_err());
}
