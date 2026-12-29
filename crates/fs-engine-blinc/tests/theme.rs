//! Tests: the default look is a theme the one reader accepts: every token of the contract in its `:root`, no literal colour outside it that
//! the reader could not name, and what a CSS-less engine could not show is listed, not guessed.
//!
//! Pattern: Table of cases - the shipped sheet is read by the reader of the kit.

use fs_core_engine_contract::Token;
use fs_core_engine_theme::read_theme_css;
use fs_engine_blinc::DEFAULT_LOOK;

#[test]
fn the_default_look_gives_every_token() {
    let read = read_theme_css("default", DEFAULT_LOOK).expect("the default look is a theme");
    assert!(read.tokens.missing().is_empty());
    assert_eq!(read.tokens.iter().count(), Token::ALL.len());
}

#[test]
fn the_default_look_has_part_rules_and_a_list_of_what_a_cssless_engine_cannot_show() {
    let read = read_theme_css("default", DEFAULT_LOOK).expect("the default look is a theme");
    assert_ne!(read.rules.len(), 0, "the default look has part rules");
    assert!(
        read.left_out
            .iter()
            .any(|l| l.what.contains(".fs-item-disabled .fs-item-label")),
        "the descendant rules are listed, not taken"
    );
}
