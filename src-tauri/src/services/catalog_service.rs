//! Typing helpers shared by the consult and registration screens: the consult
//! text library (migration 055), the drug catalogue picker (056/058) and the
//! patient name autocomplete (057). Read-mostly lists; no money, no patients.

pub mod drugs;
pub mod history;
pub mod interpretations;
pub mod names;
pub mod suggestions;

pub use drugs::DrugOption;
pub use names::NameSuggestion;
pub use suggestions::Suggestion;

/// Trims and caps a free-text search; `None` for blank.
fn search_text(value: Option<String>) -> Option<String> {
    value
        .map(|text| text.trim().chars().take(80).collect::<String>())
        .filter(|text| !text.is_empty())
}

/// `%` and `_` are LIKE wildcards; escape them so a search matches literally.
fn like_escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")
}

fn clamp_limit(limit: Option<i64>, default: i64) -> i64 {
    limit.unwrap_or(default).clamp(1, 50)
}

/// An FTS5 phrase-prefix query for one token: `"word"*`. Quoting it turns off
/// FTS5's own query-syntax operators (`AND`, `-`, `*`...), so a typed name or
/// drug can never be read back as anything but a literal prefix match.
fn fts_prefix(word: &str) -> String {
    format!("\"{}\"*", word.replace('"', "\"\""))
}

#[cfg(test)]
mod tests;
