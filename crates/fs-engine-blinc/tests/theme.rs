//! Tests: the default theme is data that reads, every token becomes one custom property, the sheet holds no colour of its own, and a theme
//! that lacks a token or names an unknown one is refused whole.
//!
//! Pattern: Table of cases - each test reads one theme text and looks at the sheet or the refusal.

use fs_core_engine_contract::{SceneCode, Token};
use fs_engine_blinc::{default_sheet, read_theme, sheet};

const DEFAULT_THEME: &str = include_str!("../assets/default-theme.toml");

#[test]
fn the_default_theme_gives_every_token() {
    let set = read_theme(DEFAULT_THEME).expect("the default theme reads");
    assert!(set.missing().is_empty());
}

#[test]
fn the_sheet_has_one_custom_property_per_token() {
    let text = default_sheet();
    for token in Token::ALL {
        let property = format!("--fs-{}: ", token.word());
        assert_eq!(text.matches(&property).count(), 1, "{}", token.word());
    }
}

#[test]
fn the_mapping_rules_hold_no_literal_colour() {
    let rules = default_sheet().split_once("}\n").expect("a :root block").1;
    assert!(
        !rules.contains('#'),
        "a literal colour in the mapping sheet"
    );
}

#[test]
fn a_theme_that_lacks_a_token_is_refused_as_look_unsupported() {
    let set = read_theme("page = \"#ffffff\"\n").expect("a partial theme reads");
    let refused = sheet("night", &set).unwrap_err();
    assert_eq!(refused.code(), SceneCode::LookUnsupported);
}

#[test]
fn a_theme_with_an_unknown_token_or_a_bad_value_is_refused_whole() {
    assert_eq!(
        read_theme("sparkle = \"#ffffff\"\n").unwrap_err().code(),
        SceneCode::TokenUnknown
    );
    assert_eq!(
        read_theme("page = \"white\"\n").unwrap_err().code(),
        SceneCode::TokenValueBad
    );
    assert_eq!(
        read_theme("page = 3\n").unwrap_err().code(),
        SceneCode::TokenValueBad
    );
}
