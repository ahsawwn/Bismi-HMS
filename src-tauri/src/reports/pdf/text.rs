//! Text layout helpers for A4 PDFs. Clinical free text must wrap instead of
//! being silently shortened, so these helpers never introduce an ellipsis.

pub(super) fn chars_per_line(size: f32, width_mm: f32) -> usize {
    ((width_mm / (size * 0.52)).floor() as usize).max(1)
}

fn append_word(current: &mut String, word: &str, max_chars: usize, lines: &mut Vec<String>) {
    if word.is_empty() {
        return;
    }
    if current.is_empty() {
        current.push_str(word);
        return;
    }
    let used = current.chars().count();
    let needed = word.chars().count();
    if used + 1 + needed <= max_chars {
        current.push(' ');
        current.push_str(word);
        return;
    }
    lines.push(std::mem::take(current));
    current.push_str(word);
}

/// Greedy wrap that also breaks over-long single words and preserves blank lines.
pub(super) fn wrap_text(text: &str, max_chars: usize) -> Vec<String> {
    let max = max_chars.max(1);
    let mut lines = Vec::new();
    for raw_line in text.split('\n') {
        let mut current = String::new();
        for word in raw_line.split_whitespace() {
            let characters: Vec<char> = word.chars().collect();
            let mut start = 0;
            while characters.len() - start > max {
                if !current.is_empty() {
                    lines.push(std::mem::take(&mut current));
                }
                let chunk: String = characters[start..start + max].iter().collect();
                lines.push(chunk);
                start += max;
            }
            let tail: String = characters[start..].iter().collect();
            append_word(&mut current, &tail, max, &mut lines);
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
        assert_eq!(
            wrap_text("alpha beta gamma delta", 11),
            vec!["alpha beta", "gamma delta"]
        );
        assert_eq!(
            wrap_text("first\n\nsecond", 12),
            vec!["first", "", "second"]
        );
    }

    #[test]
    fn breaks_words_longer_than_a_line() {
        assert_eq!(wrap_text("abcdefghij", 4), vec!["abcd", "efgh", "ij"]);
    }

    #[test]
    fn never_produces_an_empty_line_list() {
        assert_eq!(wrap_text("", 10), vec![String::new()]);
        assert_eq!(chars_per_line(8.5, 174.0), 39);
    }
}
