//! Tests: the engine draws the block `gantt` from a scene node, the values it reads are the displayed words and numbers, and the drawer sets
//! only parts of its block.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{FakeRaster, checked, node, scene, text};
use fs_core_compositor_component::gantt::LinkKind;
use fs_core_compositor_component::{BlockName, Catalog};
use fs_core_engine::{DrawTarget, EngineDraw, Node, SlotName, SlotValue};
use fs_engine_blinc::BlincEngine;
use fs_engine_blinc::blocks_parts::{GANTT, gantt_kept, gantt_values};

fn with(item: Node, name: &str, value: SlotValue) -> Node {
    item.with_slot(SlotName::parse(name).expect("slot"), value)
}

fn with_text(item: Node, name: &str, value: &str) -> Node {
    let (name, value) = text(name, value);
    item.with_slot(name, value)
}

fn row(id: u64, name: &str) -> Node {
    with_text(with_text(node(id, "text"), "id", name), "label", name)
}

fn bar(id: u64, name: &str, on: &str, start: i64, end: i64) -> Node {
    let item = with_text(with_text(node(id, "text"), "id", name), "row", on);
    let item = with_text(item, "label", name);
    with(
        with(item, "start", SlotValue::Number(start)),
        "end",
        SlotValue::Number(end),
    )
}

fn link(id: u64, from: &str, to: &str, kind: &str) -> Node {
    let item = with_text(with_text(node(id, "text"), "from", from), "to", to);
    with_text(item, "kind", kind)
}

fn chart_node() -> Node {
    let mut late = bar(12, "late", "b", 100, 200);
    late = with(late, "progress", SlotValue::Number(250));
    late = with(late, "critical", SlotValue::Flag(true));
    with(
        with(
            with(
                node(1, "gantt"),
                "rows",
                SlotValue::List(vec![row(2, "a"), row(3, "b")]),
            ),
            "bars",
            SlotValue::List(vec![bar(11, "first", "a", 0, 100), late]),
        ),
        "links",
        SlotValue::List(vec![
            link(21, "first", "late", "finish-to-start"),
            link(22, "first", "late", "sideways"),
        ]),
    )
}

#[test]
fn the_values_of_a_gantt_node_are_its_words_and_numbers() {
    let chart = gantt_values(&chart_node());
    assert_eq!(chart.rows.len(), 2);
    assert_eq!(chart.bars[1].row, "b");
    assert_eq!((chart.bars[1].start, chart.bars[1].end), (100, 200));
    assert_eq!(
        chart.bars[1].progress,
        Some(250),
        "a progress is never clamped: the check calls it faulty"
    );
    assert!(chart.bars[1].critical && !chart.bars[0].critical);
    assert_eq!(
        chart.links.len(),
        1,
        "a link of an unknown kind is left out"
    );
    assert_eq!(chart.links[0].kind, LinkKind::FinishToStart);
}

#[test]
fn a_gantt_node_is_drawn_to_a_frame() {
    let engine = BlincEngine::new(FakeRaster);
    let frame = engine
        .draw(DrawTarget(1), checked(&scene(chart_node())))
        .expect("a frame");
    assert_eq!((frame.width, frame.height), (320, 200));
}

#[test]
fn a_gantt_node_without_bars_is_drawn_with_its_notice() {
    let empty = with_text(node(1, "gantt"), "notice", "No task has a date yet");
    assert_eq!(gantt_values(&empty).bars.len(), 0);
    let engine = BlincEngine::new(FakeRaster);
    engine
        .draw(DrawTarget(1), checked(&scene(empty)))
        .expect("a frame");
}

#[test]
fn the_gantt_drawer_uses_only_parts_of_its_block() {
    let catalog = Catalog::first_light();
    let block = catalog
        .get(&BlockName::parse("gantt").expect("name"))
        .expect("the block");
    for part in GANTT {
        assert!(block.has_part(part), "{part} is no part of the block");
    }
}

#[test]
fn instants_at_the_ends_of_the_number_range_do_not_overflow() {
    let item = bar(11, "x", "a", i64::MIN, i64::MAX);
    let other = bar(12, "y", "a", i64::MAX, i64::MAX);
    let chart = with(
        with(node(1, "gantt"), "rows", SlotValue::List(vec![row(2, "a")])),
        "bars",
        SlotValue::List(vec![item, other]),
    );
    let engine = BlincEngine::new(FakeRaster);
    engine
        .draw(DrawTarget(1), checked(&scene(chart)))
        .expect("a frame");
}

#[test]
fn the_faulty_bars_and_links_are_left_out_and_counted_and_nothing_is_repaired() {
    let chart = gantt_values(&chart_node());
    let (kept, left_out) = gantt_kept(&chart);
    // `late` shows a progress of 250: left out, with the link that reaches it
    assert_eq!(kept.bars.len(), 1);
    assert_eq!((kept.bars[0].id.as_str(), left_out), ("first", 2));
    assert_eq!(kept.links, []);
    let good = bar(31, "ok", "a", 0, 10);
    let backwards = bar(32, "back", "a", 10, 0);
    let lost = bar(33, "lost", "nowhere", 0, 10);
    let again = bar(34, "ok", "a", 0, 5);
    let chart = gantt_values(&with(
        with(
            with(node(1, "gantt"), "rows", SlotValue::List(vec![row(2, "a")])),
            "bars",
            SlotValue::List(vec![good, backwards, lost, again]),
        ),
        "links",
        SlotValue::List(vec![
            link(41, "ok", "ok", "finish-to-start"),
            link(42, "ok", "back", "finish-to-start"),
        ]),
    ));
    let (kept, left_out) = gantt_kept(&chart);
    assert_eq!(kept.bars.len(), 1);
    assert_eq!(left_out, 3 + 2);
}
