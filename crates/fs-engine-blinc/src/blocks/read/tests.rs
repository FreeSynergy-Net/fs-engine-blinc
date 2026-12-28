//! Tests: a masked slot reads as the fixed dots, never as absent and never with the length of the secret.
//!
//! Pattern: Example-based test; mutant: a masked slot read as absent -> red.

use fs_core_engine_contract::{BlockName, Geometry, Node, NodeId, SlotName, SlotValue};

use super::{MASK, text_of};

#[test]
fn a_masked_slot_shows_the_fixed_dots_and_a_missing_slot_shows_nothing() {
    let node = Node::new(
        NodeId::new(1),
        BlockName::parse("text").expect("block"),
        Geometry::new(0, 0, 8, 8).expect("geometry"),
    )
    .with_slot(SlotName::parse("text").expect("slot"), SlotValue::Masked);
    assert_eq!(text_of(&node, "text").as_deref(), Some(MASK));
    assert_eq!(text_of(&node, "style"), None);
}
