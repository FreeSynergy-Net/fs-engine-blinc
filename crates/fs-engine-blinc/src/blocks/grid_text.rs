//! The text of a grid cell: the measure of a label as the engine draws it and the cut of a label with an ellipsis at the real width.
//!
//! Pattern: Value reader – pure functions over the text measure of Blinc.

/// The size of the text of a cell, as Blinc draws it without a rule of the look.
pub(super) const CELL_FONT_SIZE: f32 = 14.0;
/// The head is bold: its glyphs are a little wider than the measure of the regular face says.
pub(super) const HEAD_BOLD_FACTOR: f32 = 1.08;
/// The mark that shows a cut label.
pub(super) const ELLIPSIS: &str = "\u{2026}";

/// The width of `label` in logical pixels as the engine's text measure says (`factor` widens it for a bold face).
pub(super) fn measured(label: &str, factor: f32) -> f32 {
    blinc_layout::text_measure::measure_text(label, CELL_FONT_SIZE).width * factor
}

/// The label cut with an ellipsis so that it, and `keep` (a mark that is never cut, for example the order mark), fit in `room` logical
/// pixels. A label that fits is never cut; the cut happens at the real width, not at a guess.
pub fn fit_label(label: &str, keep: &str, room: f32, factor: f32) -> String {
    let keep_width = if keep.is_empty() {
        0.0
    } else {
        measured(keep, factor)
    };
    let free = room - keep_width;
    if measured(label, factor) <= free {
        return format!("{label}{keep}");
    }
    let chars: Vec<char> = label.chars().collect();
    let candidate = |length: usize| {
        let head: String = chars[..length].iter().collect();
        format!("{}{ELLIPSIS}", head.trim_end())
    };
    // the longest cut that fits, found by halving (a longer cut is never narrower): the measure runs log2(length) times, not length times
    let (mut low, mut high) = (0, chars.len());
    while low < high {
        let middle = (low + high).div_ceil(2);
        if measured(&candidate(middle), factor) <= free {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    if low > 0 {
        return format!("{}{keep}", candidate(low));
    }
    format!("{ELLIPSIS}{keep}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_that_fits_is_not_cut() {
        assert_eq!(fit_label("Name", "", 400.0, 1.0), "Name");
    }

    #[test]
    fn a_very_long_label_is_cut_at_the_room_and_keeps_its_mark() {
        let long = "x".repeat(5000);
        let shown = fit_label(&long, " \u{25b2}", 120.0, 1.08);
        assert!(shown.ends_with(" \u{25b2}"), "the order mark is never cut");
        assert!(shown.contains(ELLIPSIS));
        assert!(measured(&shown, 1.08) <= 120.0 + 1.0, "it fits the room");
        assert!(shown.len() < long.len());
    }
}
