//! The drawer of the block `empty-state`: what a list or page shows when there is nothing.
//!
//! Pattern: Adapter – the parts are the ones the block names (`root`, `icon`, `title`, `text`, `action`); the first action is the main one.
//! The node carries `title` and `text` (displayed text), `icon` (a picture name) and `activate` (a list of nodes, each with the displayed
//! text slot `label`).

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_component::empty_state::{EmptyState, MOST_ACTIONS};
use fs_core_engine_contract::{Node, SceneRefusal, SlotValue};

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 5] = ["root", "icon", "title", "text", "action"];

fn text_of(node: &Node, slot: &str) -> Option<String> {
    node.slots
        .iter()
        .find(|s| s.name.as_str() == slot)
        .and_then(|s| match &s.value {
            SlotValue::Text(t) => Some(t.as_str().to_owned()),
            _ => None,
        })
}

/// The values the node carries.
pub fn values(node: &Node) -> EmptyState {
    let icon = node
        .slots
        .iter()
        .find(|s| s.name.as_str() == "icon")
        .and_then(|s| match &s.value {
            SlotValue::Picture(p) => Some(p.as_str().to_owned()),
            _ => None,
        });
    let actions = node
        .slots
        .iter()
        .find(|s| s.name.as_str() == "activate")
        .map(|s| match &s.value {
            SlotValue::List(items) => items.iter().filter_map(|i| text_of(i, "label")).collect(),
            _ => Vec::new(),
        })
        .unwrap_or_default();
    EmptyState {
        icon,
        title: text_of(node, "title").unwrap_or_default(),
        text: text_of(node, "text"),
        actions,
    }
}

/// The element of the empty state.
pub fn draw_values(view: &EmptyState) -> Div {
    let mut root = div().class("fs-empty-state");
    if let Some(icon) = &view.icon {
        root = root.child(div().class("fs-empty-state-icon").attr("data-icon", icon));
    }
    root = root.child(div().class("fs-empty-state-title").child(text(&view.title)));
    if let Some(body) = &view.text {
        root = root.child(div().class("fs-empty-state-text").child(text(body)));
    }
    for label in view.actions.iter().take(MOST_ACTIONS) {
        root = root.child(div().class("fs-empty-state-action").child(text(label)));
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
