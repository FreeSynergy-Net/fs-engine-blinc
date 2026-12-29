//! Tests: the default look is a theme the CSS reader and the theme operator accept: every token of the contract in its `:root`, no literal colour outside it that
//! the reader could not name, and what a CSS-less engine could not show is listed, not guessed.
//!
//! Pattern: Table of cases - the shipped sheet is read by the theme operator.

use fs_core_engine::Token;
use fs_core_operators::{Operator, OperatorSettings, Outcome, SettingValue};
use fs_engine_blinc::{DEFAULT_LOOK, engine_profile};
use fs_format_css::{Limits, read};
use fs_operator_theme::{ThemeInput, ThemeOperator, ThemeOutput};

/// The settings of this test: none is set, so the theme's own scene values stand.
struct NoSettings;

impl OperatorSettings for NoSettings {
    fn value(&self, _key: &str) -> Option<SettingValue> {
        None
    }
}

/// The default look read by the CSS reader and applied by the theme operator for this engine.
fn applied() -> ThemeOutput {
    let sheet = read(DEFAULT_LOOK.as_bytes(), &Limits::default()).expect("the default look is CSS");
    match ThemeOperator::new(engine_profile(), NoSettings)
        .decide(&ThemeInput::new("default", sheet))
    {
        Outcome::Yes(output) => output,
        other => panic!("the default look is a theme: {:?}", other.forget()),
    }
}

#[test]
fn the_default_look_gives_every_token() {
    let read = applied();
    assert_eq!(read.tokens.missing().len(), 0);
    assert_eq!(read.tokens.iter().count(), Token::ALL.len());
}

#[test]
fn the_default_look_has_part_rules_and_a_list_of_what_a_cssless_engine_cannot_show() {
    let read = applied();
    assert_ne!(read.rules.len(), 0, "the default look has part rules");
    assert!(
        read.left_out
            .iter()
            .any(|l| l.what.contains(".fs-item-disabled .fs-item-label")),
        "the descendant rules are listed, not taken"
    );
}
