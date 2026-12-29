//! The drawer of the block `search-field`: a one-line search input with an icon, the query or its placeholder, a clear mark and a count.
//!
//! Pattern: Adapter – the parts are the ones the block names (`root`, `icon`, `input`, `clear`, `count`). The node carries the displayed
//! text slots `query` and `placeholder` and the whole number `hits`. The states `disabled`, `focus` and `busy` are the state flags of the
//! node (`Disabled`, `Focused`, `Busy`); `filled` follows the query. A state is shown by a class AND by a mark that is not a colour: the
//! marks of `form-field` are used as they are (one meaning per mark: `|` for the focus, `(off)` for a disabled field, `~` before a
//! placeholder), `...` instead of the count while the search runs, an `x` as the clear part while there is a query that can be cleared.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_component::search_field::SearchField;
use fs_core_engine_contract::{Node, SceneRefusal, StateFlag};

use super::read::{number_of, text_of};

pub use super::form_field::{DISABLED_MARK, FOCUS_MARK, PLACEHOLDER_MARK};

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 5] = ["root", "icon", "input", "clear", "count"];

/// The icon of the field (the key that starts a search in many programs).
pub const ICON_MARK: &str = "/";
/// The clear part, drawn while there is a query that can be cleared.
pub const CLEAR_MARK: &str = "x";
/// Drawn instead of the count while the search runs.
pub const BUSY_MARK: &str = "...";

/// The values the node carries.
pub fn values(node: &Node) -> SearchField {
    SearchField {
        query: text_of(node, "query").unwrap_or_default(),
        placeholder: text_of(node, "placeholder"),
        hits: number_of(node, "hits").and_then(|n| usize::try_from(n).ok()),
        busy: node.state.has(StateFlag::Busy),
        disabled: node.state.has(StateFlag::Disabled),
        focused: node.state.has(StateFlag::Focused),
    }
}

/// The words of the count part: `...` while the search runs, else the number of hits (none when there is nothing to count).
pub fn count_text(view: &SearchField) -> Option<String> {
    if view.busy {
        return Some(BUSY_MARK.to_owned());
    }
    view.shown_hits().map(|n| n.to_string())
}

/// The words in the input part, in order: the mark `~` before a placeholder, the query or the placeholder, the mark `(off)` of a disabled field.
pub fn input_words(view: &SearchField) -> Vec<String> {
    let mut words = Vec::new();
    if view.is_empty() && view.placeholder.is_some() {
        words.push(PLACEHOLDER_MARK.to_owned());
    }
    if let Some(shown) = view.input_text() {
        words.push(shown.to_owned());
    }
    if view.disabled {
        words.push(DISABLED_MARK.to_owned());
    }
    words
}

/// The element of the field.
pub fn draw_values(view: &SearchField) -> Div {
    let mut root = div().class("fs-search-field");
    for state in view.states() {
        root = root.class(format!("fs-search-field-{state}"));
    }
    let mut input = div().class("fs-search-field-input").flex_row().gap(1.0);
    if view.is_empty() {
        input = input.class("fs-search-field-placeholder");
    }
    for words in input_words(view) {
        input = input.child(text(words));
    }
    if view.focused {
        input = input.child(div().class("fs-search-field-caret").child(text(FOCUS_MARK)));
    }
    root = root
        .flex_row()
        .gap(1.0)
        .child(div().class("fs-search-field-icon").child(text(ICON_MARK)))
        .child(input);
    if view.clear_offered() {
        root = root.child(div().class("fs-search-field-clear").child(text(CLEAR_MARK)));
    }
    if let Some(words) = count_text(view) {
        root = root.child(div().class("fs-search-field-count").child(text(words)));
    }
    root
}

/// The drawer of a scene node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw(node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_values(&values(node)))
}
