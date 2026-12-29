//! The default look: the tokens of the default THEME (data) written as custom properties, then the mapping sheet (CSS) that uses only them.
//!
//! Pattern: Strategy + Adapter – a theme is a token set of the engine contract (`TokenSet`), checked when it is read; this file maps each
//! token to the custom property `--fs-` + its word. The sheet adds no value of its own, and no default lives in code: the default
//! values are the data of `assets/default-theme.toml`. A token set that lacks a token is refused as `look-unsupported`. The raster loads the
//! sheet once when its window mounts, so the headless raster and a live window use the same sheet.

use std::sync::OnceLock;

use fs_core_engine_contract::{SceneCode, SceneRefusal, Token, TokenSet, refuse};

/// The name of the one look this engine has.
pub const DEFAULT_NAME: &str = "default";

/// The data of the default theme: one line per token (`assets/default-theme.toml`).
const DEFAULT_THEME: &str = include_str!("../assets/default-theme.toml");

/// The mapping sheet (`assets/default-look.css`): calm, light, every rule on a class the drawers set, only `var(--fs-*)` for values.
const MAPPING_SHEET: &str = include_str!("../assets/default-look.css");

/// The token set of a theme file: `word = "value"` lines.
///
/// # Errors
/// `token-unknown` or `token-value-bad` from the token set, `token-value-bad` for a line that is not a text value or a file that is not
/// TOML (the theme is refused whole).
pub fn read_theme(text: &str) -> Result<TokenSet, SceneRefusal> {
    let table: toml::Table = text
        .parse()
        .map_err(|_| refuse(SceneCode::TokenValueBad).with_text("token", "theme"))?;
    let mut pairs = Vec::with_capacity(table.len());
    for (word, value) in &table {
        let toml::Value::String(value) = value else {
            return Err(refuse(SceneCode::TokenValueBad).with_text("token", word.as_str()));
        };
        pairs.push((word.as_str(), value.as_str()));
    }
    TokenSet::from_pairs(pairs)
}

/// The sheet of a theme: its tokens as the custom properties of `:root`, then the mapping sheet.
///
/// # Errors
/// `look-unsupported` (with `look`) when the theme lacks a token (this engine maps every token; it never draws a fallback colour).
pub fn sheet(look: &str, set: &TokenSet) -> Result<String, SceneRefusal> {
    if !set.missing().is_empty() {
        return Err(refuse(SceneCode::LookUnsupported).with_text("look", look));
    }
    let mut root = String::from(":root {\n");
    for (token, value) in set.iter() {
        root.push_str(&format!("  {}: {};\n", property(token), value.text()));
    }
    root.push_str("}\n");
    Ok(root + MAPPING_SHEET)
}

/// The custom property of a token: `--fs-` + its word (the one place the name is made).
#[must_use]
pub fn property(token: Token) -> String {
    format!("--fs-{}", token.word())
}

/// The sheet of the default look.
///
/// # Panics
/// Never: the data of the default theme is read by a test.
#[must_use]
pub fn default_sheet() -> &'static str {
    static SHEET: OnceLock<String> = OnceLock::new();
    SHEET.get_or_init(|| {
        let set = read_theme(DEFAULT_THEME).expect("the default theme reads");
        sheet(DEFAULT_NAME, &set).expect("the default theme has every token")
    })
}
