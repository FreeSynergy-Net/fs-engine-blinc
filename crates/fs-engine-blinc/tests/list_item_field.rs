//! Tests: the engine draws the blocks `list` and `item` (the fallback of the menu blocks) from scene nodes; a disabled item looks
//! different, the same scene gives the same bytes.
//!
//! Pattern: Example-based rows over the engine with the fake raster and, where a graphics adapter exists, the real one.

mod common;

use common::{FakeRaster, checked, node, scene, text};
use fs_core_engine_contract::{DrawTarget, EngineDraw, Frame, Node, NodeState, StateFlag};
use fs_engine_blinc::blocks_parts::item_values;
use fs_engine_blinc::{BlincEngine, BlincRaster};

fn item(id: u64, label: &str, shortcut: Option<&str>) -> Node {
    let (name, value) = text("label", label);
    let mut line = node(id, "item").with_slot(name, value);
    if let Some(keys) = shortcut {
        let (name, value) = text("shortcut", keys);
        line = line.with_slot(name, value);
    }
    line
}

fn list(items: Vec<Node>) -> Node {
    items.into_iter().fold(node(1, "list"), Node::with_child)
}

fn real_frame(root: Node) -> Option<Frame> {
    if !BlincRaster::available() {
        eprintln!("NOT RUN: no graphics adapter, the list picture row did not run here");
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

fn disabled() -> NodeState {
    NodeState::default().with(StateFlag::Disabled)
}

#[test]
fn the_values_of_an_item_are_label_shortcut_and_disabled() {
    let view = item_values(&item(2, "Open", Some("ctrl+o")).with_state(disabled()));
    assert_eq!(
        (view.label.as_str(), view.shortcut.as_deref(), view.disabled),
        ("Open", Some("ctrl+o"), true)
    );
    let bare = item_values(&node(2, "item"));
    assert!(bare.label.is_empty() && bare.shortcut.is_none() && !bare.disabled);
}

#[test]
fn a_list_with_items_is_drawn_to_a_frame_and_an_empty_label_does_not_panic() {
    let engine = BlincEngine::new(FakeRaster);
    let root = list(vec![
        item(2, "File", None),
        item(3, "", None).with_state(disabled()),
    ]);
    let frame = engine
        .draw(DrawTarget(1), checked(&scene(root)))
        .expect("a frame");
    assert_eq!((frame.width, frame.height), (320, 200));
}

#[test]
fn the_label_slot_is_drawn() {
    let (Some(one), Some(two), Some(none)) = (
        real_frame(list(vec![item(2, "Open", None)])),
        real_frame(list(vec![item(2, "Close", None)])),
        real_frame(list(vec![])),
    ) else {
        return;
    };
    assert_ne!(one.bytes, two.bytes);
    assert_ne!(one.bytes, none.bytes);
}

#[test]
fn a_disabled_item_has_other_pixels_than_an_enabled_one() {
    let (Some(on), Some(off)) = (
        real_frame(list(vec![item(2, "Open", Some("ctrl+o"))])),
        real_frame(list(vec![
            item(2, "Open", Some("ctrl+o")).with_state(disabled()),
        ])),
    ) else {
        return;
    };
    assert_ne!(on.bytes, off.bytes);
}

#[test]
fn the_same_scene_gives_the_same_bytes_and_a_shortcut_changes_them() {
    let Some(first) = real_frame(list(vec![item(2, "Open", Some("ctrl+o"))])) else {
        return;
    };
    let again = real_frame(list(vec![item(2, "Open", Some("ctrl+o"))])).expect("a frame");
    assert_eq!(first.bytes, again.bytes);
    let without = real_frame(list(vec![item(2, "Open", None)])).expect("a frame");
    assert_ne!(first.bytes, without.bytes);
}
