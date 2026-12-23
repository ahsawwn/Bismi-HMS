use super::{EscPos, ESC, GS};
use crate::services::reports::thermal_style::ThermalStyle;

#[test]
fn rows_keep_both_sides_whole_and_use_the_saved_width() {
    let mut receipt = EscPos::styled(ThermalStyle {
        columns: 32,
        line_gap_dots: 0,
        ..ThermalStyle::default()
    });
    receipt.row("A very long item name that needs wrapping", "Rs 12,345.00");
    let text = String::from_utf8_lossy(&receipt.finish()).into_owned();
    assert!(text.contains("A very long item\n"));
    let last = text.lines().find(|line| line.ends_with("Rs 12,345.00")).expect("amount");
    assert_eq!(last.len(), 32);
    assert!(last.starts_with("wrapping"));
}

#[test]
fn finish_feeds_and_cuts_the_paper() {
    let bytes = EscPos::styled(ThermalStyle::default()).finish();
    assert!(bytes.ends_with(&[b'\n', b'\n', b'\n', b'\n', b'\n', b'\n', b'\n', b'\n', GS, b'V', 1]));
}

#[test]
fn raster_logo_uses_a_complete_64_row_bitmap() {
    let mut receipt = EscPos::styled(ThermalStyle::default());
    receipt.logo();
    let bytes = receipt.finish();
    assert!(bytes
        .windows(8)
        .any(|w| w == [GS, b'v', b'0', 0, 8, 0, 64, 0]));
}

#[test]
fn logo_can_be_hidden_from_settings() {
    let mut receipt = EscPos::styled(ThermalStyle {
        logo_enabled: false,
        ..ThermalStyle::default()
    });
    receipt.logo();
    let bytes = receipt.finish();
    assert!(!bytes
        .windows(8)
        .any(|w| w == [GS, b'v', b'0', 0, 8, 0, 64, 0]));
}

#[test]
fn line_gap_is_applied_to_the_initial_line_spacing() {
    let bytes = EscPos::styled(ThermalStyle {
        line_gap_dots: 6,
        ..ThermalStyle::default()
    })
    .finish();
    assert!(bytes.windows(3).any(|w| w == [ESC, b'3', 30]));
}
