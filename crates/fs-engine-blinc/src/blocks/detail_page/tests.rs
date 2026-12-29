//! Tests of the values of a detail page: the face is a picture name, a text of the same slot name is no picture.
//!
//! Pattern: Table of cases – each test builds one node and reads its values.

use super::values;
use fs_core_engine_contract::{
    BlockName, DisplayText, Geometry, Node, NodeId, PictureName, SlotName, SlotValue,
};

fn node() -> Node {
    Node::new(
        NodeId::new(1),
        BlockName::parse("detail-page").expect("block"),
        Geometry::new(0, 0, 320, 200).expect("geometry"),
    )
}

fn face() -> SlotName {
    SlotName::parse("face").expect("slot name")
}

#[test]
fn a_picture_face_is_its_name() {
    let page = node().with_slot(
        face(),
        SlotValue::Picture(PictureName::parse("shot-1").expect("name")),
    );
    assert_eq!(values(&page).face.as_deref(), Some("shot-1"));
}

#[test]
fn a_text_face_is_no_picture() {
    let page = node().with_slot(
        face(),
        SlotValue::Text(DisplayText::new("shot-1").expect("text")),
    );
    assert_eq!(values(&page).face, None);
}

#[test]
fn a_page_without_a_face_has_none() {
    assert_eq!(values(&node()).face, None);
}
