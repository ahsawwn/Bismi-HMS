//! Pregnancy drug advice. Advisory only: nothing here blocks a prescription.
//! A drug matches by brand (the start of what the doctor typed, e.g.
//! "Brufen 400 mg") or by its generic name anywhere in the text.

use crate::models::gynec::{CommonDrug, DrugSafety};

/// The late category applies from this week (3rd trimester).
pub const LATE_FROM_WEEK: i64 = 28;

fn normalise(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '+' { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// `needle` appears in `hay` as whole words.
fn has_words(hay: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    let padded_hay = format!(" {hay} ");
    padded_hay.contains(&format!(" {needle} "))
}

fn starts_with_words(hay: &str, needle: &str) -> bool {
    !needle.is_empty() && (hay == needle || hay.starts_with(&format!("{needle} ")))
}

/// The best drug for what was typed: a brand prefix beats a generic match,
/// and longer names beat shorter ones.
pub fn find_match<'a>(drugs: &'a [CommonDrug], typed: &str) -> Option<&'a CommonDrug> {
    let hay = normalise(typed);
    if hay.is_empty() {
        return None;
    }
    let mut best: Option<(u8, usize, &CommonDrug)> = None;
    for drug in drugs {
        let brand = normalise(&drug.name);
        let generic = drug.generic_name.as_deref().map(normalise).unwrap_or_default();
        let score = if starts_with_words(&hay, &brand) {
            Some((2, brand.len()))
        } else if has_words(&hay, &generic) || has_words(&hay, &brand) {
            Some((1, generic.len().max(brand.len())))
        } else {
            None
        };
        if let Some((rank, len)) = score {
            if best.is_none_or(|(r, l, _)| (rank, len) > (r, l)) {
                best = Some((rank, len, drug));
            }
        }
    }
    best.map(|(_, _, drug)| drug)
}

pub fn severity_of(category: Option<&str>) -> &'static str {
    match category {
        Some("D") | Some("X") => "contraindicated",
        Some("C") => "caution",
        Some("A") | Some("B") => "safe",
        _ => "unknown",
    }
}

pub fn check(drugs: &[CommonDrug], typed: &str, pregnancy_weeks: Option<i64>) -> DrugSafety {
    let Some(drug) = find_match(drugs, typed) else {
        return DrugSafety {
            drug_name: typed.trim().to_owned(),
            matched: None,
            generic_name: None,
            category: None,
            severity: "unknown".into(),
            note: None,
        };
    };
    let late = pregnancy_weeks.is_some_and(|weeks| weeks >= LATE_FROM_WEEK);
    let category = match (&drug.late_category, late) {
        (Some(late_category), true) => Some(late_category.clone()),
        _ => drug.category.clone(),
    };
    DrugSafety {
        drug_name: typed.trim().to_owned(),
        matched: Some(drug.name.clone()),
        generic_name: drug.generic_name.clone(),
        severity: severity_of(category.as_deref()).into(),
        category,
        note: drug.note.clone(),
    }
}

/// One printable line for a flagged drug, or `None` when it needs no caution.
pub fn caution_line(safety: &DrugSafety) -> Option<String> {
    let category = safety.category.as_deref().unwrap_or("?");
    let head = match safety.severity.as_str() {
        "contraindicated" => format!("{}: CONTRAINDICATED in pregnancy (category {category})", safety.drug_name),
        "caution" => format!("{}: use with caution in pregnancy (category {category})", safety.drug_name),
        _ => return None,
    };
    Some(match &safety.note {
        Some(note) => format!("{head}. {note}"),
        None => head,
    })
}
