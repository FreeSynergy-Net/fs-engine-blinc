//! The drawer of the block `select`: a button that shows the chosen options and opens the list of all of them.
//!
//! Pattern: Adapter – the parts are the ones the block names (`root`, `trigger`, `value`, `listbox`, `option`, `label`, `mark`). The node
//! carries `options` (a list of nodes, each with the displayed text slot `label` and the flag `chosen`) and the flags `multiple` and `open`.
//! The key of an option is the id of its node, never a record id. The list is drawn only while the node says `open`.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_compositor_component::select::{Select, SelectOption};
use fs_core_engine::{Node, SceneRefusal};

use super::read::{flag_of, list_of, text_of};

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 7] = [
    "root", "trigger", "value", "listbox", "option", "label", "mark",
];

/// The values the node carries.
pub fn values(node: &Node) -> Select {
    Select {
        options: list_of(node, "options")
            .iter()
            .map(|o| SelectOption {
                key: o.id.value().to_string(),
                label: text_of(o, "label").unwrap_or_default(),
                chosen: flag_of(o, "chosen"),
            })
            .collect(),
        multiple: flag_of(node, "multiple"),
        open: flag_of(node, "open"),
    }
}

/// The element of the select: the trigger with the chosen labels, and the list while it is open.
pub fn draw_values(view: &Select) -> Div {
    let mut root = div().class("fs-select");
    let mut trigger = div().class("fs-select-trigger");
    for label in view.shown() {
        trigger = trigger.child(div().class("fs-select-value").child(text(label)));
    }
    root = root.child(trigger);
    if view.open {
        let mut list = div().class("fs-select-listbox");
        for option in view.listed() {
            let mut item = div().class("fs-select-option");
            if option.chosen {
                item = item
                    .class("fs-select-option-selected")
                    .child(div().class("fs-select-mark"));
            }
            list =
                list.child(item.child(div().class("fs-select-label").child(text(&option.label))));
        }
        root = root.child(list);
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
