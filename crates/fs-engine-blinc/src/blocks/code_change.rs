//! The change between two texts of one editor: what Blinc's `on_change(&str)` leaves us (the whole new text) becomes the one change that
//! turns the old text into the new one.
//!
//! Pattern: Pure function (a common prefix and a common suffix, both cut at character boundaries; the bytes between them go, the new bytes
//! between them come). One keystroke, one paste, one deletion or one replacement is one change; two edits far apart in one report are
//! ONE change that spans both (the frame reports the whole stretch), which the host applies the same.

/// The change that turns `old` into `new`: the bytes `start..end` of `old` become `inserted`. UTF-8 byte offsets on character boundaries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The first byte that goes.
    pub start: usize,
    /// The byte after the last that goes.
    pub end: usize,
    /// The bytes that come.
    pub inserted: String,
}

/// The change from `old` to `new`, or `None` when they are the same text.
#[must_use]
pub fn text_change(old: &str, new: &str) -> Option<Change> {
    if old == new {
        return None;
    }
    let prefix = old
        .char_indices()
        .zip(new.chars())
        .take_while(|((_, a), b)| a == b)
        .last()
        .map_or(0, |((at, c), _)| at + c.len_utf8());
    let (old_tail, new_tail) = (&old[prefix..], &new[prefix..]);
    let suffix = old_tail
        .chars()
        .rev()
        .zip(new_tail.chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(c, _)| c.len_utf8())
        .sum::<usize>();
    Some(Change {
        start: prefix,
        end: old.len() - suffix,
        inserted: new[prefix..new.len() - suffix].to_owned(),
    })
}

/// The text after the change (for a row that the change turns `old` into `new`).
#[must_use]
pub fn applied(old: &str, change: &Change) -> String {
    let mut text =
        String::with_capacity(old.len() - (change.end - change.start) + change.inserted.len());
    text.push_str(&old[..change.start]);
    text.push_str(&change.inserted);
    text.push_str(&old[change.end..]);
    text
}
