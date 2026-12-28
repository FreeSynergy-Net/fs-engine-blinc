//! The drawers of the blocks `menu-bar` and `menu-entry`: the menu of a program window, drawn in the program's own area.
//!
//! Pattern: Adapter – the bar is a strip whose children (the entries) stand side by side; an entry shows its `label` on the left and its
//! `shortcut` on the right (dimmed), and the lines below it are its children, drawn under it by the engine. A separator (slot `separator`
//! true) is a rule and shows no label. A `Disabled` node gets a class and a mark glyph, so it differs without a style sheet and for readers
//! who do not see colour. The drawers read only displayed values; nothing here is a command or builds a route.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_engine_contract::{Node, SceneRefusal, StateFlag};

use super::read::{flag_of, text_of};

/// The parts the bar drawer sets as classes.
pub const BAR_PARTS_USED: [&str; 1] = ["root"];

/// The parts the entry drawer sets as classes.
pub const ENTRY_PARTS_USED: [&str; 5] = ["root", "row", "label", "shortcut", "mark"];

/// The mark in front of a disabled entry.
pub const DISABLED_MARK: &str = "x";

/// The rule a separator draws.
pub const RULE: &str = "--------";

/// How dim the shortcut is drawn.
const SHORTCUT_OPACITY: f32 = 0.6;

/// What a menu entry shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuEntry {
    /// The words of the line; empty draws an empty label.
    pub label: String,
    /// The shortcut as written (for example `ctrl+o`), when the line has one.
    pub shortcut: Option<String>,
    /// Is the line a separator (a rule, no label)?
    pub separator: bool,
    /// Does the line's condition not hold?
    pub disabled: bool,
}

/// The values the node carries; a missing slot is an empty, enabled line.
pub fn values(node: &Node) -> MenuEntry {
    MenuEntry {
        label: text_of(node, "label").unwrap_or_default(),
        shortcut: text_of(node, "shortcut"),
        separator: flag_of(node, "separator"),
        disabled: node.state.has(StateFlag::Disabled),
    }
}

/// The element of the menu bar (the entries are its children).
pub fn draw_bar() -> Div {
    div().class("fs-menu-bar").flex_row()
}

/// The element of one menu entry (the lines below it are added as children by the engine).
pub fn draw_values(view: &MenuEntry) -> Div {
    let mut root = div().class("fs-menu-entry");
    if view.disabled {
        root = root.class("fs-menu-entry-disabled");
    }
    if view.separator {
        return root
            .class("fs-menu-entry-separator")
            .child(div().class("fs-menu-entry-rule").child(text(RULE)));
    }
    let mut row = div().class("fs-menu-entry-row").flex_row();
    if view.disabled {
        row = row.child(div().class("fs-menu-entry-mark").child(text(DISABLED_MARK)));
    }
    row = row.child(div().class("fs-menu-entry-label").child(text(&view.label)));
    if let Some(shortcut) = &view.shortcut {
        row = row.child(
            div()
                .class("fs-menu-entry-shortcut")
                .opacity(SHORTCUT_OPACITY)
                .child(text(shortcut)),
        );
    }
    root.child(row)
}

/// The drawer of a menu bar node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw_bar_node(_node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_bar())
}

/// The drawer of a menu entry node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw_entry_node(node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_values(&values(node)))
}
