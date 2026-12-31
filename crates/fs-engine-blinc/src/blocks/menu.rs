//! The drawers of the blocks `menu-bar` and `menu-entry`: the menu of a program window, drawn in the program's own area.
//!
//! Pattern: Adapter – the bar is a strip whose children (the entries) stand side by side; an entry shows its `label` on the left and its
//! `shortcut` on the right (dimmed), and the lines below it are its children, drawn under it by the engine. A separator (slot `separator`
//! true) is a rule and shows no label. A `Disabled` node gets a class (the look dims it and strikes the label through, a cue that does not depend on colour). The drawers read only displayed values; nothing here is a command or builds a route.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_engine::{Node, SceneRefusal, StateFlag};

use super::read::{flag_of, text_of};

/// The parts the bar drawer sets as classes.
pub const BAR_PARTS_USED: [&str; 1] = ["root"];

/// The parts the entry drawer sets as classes.
pub const ENTRY_PARTS_USED: [&str; 4] = ["root", "row", "label", "shortcut"];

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
    /// The state the line shows as a mark in words, never by colour alone.
    pub mark: Mark,
    /// Is the check one that cannot be taken away (the last column that is shown)? It is dimmed but not struck through.
    pub locked: bool,
}

/// What kind of line it is and its state: a plain line, the chosen line of a choice, or a check line (a press keeps the menu open, so several
/// are switched in one go).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// A plain line: no mark.
    Plain,
    /// The chosen line of a choice.
    Chosen,
    /// A check line that is checked.
    Checked,
    /// A check line that is not checked.
    Unchecked,
}

/// The mark of a checked and an unchecked check line, and of the chosen line of a choice.
pub const MARK_CHECKED: &str = "[x]";
/// The mark of an unchecked check line.
pub const MARK_UNCHECKED: &str = "[ ]";
/// The mark of the chosen line of a choice.
pub const MARK_CHOSEN: &str = "(x)";

/// The values the node carries; a missing slot is an empty, enabled line.
pub fn values(node: &Node) -> MenuEntry {
    MenuEntry {
        label: text_of(node, "label").unwrap_or_default(),
        shortcut: text_of(node, "shortcut"),
        separator: flag_of(node, "separator"),
        disabled: node.state.has(StateFlag::Disabled),
        mark: match (
            flag_of(node, "stays-open"),
            node.state.has(StateFlag::Selected),
        ) {
            (true, true) => Mark::Checked,
            (true, false) => Mark::Unchecked,
            (false, true) => Mark::Chosen,
            (false, false) => Mark::Plain,
        },
        locked: flag_of(node, "locked"),
    }
}

/// The mark a line shows in words: a box for a check line, a dot for the chosen line of a choice, none for a plain line.
pub fn mark_of(view: &MenuEntry) -> Option<&'static str> {
    match view.mark {
        Mark::Checked => Some(MARK_CHECKED),
        Mark::Unchecked => Some(MARK_UNCHECKED),
        Mark::Chosen => Some(MARK_CHOSEN),
        Mark::Plain => None,
    }
}

/// The element of the menu bar (the entries are its children).
pub fn draw_bar() -> Div {
    div().class("fs-menu-bar").flex_row()
}

/// The shortcut as the person reads it: the compositor sends ONE notation, in which `Primary` is the main modifier of the platform
/// (Control on Linux and Windows, Command on Apple systems).
#[must_use]
pub fn shortcut_text(notation: &str, apple: bool) -> String {
    let main = if apple { "Cmd" } else { "Ctrl" };
    notation
        .split('+')
        .map(|part| if part == "Primary" { main } else { part })
        .collect::<Vec<_>>()
        .join("+")
}

/// The element of one menu entry (the lines below it are added as children by the engine).
pub fn draw_values(view: &MenuEntry) -> Div {
    let mut root = div().class("fs-menu-entry");
    if view.disabled {
        root = root.class("fs-menu-entry-disabled");
    }
    if view.locked {
        root = root.class("fs-menu-entry-locked");
    }
    if view.separator {
        return root
            .class("fs-menu-entry-separator")
            .child(div().class("fs-menu-entry-rule").child(text(RULE)));
    }
    let mut row = div().class("fs-menu-entry-row").flex_row();
    if let Some(mark) = mark_of(view) {
        row = row.child(div().class("fs-menu-entry-mark").child(text(mark)));
    }
    row = row.child(div().class("fs-menu-entry-label").child(text(&view.label)));
    if let Some(shortcut) = &view.shortcut {
        row = row.child(
            div()
                .class("fs-menu-entry-shortcut")
                .opacity(SHORTCUT_OPACITY)
                .child(text(&shortcut_text(shortcut, cfg!(target_vendor = "apple")))),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(mark: Mark) -> MenuEntry {
        MenuEntry {
            label: "Name".to_string(),
            shortcut: None,
            separator: false,
            disabled: false,
            mark,
            locked: false,
        }
    }

    #[test]
    fn a_check_line_shows_a_box_a_chosen_line_a_dot_and_a_plain_line_no_mark() {
        assert_eq!(mark_of(&entry(Mark::Checked)), Some(MARK_CHECKED));
        assert_eq!(mark_of(&entry(Mark::Unchecked)), Some(MARK_UNCHECKED));
        assert_eq!(mark_of(&entry(Mark::Chosen)), Some(MARK_CHOSEN));
        assert_eq!(mark_of(&entry(Mark::Plain)), None);
    }

    #[test]
    fn the_primary_modifier_reads_as_the_main_key_of_the_platform() {
        assert_eq!(shortcut_text("Primary+Backspace", false), "Ctrl+Backspace");
        assert_eq!(shortcut_text("Primary+Q", true), "Cmd+Q");
        assert_eq!(shortcut_text("Shift+F5", false), "Shift+F5");
    }
}
