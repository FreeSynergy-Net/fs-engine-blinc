//! Tests of the values of a tile: what the node carries is what the tile shows, and a missing slot is an empty tile.
//!
//! Pattern: Table of cases – each test builds one node and reads its values.

use super::values;
use fs_core_engine_contract::{
    BlockName, DisplayText, Geometry, Node, NodeId, NodeState, PictureName, SlotName, SlotValue,
    StateFlag,
};

fn node() -> Node {
    Node::new(
        NodeId::new(1),
        BlockName::parse("tile").expect("block"),
        Geometry::new(0, 0, 160, 160).expect("geometry"),
    )
}

fn slot(name: &str) -> SlotName {
    SlotName::parse(name).expect("slot name")
}

fn words(text: &str) -> SlotValue {
    SlotValue::Text(DisplayText::new(text).expect("text"))
}

#[test]
fn a_tile_without_slots_is_an_empty_tile() {
    let tile = values(&node());
    assert_eq!(tile.face, None);
    assert_eq!(tile.title, "");
    assert_eq!(tile.facts.len(), 0);
    assert!(!tile.selected);
}

#[test]
fn the_face_is_a_picture_name_and_the_title_is_text() {
    let one = node()
        .with_slot(
            slot("face"),
            SlotValue::Picture(PictureName::parse("shot-1").expect("name")),
        )
        .with_slot(slot("title"), words("Window 1"))
        .with_slot(slot("number"), words("1"));
    let tile = values(&one);
    assert_eq!(tile.face.as_deref(), Some("shot-1"));
    assert_eq!(tile.title, "Window 1");
    assert_eq!(tile.number.as_deref(), Some("1"));
}

#[test]
fn a_face_that_is_text_is_no_picture() {
    let one = node().with_slot(slot("face"), words("shot-1"));
    assert_eq!(values(&one).face, None);
}

#[test]
fn the_chosen_tile_is_selected() {
    let one = node().with_state(NodeState::default().with(StateFlag::Selected));
    assert!(values(&one).selected);
}
