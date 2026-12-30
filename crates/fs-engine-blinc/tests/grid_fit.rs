//! Tests: the best fit width of a grid column is the width of its widest cell (and head), so nothing in it is cut.

mod common;

use common::{FakeRaster, checked, node, scene, text};
use fs_core_engine::{DrawTarget, EngineDraw, Node, NodeId, SlotName, SlotValue};
use fs_engine_blinc::BlincEngine;
use fs_engine_blinc::blocks_parts::grid_best_fit_width;

fn labelled(id: u64, label: &str) -> Node {
    let (name, value) = text("label", label);
    node(id, "text").with_slot(name, value)
}

fn grid(cells: &[&str]) -> Node {
    let rows: Vec<Node> = cells
        .iter()
        .enumerate()
        .map(|(at, cell)| {
            node(10 + at as u64, "text").with_slot(
                SlotName::parse("cells").expect("slot"),
                SlotValue::List(vec![labelled(100 + at as u64, cell)]),
            )
        })
        .collect();
    node(1, "grid")
        .with_slot(
            SlotName::parse("columns").expect("slot"),
            SlotValue::List(vec![labelled(2, "Name")]),
        )
        .with_slot(
            SlotName::parse("rows").expect("slot"),
            SlotValue::List(rows),
        )
}

#[test]
fn the_widest_cell_sets_the_width() {
    let short = grid_best_fit_width(&grid(&["Al"]), 0).expect("a column");
    let long = grid_best_fit_width(&grid(&["Al", "margaret@example.org"]), 0).expect("a column");
    assert!(long > short, "{long} should be wider than {short}");
}

#[test]
fn a_column_that_does_not_exist_has_no_width() {
    assert_eq!(grid_best_fit_width(&grid(&["Al"]), 3), None);
}

#[test]
fn the_engine_answers_the_fit_of_a_grid_it_drew_and_only_that() {
    let engine = BlincEngine::new(FakeRaster);
    let target = DrawTarget(1);
    assert_eq!(
        engine.fit_width(target, NodeId::new(1), 0),
        None,
        "nothing drawn yet"
    );
    engine
        .draw(
            target,
            checked(&scene(grid(&["Al", "margaret@example.org"]))),
        )
        .expect("a frame");
    let fit = engine
        .fit_width(target, NodeId::new(1), 0)
        .expect("a width");
    assert_eq!(
        Some(fit),
        grid_best_fit_width(&grid(&["Al", "margaret@example.org"]), 0)
    );
    assert_eq!(
        engine.fit_width(target, NodeId::new(1), 5),
        None,
        "no such column"
    );
    assert_eq!(
        engine.fit_width(target, NodeId::new(99), 0),
        None,
        "no such node"
    );
    assert_eq!(
        engine.fit_width(DrawTarget(2), NodeId::new(1), 0),
        None,
        "another target"
    );
    engine.forget(target);
    assert_eq!(
        engine.fit_width(target, NodeId::new(1), 0),
        None,
        "forgotten"
    );
}
