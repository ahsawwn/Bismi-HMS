//! Width-based word wrap. Clinical free text must wrap instead of being
//! silently shortened, so nothing here introduces an ellipsis.

use super::fonts::text_width_mm;
use super::style::Face;

/// Greedy wrap to `width` mm that breaks over-long words and keeps blank lines.
pub(super) fn wrap(text: &str, face: Face, size: f32, width: f32) -> Vec<String> {
    let fits = |value: &str| text_width_mm(value, face, size, 0.0) <= width + 0.01;
    let mut lines = Vec::new();
    for raw_line in text.split('\n') {
        let mut current = String::new();
        for word in raw_line.split_whitespace() {
            let candidate = if current.is_empty() { word.to_owned() } else { format!("{current} {word}") };
            if fits(&candidate) {
                current = candidate;
                continue;
            }
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            // A word longer than the line is broken where it runs out of room.
            for character in word.chars() {
                let mut next = current.clone();
                next.push(character);
                if !current.is_empty() && !fits(&next) {
                    lines.push(std::mem::take(&mut current));
                    next = character.to_string();
                }
                current = next;
            }
        }
        lines.push(current);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_on_words_and_keeps_blank_lines() {
        let width = text_width_mm("alpha beta", Face::Regular, 10.0, 0.0);
        assert_eq!(wrap("alpha beta gamma", Face::Regular, 10.0, width), vec!["alpha beta", "gamma"]);
        assert_eq!(wrap("first\n\nsecond", Face::Regular, 10.0, 100.0), vec!["first", "", "second"]);
    }

    #[test]
    fn breaks_words_longer_than_a_line() {
        let lines = wrap("abcdefghijklmnop", Face::Regular, 10.0, 10.0);
        assert!(lines.len() > 1);
        assert_eq!(lines.concat(), "abcdefghijklmnop");
    }

    #[test]
    fn never_produces_an_empty_line_list() {
        assert_eq!(wrap("", Face::Regular, 10.0, 10.0), vec![String::new()]);
    }
}
