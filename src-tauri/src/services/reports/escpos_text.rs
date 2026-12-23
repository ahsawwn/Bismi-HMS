//! Text preparation for ESC/POS: plain ASCII, readable dates and word wrap.
//! The printers run code page 0, so anything else would come out as `?` or junk.

use crate::reports::pdf::typography::dates;

/// ASCII text on one line, with ISO dates printed as `24-Dec-2026`.
pub fn clean(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for character in dates(value).chars() {
        if character.is_ascii_graphic() || character == ' ' {
            out.push(character);
        } else {
            out.push_str(ascii(character));
        }
    }
    out
}

fn ascii(character: char) -> &'static str {
    match character {
        '\u{200b}'..='\u{200f}' | '\u{feff}' | '\r' => "",
        _ if character.is_whitespace() => " ",
        '·' | '•' | '‐'..='―' | '−' => "-",
        '‘' | '’' | '′' => "'",
        '“' | '”' | '″' => "\"",
        '…' => "...",
        '×' => "x",
        '÷' => "/",
        '±' => "+/-",
        '≥' => ">=",
        '≤' => "<=",
        '→' => "->",
        '°' => " deg ",
        'µ' | 'μ' => "u",
        '½' => "1/2",
        '¼' => "1/4",
        '¾' => "3/4",
        '²' => "2",
        '³' => "3",
        '₨' => "Rs",
        'À'..='Å' | 'Ā' => "A",
        'à'..='å' | 'ā' => "a",
        'Ç' => "C",
        'ç' => "c",
        'È'..='Ë' | 'Ē' => "E",
        'è'..='ë' | 'ē' => "e",
        'Ì'..='Ï' | 'Ī' => "I",
        'ì'..='ï' | 'ī' => "i",
        'Ñ' => "N",
        'ñ' => "n",
        'Ò'..='Ö' | 'Ø' | 'Ō' => "O",
        'ò'..='ö' | 'ø' | 'ō' => "o",
        'Ù'..='Ü' | 'Ū' => "U",
        'ù'..='ü' | 'ū' => "u",
        _ => "?",
    }
}

/// Word wrap of cleaned text. Leading spaces are kept as an indent and lines
/// after the first sit two columns further in; a longer word is split.
pub fn wrap(text: &str, columns: usize) -> Vec<String> {
    let columns = columns.max(1);
    if text.len() <= columns && !text.trim().is_empty() {
        return vec![text.trim_end().to_owned()];
    }
    let indent = (text.len() - text.trim_start().len()).min(columns / 2);
    let hanging = if indent == 0 { 0 } else { (indent + 2).min(columns / 2) };
    let mut lines = Vec::new();
    let mut line = " ".repeat(indent);
    let mut empty = true;
    for word in text.split_whitespace() {
        let mut word = word;
        if !empty && line.len() + 1 + word.len() > columns {
            lines.push(std::mem::replace(&mut line, " ".repeat(hanging)));
            empty = true;
        }
        while empty && line.len() + word.len() > columns {
            let (head, tail) = word.split_at(columns - line.len());
            line.push_str(head);
            lines.push(std::mem::replace(&mut line, " ".repeat(hanging)));
            word = tail;
        }
        if !empty {
            line.push(' ');
        }
        line.push_str(word);
        empty = false;
    }
    if !empty {
        lines.push(line);
    }
    lines
}

/// Label on the left, value on the right. Whatever is too long wraps on its
/// own side, so neither a name nor an amount is ever cut.
pub fn columns_row(left: &str, right: &str, columns: usize) -> Vec<String> {
    let pad = |left: &str, right: &str| {
        let gap = columns.saturating_sub(left.len() + right.len());
        format!("{left}{}{right}", " ".repeat(gap))
    };
    if right.is_empty() {
        return wrap(left, columns);
    }
    if left.len() + 1 + right.len() <= columns {
        return vec![pad(left, right)];
    }
    if right.len() <= columns / 2 {
        // Long item name: the amount sits beside its last line.
        let mut lines = wrap(left, columns - right.len() - 1);
        let last = lines.pop().unwrap_or_default();
        lines.push(pad(&last, right));
        return lines;
    }
    if left.len() <= columns / 2 {
        // Long value: it wraps in the right column beside a short label.
        return wrap(right, columns - left.len() - 1)
            .iter()
            .enumerate()
            .map(|(index, part)| pad(if index == 0 { left } else { "" }, part))
            .collect();
    }
    let mut lines = wrap(left, columns);
    lines.extend(wrap(right, columns).iter().map(|part| pad("", part)));
    lines
}

#[cfg(test)]
#[path = "escpos_text_tests.rs"]
mod tests;
