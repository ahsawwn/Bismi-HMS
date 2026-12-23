use super::{clean, columns_row, wrap};

#[test]
fn symbols_and_accents_become_plain_ascii_instead_of_question_marks() {
    assert_eq!(clean("Token T-1 · 10:30 — José’s"), "Token T-1 - 10:30 - Jose's");
    assert_eq!(clean("Stop if rash;\ncall 2×"), "Stop if rash; call 2x");
    assert_eq!(clean("exp 2027-01-14"), "exp 14-Jan-2027");
    assert_eq!(clean("BCH-20261224-0001 35202-1234510-0"), "BCH-20261224-0001 35202-1234510-0");
}

#[test]
fn wrapping_loses_no_letters_and_never_exceeds_the_paper() {
    let text = "Laparoscopic cholecystectomy with Pneumonoultramicroscopicsilicovolcanoconiosis check";
    for columns in [10, 32, 48] {
        let lines = wrap(text, columns);
        assert!(lines.iter().all(|line| line.len() <= columns));
        assert_eq!(lines.concat().replace(' ', ""), text.replace(' ', ""));
    }
    assert_eq!(wrap("  + one two three", 11), ["  + one two", "    three"]);
    assert!(wrap("   ", 32).is_empty());
}

#[test]
fn long_names_wrap_beside_their_label() {
    let rows = columns_row("Doctor", "Dr. Syed Muhammad Imad Aurangzeb Khan Niazi Senior", 48);
    assert!(rows.len() == 2 && rows[0].starts_with("Doctor ") && rows.iter().all(|row| row.len() == 48));
    assert_eq!(columns_row("Name", "Muhammad Abdullah Khan Niazi", 48).len(), 1);
}

#[test]
fn long_items_wrap_and_the_amount_stays_on_the_right() {
    let rows = columns_row("  Thyroid Stimulating Hormone (TSH) 3rd Generation", "Rs 1,800.00", 48);
    assert_eq!(rows.len(), 2);
    assert!(rows[1].trim_start().starts_with("Generation") || rows[1].contains("Generation"));
    assert!(rows[1].ends_with(" Rs 1,800.00") && rows[1].len() == 48);
    let both = columns_row(&"left ".repeat(8), &"right ".repeat(8), 32);
    assert!(both.iter().all(|row| row.len() <= 32));
}
