//! The drawers of the blocks `list` and `item`: the fallback of a menu bar and a menu entry, and the plain list of lines.
//!
//! Pattern: Adapter – a list is a column whose children (the items) stand one below the other; an item shows its `label` (and its
//! `shortcut`, dimmed, when the composer wrote one). A `Disabled` item gets a class and a mark glyph, so it differs without a style sheet
//! and for readers who do not see colour; a `Selected` item gets a class and the mark `>`. A list that carries the slots `count` and
//! `offset` draws a scroll position line such as `3-5/12`. The drawers read only displayed values; nothing here is a command or builds a route.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_engine_contract::{Node, SceneRefusal, StateFlag};

use super::read::{number_of, text_of};

/// The parts the list drawer sets as classes.
pub const LIST_PARTS_USED: [&str; 2] = ["root", "scroll"];

/// The parts the item drawer sets as classes.
pub const ITEM_PARTS_USED: [&str; 4] = ["root", "label", "shortcut", "mark"];

/// The mark in front of a disabled item.
pub const DISABLED_MARK: &str = "x";

/// The mark in front of a selected item.
pub const SELECTED_MARK: &str = ">";

/// How dim the shortcut is drawn.
const SHORTCUT_OPACITY: f32 = 0.6;

/// What an item shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// The words of the line; empty draws an empty label.
    pub label: String,
    /// The shortcut as written, when the line has one.
    pub shortcut: Option<String>,
    /// Does the line's condition not hold?
    pub disabled: bool,
    /// Is the line the selected one?
    pub selected: bool,
}

/// The values the node carries; a missing slot is an empty, enabled item.
pub fn values(node: &Node) -> Item {
    Item {
        label: text_of(node, "label").unwrap_or_default(),
        shortcut: text_of(node, "shortcut"),
        disabled: node.state.has(StateFlag::Disabled),
        selected: node.state.has(StateFlag::Selected),
    }
}

/// The element of a list (the items are its children).
pub fn draw_list() -> Div {
    div().class("fs-list").flex_col()
}

/// The element of one item.
pub fn draw_values(view: &Item) -> Div {
    let mut root = div().class("fs-item").flex_row();
    if view.disabled {
        root = root
            .class("fs-item-disabled")
            .child(div().class("fs-item-mark").child(text(DISABLED_MARK)));
    }
    if view.selected {
        root = root
            .class("fs-item-selected")
            .child(div().class("fs-item-mark").child(text(SELECTED_MARK)));
    }
    root = root.child(div().class("fs-item-label").child(text(&view.label)));
    if let Some(shortcut) = &view.shortcut {
        root = root.child(
            div()
                .class("fs-item-shortcut")
                .opacity(SHORTCUT_OPACITY)
                .child(text(shortcut)),
        );
    }
    root
}

/// The scroll position line of a list that shows items `offset + 1` to `offset + shown` of `count`, e.g. `3-5/12`.
pub fn scroll_text(count: i64, offset: i64, shown: usize) -> String {
    let shown = i64::try_from(shown).unwrap_or(i64::MAX);
    let count = count.max(0);
    let first = offset.clamp(0, count);
    let last = first.saturating_add(shown).min(count);
    format!("{}-{last}/{count}", first.saturating_add(1).min(count))
}

/// The drawer of a list node; with the slots `count` and `offset` it starts with the scroll position line.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw_list_node(node: &Node) -> Result<Div, SceneRefusal> {
    let list = draw_list();
    let (Some(count), Some(offset)) = (number_of(node, "count"), number_of(node, "offset")) else {
        return Ok(list);
    };
    let line = scroll_text(count, offset, node.children.len());
    Ok(list.child(div().class("fs-list-scroll").child(text(&line))))
}

/// The drawer of an item node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw_item_node(node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_values(&values(node)))
}
