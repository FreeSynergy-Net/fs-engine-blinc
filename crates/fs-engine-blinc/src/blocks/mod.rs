//! The Blinc drawers of the blocks of `fs-core-component`, one module per block: scene node in, element out.
//!
//! Pattern: Adapter – block values in (the engine-free part lives in `fs-core-component`), Blinc element out.

use fs_core_engine_contract::{Node, SlotValue};

pub mod board;
pub mod empty_state;
pub mod text;

/// The displayed text of the slot `slot` of a node, when it has one.
pub(crate) fn text_of(node: &Node, slot: &str) -> Option<String> {
    slot_value(node, slot).and_then(|value| match value {
        SlotValue::Text(t) => Some(t.as_str().to_owned()),
        _ => None,
    })
}

/// The yes or no of the slot `slot` of a node; a missing slot is no.
pub(crate) fn flag_of(node: &Node, slot: &str) -> bool {
    matches!(slot_value(node, slot), Some(SlotValue::Flag(true)))
}

/// The whole number of the slot `slot` of a node, when it has one.
pub(crate) fn number_of(node: &Node, slot: &str) -> Option<i64> {
    match slot_value(node, slot) {
        Some(SlotValue::Number(n)) => Some(*n),
        _ => None,
    }
}

/// The items of the list slot `slot` of a node; a missing slot is an empty list.
pub(crate) fn list_of<'a>(node: &'a Node, slot: &str) -> &'a [Node] {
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
