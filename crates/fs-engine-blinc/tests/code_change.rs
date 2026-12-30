//! Tests: the change between two texts is the smallest stretch that differs, on character boundaries, and applying it gives the new text.

use fs_engine_blinc::blocks_parts::{CodeChange, code_change_applied, text_change};

fn round(old: &str, new: &str) -> Option<CodeChange> {
    let change = text_change(old, new);
    match &change {
        Some(change) => assert_eq!(code_change_applied(old, change), new, "{old:?} -> {new:?}"),
        None => assert_eq!(old, new),
    }
    change
}

fn change(start: usize, end: usize, inserted: &str) -> Option<CodeChange> {
    Some(CodeChange {
        start,
        end,
        inserted: inserted.to_owned(),
    })
}

#[test]
fn the_same_text_is_no_change() {
    assert_eq!(round("same", "same"), None);
    assert_eq!(round("", ""), None);
}

#[test]
fn typing_pasting_deleting_and_replacing_are_one_change_each() {
    assert_eq!(round("ab", "aXb"), change(1, 1, "X"));
    assert_eq!(round("ab", "abcd"), change(2, 2, "cd"));
    assert_eq!(round("abcd", "ad"), change(1, 3, ""));
    assert_eq!(round("abcd", "aXd"), change(1, 3, "X"));
    assert_eq!(round("", "new"), change(0, 0, "new"));
    assert_eq!(round("old", ""), change(0, 3, ""));
}

#[test]
fn a_repeated_letter_does_not_overlap_the_prefix_and_the_suffix() {
    assert_eq!(round("aa", "aaa"), change(2, 2, "a"));
    assert_eq!(round("aaa", "aa"), change(2, 3, ""));
    assert_eq!(round("abab", "ababab"), change(4, 4, "ab"));
}

#[test]
fn the_offsets_are_bytes_on_character_boundaries() {
    assert_eq!(round("aéb", "aéXb"), change(3, 3, "X"));
    assert_eq!(round("é", "è"), change(0, 2, "è"));
    assert_eq!(round("日本語", "日語"), change(3, 6, ""));
    assert_eq!(round("a\r\nb", "a\nb"), change(1, 2, ""));
}
