//! The drawer of the block `checklist`: items to tick off; a tick that cannot be set is drawn disabled, with its reason under the label.
//!
//! Pattern: Adapter – the node carries `items` (a list of nodes, each with the displayed text slot `label`, the flags `done` and `disabled`
//! and the displayed text `reason`). The tick is drawn as a box with a mark when done; the state is carried by the classes and by the mark
//! (never by the colour alone).

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_component::checklist::{Checklist, ChecklistItem};
use fs_core_engine_contract::{Node, SceneRefusal};

use super::read::{flag_of, list_of, text_of};

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 6] = ["root", "item", "tick", "label", "reason", "more"];

/// The reason line of a disabled item that has no reason: the gap is seen, never hidden.
const NO_REASON: &str = "\u{2026}";

/// The mark of a done item and of an open one.
const DONE: &str = "\u{2713}";
const OPEN: &str = " ";

/// The values the node carries.
pub fn values(node: &Node) -> Checklist {
    Checklist {
        items: list_of(node, "items")
            .iter()
            .map(|item| ChecklistItem {
                label: text_of(item, "label").unwrap_or_default(),
                done: flag_of(item, "done"),
                disabled: flag_of(item, "disabled"),
                reason: text_of(item, "reason"),
            })
            .collect(),
    }
}

/// The element of the checklist.
pub fn draw_values(list: &Checklist, more: Option<&str>) -> Div {
    let mut root = div().class("fs-checklist").flex_col().p(3.0).gap(2.0);
    for item in list.shown() {
        let mut tick = div()
            .class("fs-checklist-tick")
            .w(18.0)
            .h(18.0)
            .items_center()
            .justify_center()
            .child(text(if item.done { DONE } else { OPEN }));
        let mut row = div()
            .class("fs-checklist-item")
            .flex_row()
            .gap(2.0)
            .items_start();
        if item.done {
            tick = tick.class("fs-checklist-tick-done");
            row = row.class("fs-checklist-item-done");
        }
        if item.disabled {
            tick = tick.class("fs-checklist-tick-disabled");
            row = row.class("fs-checklist-item-disabled");
        }
        let mut words = div()
            .class("fs-checklist-words")
            .flex_col()
            .gap(0.5)
            .child(div().class("fs-checklist-label").child(text(&item.label)));
        if item.disabled {
            let reason = item.reason.as_deref().unwrap_or(NO_REASON);
            words = words.child(div().class("fs-checklist-reason").child(text(reason)));
        }
        root = root.child(row.child(tick).child(words));
    }
    if list.hidden() > 0 {
        let line = more.map_or_else(|| format!("+{}", list.hidden()), str::to_owned);
        root = root.child(div().class("fs-checklist-more").child(text(line)));
    }
    root
}

/// The drawer of a scene node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw(node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_values(&values(node), text_of(node, "more").as_deref()))
}
