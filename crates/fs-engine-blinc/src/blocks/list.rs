//! The drawers of the blocks `list` and `item`: the fallback of a menu bar and a menu entry, and the plain list of lines.
//!
//! Pattern: Adapter – a list is a column whose children (the items) stand one below the other; an item shows its `label` (and its
//! `shortcut`, dimmed, when the composer wrote one). A `Disabled` item gets a class (the look dims it and strikes the label through, a cue that does not depend on colour); a `Selected` item gets a class and the mark `>`. A list that carries the slots `count` and
//! `offset` draws the scroll bar of the drawers (a track with a thumb). The drawers read only displayed values; nothing here is a command or builds a route.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_engine::{Node, SceneRefusal, StateFlag};

use super::read::{number_of, text_of};
use super::scrollbar;

/// The parts the list drawer sets as classes.
pub const LIST_PARTS_USED: [&str; 2] = ["root", "scroll"];

/// The parts the item drawer sets as classes.
pub const ITEM_PARTS_USED: [&str; 4] = ["root", "label", "shortcut", "mark"];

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
        root = root.class("fs-item-disabled");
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

/// The drawer of a list node; with the slots `count` and `offset` it carries the scroll bar (the one helper of `scrollbar.rs`), like the grid.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw_list_node(node: &Node) -> Result<Div, SceneRefusal> {
    let list = draw_list();
    let (Some(count), Some(offset)) = (number_of(node, "count"), number_of(node, "offset")) else {
        return Ok(list);
    };
    #[allow(clippy::cast_precision_loss)]
    let height = node.geometry.height() as f32;
    Ok(
        match scrollbar::vertical(
            count,
            offset,
            node.children.len(),
            0.0,
            height,
            scrollbar::Parts {
                bar: "fs-list-scrollbar",
                thumb: "fs-list-thumb",
            },
        ) {
            Some(bar) => list.child(bar),
            None => list,
        },
    )
}

/// The drawer of an item node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw_item_node(node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_values(&values(node)))
}
