//! Tests: the engine draws the block `select` from a scene node; an option is named by its node id and the list is drawn only while open.

mod common;

use common::{FakeRaster, checked, flag, node, scene, text};
use fs_core_engine_contract::{DrawTarget, EngineDraw, Node, SlotName, SlotValue};
use fs_engine_blinc::BlincEngine;
use fs_engine_blinc::blocks_parts::select_values;

fn option(id: u64, label: &str, chosen: bool) -> Node {
    let (n, v) = text("label", label);
    let (cn, cv) = flag("chosen", chosen);
    node(id, "text").with_slot(n, v).with_slot(cn, cv)
}

fn select_node(open: bool) -> Node {
    let (open_name, open_value) = flag("open", open);
    node(1, "select")
        .with_slot(
            SlotName::parse("options").expect("slot"),
            SlotValue::List(vec![option(5, "Red", false), option(6, "Green", true)]),
        )
        .with_slot(open_name, open_value)
}

#[test]
fn the_values_of_a_select_node_name_options_by_their_node_ids() {
    let s = select_values(&select_node(true));
    let keys: Vec<&str> = s.options.iter().map(|o| o.key.as_str()).collect();
    assert_eq!(keys, ["5", "6"]);
    assert_eq!(s.shown(), ["Green"]);
    assert!(s.open && !s.multiple);
}

#[test]
fn a_select_node_is_drawn_to_a_frame_open_and_closed() {
    let engine = BlincEngine::new(FakeRaster);
    for open in [false, true] {
        let frame = engine
            .draw(DrawTarget(1), checked(&scene(select_node(open))))
            .expect("a frame");
        assert_eq!((frame.width, frame.height), (320, 200));
    }
}

#[test]
fn a_select_node_without_slots_is_an_empty_closed_select() {
    let s = select_values(&node(1, "select"));
    assert!(s.options.is_empty() && !s.open);
}
