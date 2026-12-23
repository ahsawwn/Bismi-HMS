//! One typography pass for every PDF string: dates as DD-MMM-YYYY (24 h times),
//! money as `Rs. 1,234.50`, and characters Source Sans 3 lacks spelled out.
//! Builders keep passing plain values; nothing printed skips this pass.

use super::fonts::has_glyph;

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Integer paise to rupees, e.g. `Rs 1,234.56` (shown as `Rs. 1,234.56` in PDFs).
pub fn format_pkr(paise: i64) -> String {
    let negative = paise < 0;
    let absolute = paise.unsigned_abs();
    let whole = (absolute / 100).to_string();
    let mut grouped = String::with_capacity(whole.len() + whole.len() / 3);
    for (index, character) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(character);
    }
    let sign = if negative { "-" } else { "" };
    format!("{sign}Rs {grouped}.{:02}", absolute % 100)
}

/// The string as it is printed.
pub fn display(text: &str) -> String {
    money(&dates(text)).chars().map(glyph).collect()
}

/// `Rs 12` → `Rs. 12` where `Rs` is a word of its own followed by an amount.
fn money(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 4);
    for (i, character) in chars.iter().enumerate() {
        out.push(*character);
        let word = *character == 's'
            && i >= 1
            && chars[i - 1] == 'R'
            && (i < 2 || !chars[i - 2].is_alphanumeric());
        if word && chars.get(i + 1) == Some(&' ') && chars.get(i + 2).is_some_and(char::is_ascii_digit) {
            out.push('.');
        }
    }
    out
}

fn glyph(character: char) -> String {
    match character {
        _ if character.is_whitespace() => character.to_string(),
        _ if has_glyph(character) => character.to_string(),
        '≥' => ">=".into(),
        '≤' => "<=".into(),
        '→' => "->".into(),
        '✓' | '✔' => "Yes".into(),
        '✗' | '✘' => "No".into(),
        '☐' => "[ ]".into(),
        '☑' | '☒' => "[x]".into(),
        _ => "?".into(),
    }
}

fn digits(chars: &[char], start: usize, count: usize) -> Option<u32> {
    let slice = chars.get(start..start + count)?;
    if !slice.iter().all(char::is_ascii_digit) {
        return None;
    }
    slice.iter().collect::<String>().parse().ok()
}

/// A `YYYY-MM-DD` at `i` with an optional ` HH:MM[:SS[.fff]][Z]`: (text, length).
fn date_at(chars: &[char], i: usize) -> Option<(String, usize)> {
    if i > 0 && chars[i - 1].is_alphanumeric() {
        return None;
    }
    let year = digits(chars, i, 4)?;
    let month = digits(chars, i + 5, 2)?;
    let day = digits(chars, i + 8, 2)?;
    if chars[i + 4] != '-' || chars[i + 7] != '-' || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let mut end = i + 10;
    let next = |at: usize| chars.get(at).copied();
    if next(end).is_some_and(|c| c.is_ascii_digit()) || (next(end) == Some('-') && next(end + 1).is_some_and(|c| c.is_ascii_digit())) {
        return None;
    }
    let mut out = format!("{day:02}-{}-{year}", MONTHS[month as usize - 1]);
    if matches!(next(end), Some(' ') | Some('T')) && next(end + 3) == Some(':') {
        if let (Some(hour), Some(minute)) = (digits(chars, end + 1, 2), digits(chars, end + 4, 2)) {
            out.push_str(&format!(" {hour:02}:{minute:02}"));
            end += 6;
            if next(end) == Some(':') && digits(chars, end + 1, 2).is_some() {
                end += 3;
                if next(end) == Some('.') {
                    end += 1;
                    while next(end).is_some_and(|c| c.is_ascii_digit()) {
                        end += 1;
                    }
                }
            }
            if next(end) == Some('Z') {
                end += 1;
            }
        }
    }
    Some((out, end - i))
}

/// ISO dates in a text as `24-Dec-2026`; also used by the raw ESC/POS slips.
pub(crate) fn dates(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if i + 10 <= chars.len() {
            if let Some((date, length)) = date_at(&chars, i) {
                out.push_str(&date);
                i += length;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_paisa_as_pakistan_rupees() {
        assert_eq!(format_pkr(123_456), "Rs 1,234.56");
        assert_eq!(format_pkr(0), "Rs 0.00");
        assert_eq!(format_pkr(-50), "-Rs 0.50");
        assert_eq!(display(&format_pkr(123_450)), "Rs. 1,234.50");
        assert_eq!(display("Rs. 5.00"), "Rs. 5.00");
    }

    #[test]
    fn iso_dates_print_day_month_year() {
        assert_eq!(display("2025-12-07"), "07-Dec-2025");
        assert_eq!(display("Seen 2026-01-05 14:30:59 by Dr A"), "Seen 05-Jan-2026 14:30 by Dr A");
        assert_eq!(display("2026-11-29T08:05:00.123Z"), "29-Nov-2026 08:05");
        assert_eq!(display("2026-11-01 to 2026-11-30"), "01-Nov-2026 to 30-Nov-2026");
    }

    #[test]
    fn other_numbers_are_left_alone() {
        for text in ["INV-20261129-001", "12345-1234567-1", "0300-1234567", "2026-11", "2026-13-01", "A2026-11-01"] {
            assert_eq!(display(text), text);
        }
    }

    #[test]
    fn missing_glyphs_are_spelled_out() {
        assert_eq!(display("Done ☐"), if has_glyph('☐') { "Done ☐" } else { "Done [ ]" });
        assert_eq!(display("Hb ≥ 12"), if has_glyph('≥') { "Hb ≥ 12" } else { "Hb >= 12" });
        assert_eq!(display("Temp 37.0 °C · SpO2 98% — ok"), "Temp 37.0 °C · SpO2 98% — ok");
    }
}
