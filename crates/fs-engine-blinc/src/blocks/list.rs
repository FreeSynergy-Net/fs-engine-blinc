//! The drawers of the blocks `list` and `item`: the fallback of a menu bar and a menu entry, and the plain list of lines.
//!
//! Pattern: Adapter – a list is a column whose children (the items) stand one below the other; an item shows its `label` (and its
//! `shortcut`, dimmed, when the composer wrote one). A `Disabled` item gets a class and a mark glyph, so it differs without a style sheet
//! and for readers who do not see colour. The drawers read only displayed values; nothing here is a command or builds a route.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_engine_contract::{Node, SceneRefusal, StateFlag};

use super::read::text_of;

/// The parts the list drawer sets as classes.
pub const LIST_PARTS_USED: [&str; 1] = ["root"];

/// The parts the item drawer sets as classes.
pub const ITEM_PARTS_USED: [&str; 4] = ["root", "label", "shortcut", "mark"];

/// The mark in front of a disabled item.
pub const DISABLED_MARK: &str = "x";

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
}

/// The values the node carries; a missing slot is an empty, enabled item.
pub fn values(node: &Node) -> Item {
    Item {
        label: text_of(node, "label").unwrap_or_default(),
        shortcut: text_of(node, "shortcut"),
        disabled: node.state.has(StateFlag::Disabled),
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

/// The drawer of a list node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw_list_node(_node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_list())
}

/// The drawer of an item node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw_item_node(node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_values(&values(node)))
}
