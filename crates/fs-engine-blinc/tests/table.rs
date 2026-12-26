//! Tests: the engine draws the block `table` from a scene node, and the values it reads hold only displayed words.

mod common;

use common::{FakeRaster, checked, node, scene, text};
use fs_core_engine_contract::{DrawTarget, EngineDraw, Node, SlotName, SlotValue};
use fs_engine_blinc::BlincEngine;
use fs_engine_blinc::blocks_parts::table_values;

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

fn table_node() -> Node {
    let row = |id: u64, cells: &[&str]| {
        node(id, "text").with_slot(
            SlotName::parse("cells").expect("slot"),
            labels(id * 10, cells),
        )
    };
    let (caption_name, caption) = text("caption", "Packages");
    node(1, "table")
        .with_slot(caption_name, caption)
        .with_slot(
            SlotName::parse("columns").expect("slot"),
            labels(100, &["Name", "Version"]),
        )
        .with_slot(
            SlotName::parse("rows").expect("slot"),
            SlotValue::List(vec![row(2, &["fs-a", "0.1.0"]), row(3, &["fs-b"])]),
        )
}

#[test]
fn the_values_of_a_table_node_are_its_displayed_words() {
    let t = table_values(&table_node());
    assert_eq!(t.caption.as_deref(), Some("Packages"));
    assert_eq!(t.columns, ["Name", "Version"]);
    assert_eq!(t.cells(0), ["fs-a", "0.1.0"]);
    assert_eq!(t.cells(1), ["fs-b", ""]);
}

#[test]
fn a_table_node_is_drawn_to_a_frame() {
    let engine = BlincEngine::new(FakeRaster);
    let frame = engine
        .draw(DrawTarget(1), checked(&scene(table_node())))
        .expect("a frame");
    assert_eq!((frame.width, frame.height), (320, 200));
}

#[test]
fn a_table_node_without_slots_is_an_empty_table_not_a_refusal() {
    let t = table_values(&node(1, "table"));
    assert_eq!((t.caption, t.columns.len(), t.rows.len()), (None, 0, 0));
}
