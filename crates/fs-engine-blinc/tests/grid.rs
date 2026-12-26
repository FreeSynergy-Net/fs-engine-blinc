//! Tests: the engine draws the block `grid` from a scene node; a row is named by its node id, never by a record.

mod common;

use common::{FakeRaster, checked, flag, node, scene, text};
use fs_core_engine_contract::{DrawTarget, EngineDraw, Node, SlotName, SlotValue};
use fs_engine_blinc::BlincEngine;
use fs_engine_blinc::blocks_parts::grid_values;

fn labels(base: u64, words: &[&str]) -> SlotValue {
    SlotValue::List(
        words
            .iter()
            .enumerate()
            .map(|(i, w)| {
                let (n, v) = text("label", w);
                node(base + i as u64, "text").with_slot(n, v)
            })
            .collect(),
    )
}

fn grid_node() -> Node {
    let (current_name, current) = flag("current", true);
    let first = node(7, "text")
        .with_slot(
            SlotName::parse("cells").expect("slot"),
            labels(70, &["fs-a", "0.1.0"]),
        )
        .with_slot(current_name, current);
    let second = node(8, "text").with_slot(
        SlotName::parse("cells").expect("slot"),
        labels(80, &["fs-b"]),
    );
    node(1, "grid")
        .with_slot(
            SlotName::parse("columns").expect("slot"),
            labels(100, &["Name", "Version"]),
        )
        .with_slot(
            SlotName::parse("rows").expect("slot"),
            SlotValue::List(vec![first, second]),
        )
}

#[test]
fn the_values_of_a_grid_node_name_rows_by_their_node_ids() {
    let g = grid_values(&grid_node());
    assert_eq!(g.keys(), ["7", "8"]);
    assert_eq!(g.cells(1), ["fs-b", ""]);
    assert!(g.rows[0].current && !g.rows[1].current);
}

#[test]
fn a_grid_node_is_drawn_to_a_frame() {
    let engine = BlincEngine::new(FakeRaster);
    let frame = engine
        .draw(DrawTarget(1), checked(&scene(grid_node())))
        .expect("a frame");
    assert_eq!((frame.width, frame.height), (320, 200));
}

#[test]
fn a_grid_node_without_slots_is_an_empty_grid() {
    let g = grid_values(&node(1, "grid"));
    assert_eq!((g.columns.len(), g.rows.len()), (0, 0));
}
