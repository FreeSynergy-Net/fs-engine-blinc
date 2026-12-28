//! Tests: a selected item and the scroll position of a list are drawn, not by colour alone.
//!
//! Pattern: Example-based rows over the engine with the fake raster and, where a graphics adapter exists, the real one.

mod common;

use common::{FakeRaster, checked, node, scene, text};
use fs_core_engine_contract::{
    DrawTarget, EngineDraw, Frame, Node, NodeState, SlotName, SlotValue, StateFlag,
};
use fs_engine_blinc::blocks_parts::{item_values, scroll_text};
use fs_engine_blinc::{BlincEngine, BlincRaster};

fn item(id: u64, label: &str) -> Node {
    let (name, value) = text("label", label);
    node(id, "item").with_slot(name, value)
}

fn selected() -> NodeState {
    NodeState::default().with(StateFlag::Selected)
}

fn number(name: &str, value: i64) -> (SlotName, SlotValue) {
    (
        SlotName::parse(name).expect("slot"),
        SlotValue::Number(value),
    )
}

fn list(items: Vec<Node>, window: Option<(i64, i64)>) -> Node {
    let mut root = node(1, "list");
    if let Some((count, offset)) = window {
        for (name, value) in [number("count", count), number("offset", offset)] {
            root = root.with_slot(name, value);
        }
    }
    items.into_iter().fold(root, Node::with_child)
}

fn real_frame(root: Node) -> Option<Frame> {
    if !BlincRaster::available() {
        eprintln!("NOT RUN: no graphics adapter, the list selection picture row did not run here");
        assert!(
            std::env::var_os("FS_REQUIRE_GRAPHICS").is_none()
                && std::env::var_os("TEST_REQUIRE_GRAPHICS").is_none(),
            "FS_REQUIRE_GRAPHICS or TEST_REQUIRE_GRAPHICS is set but there is no graphics adapter"
        );
        return None;
    }
    let engine = BlincEngine::new(BlincRaster);
    Some(
        engine
            .draw(DrawTarget(1), checked(&scene(root)))
            .expect("a frame"),
    )
}

fn three() -> Vec<Node> {
    vec![item(2, "One"), item(3, "Two"), item(4, "Three")]
}

#[test]
fn the_selected_flag_is_read() {
    assert!(item_values(&item(2, "A").with_state(selected())).selected);
    assert!(!item_values(&item(2, "A")).selected);
}

#[test]
fn the_scroll_text_names_the_shown_range_and_clamps() {
    assert_eq!(scroll_text(12, 2, 3), "3-5/12");
    assert_eq!(scroll_text(12, 11, 3), "12-12/12");
    assert_eq!(scroll_text(0, 0, 0), "0-0/0");
}

#[test]
fn a_list_with_a_window_is_drawn_to_a_frame() {
    let engine = BlincEngine::new(FakeRaster);
    let frame = engine
        .draw(DrawTarget(1), checked(&scene(list(three(), Some((12, 2))))))
        .expect("a frame");
    assert_eq!((frame.width, frame.height), (320, 200));
}

#[test]
fn a_selected_item_has_other_pixels_than_an_unselected_one() {
    let (Some(plain), Some(chosen)) = (
        real_frame(list(vec![item(2, "Open")], None)),
        real_frame(list(vec![item(2, "Open").with_state(selected())], None)),
    ) else {
        return;
    };
    assert_ne!(plain.bytes, chosen.bytes);
}

#[test]
fn the_scroll_indicator_changes_the_bytes_by_offset_and_is_stable() {
    let (Some(none), Some(top), Some(down)) = (
        real_frame(list(three(), None)),
        real_frame(list(three(), Some((12, 0)))),
        real_frame(list(three(), Some((12, 4)))),
    ) else {
        return;
    };
    assert_ne!(none.bytes, top.bytes);
    assert_ne!(top.bytes, down.bytes);
    let again = real_frame(list(three(), Some((12, 4)))).expect("a frame");
    assert_eq!(down.bytes, again.bytes);
}
