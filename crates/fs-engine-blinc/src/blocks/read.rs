//! Reading the slots of a scene node (displayed values only).
//!
//! Pattern: Value readers – small functions over the slots of one node; a missing or differently typed slot reads as absent.

use fs_core_engine_contract::{Node, SlotValue};

/// What a hidden value shows: always the same dots.
pub const MASK: &str = "••••••";

/// The displayed text of the slot `slot` of a node, when it has one; a masked slot shows [`MASK`].
pub fn text_of(node: &Node, slot: &str) -> Option<String> {
    slot_value(node, slot).and_then(|value| match value {
        SlotValue::Text(t) => Some(t.as_str().to_owned()),
        // a secret: dots of a fixed count, so the reader sees that a value is hidden and nothing of its length
        SlotValue::Masked => Some(MASK.to_owned()),
        _ => None,
    })
}

/// The picture NAME of the slot `slot`, when it carries a picture (a text of the same name is no picture; no bytes ever).
pub fn picture_of(node: &Node, slot: &str) -> Option<String> {
    match slot_value(node, slot) {
        Some(SlotValue::Picture(p)) => Some(p.as_str().to_owned()),
        _ => None,
    }
}

/// The yes or no of the slot `slot` of a node; a missing slot is no.
pub fn flag_of(node: &Node, slot: &str) -> bool {
    matches!(slot_value(node, slot), Some(SlotValue::Flag(true)))
}

/// The whole number of the slot `slot` of a node, when it has one.
pub fn number_of(node: &Node, slot: &str) -> Option<i64> {
    match slot_value(node, slot) {
        Some(SlotValue::Number(n)) => Some(*n),
        _ => None,
    }
}

/// The line that says how many entries a block does not draw: the displayed text the node carries (`more`) with `{n}` replaced by the count, else `+N`.
pub fn more_line(hidden: usize, more: Option<&str>) -> String {
    more.map_or_else(
        || format!("+{hidden}"),
        |text| text.replace("{n}", &hidden.to_string()),
    )
}

/// The items of the list slot `slot` of a node; a missing slot is an empty list.
pub fn list_of<'a>(node: &'a Node, slot: &str) -> &'a [Node] {
    match slot_value(node, slot) {
        Some(SlotValue::List(items)) => items,
        _ => &[],
    }
}

fn slot_value<'a>(node: &'a Node, slot: &str) -> Option<&'a SlotValue> {
    node.slots
        .iter()
        .find(|s| s.name.as_str() == slot)
        .map(|s| &s.value)
}

#[cfg(test)]
mod tests;
