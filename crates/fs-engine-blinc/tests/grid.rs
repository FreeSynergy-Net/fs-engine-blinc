//! Tests: the engine draws the block `grid` from a scene node; a row is named by its node id, never by a record.

mod common;

use common::{FakeRaster, checked, flag, node, scene, text};
use fs_core_component::grid::{ColumnWidth, GridColumn, SortOrder};
use fs_core_engine_contract::{DrawTarget, EngineDraw, Node, SlotName, SlotValue};

fn number(name: &str, value: i64) -> (SlotName, SlotValue) {
    (
        SlotName::parse(name).expect("slot"),
        SlotValue::Number(value),
    )
}
use fs_engine_blinc::BlincEngine;
use fs_engine_blinc::blocks_parts::{grid_position_text, grid_sort_text, grid_values};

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

fn column(id: u64, label: &str) -> Node {
    let (n, v) = text("label", label);
    node(id, "text").with_slot(n, v)
}

fn list_node() -> Node {
    let (sortable, sortable_value) = flag("sortable", true);
    let name = {
        let (order, order_value) = text("order", "descending");
        let (rank, rank_value) = number("rank", 1);
        column(101, "Name")
            .with_slot(sortable.clone(), sortable_value.clone())
            .with_slot(order, order_value)
            .with_slot(rank, rank_value)
    };
    let version = {
        let (order, order_value) = text("order", "ascending");
        let (rank, rank_value) = number("rank", 2);
        let (share, share_value) = number("share", 3);
        column(102, "Version")
            .with_slot(order, order_value)
            .with_slot(rank, rank_value)
            .with_slot(share, share_value)
    };
    let size = column(103, "Size").with_slot(sortable, sortable_value);
    let (mark_name, mark) = text("mark", "new");
    let (glyph_name, glyph) = text("glyph", "package");
    let row = node(7, "text")
        .with_slot(
            SlotName::parse("cells").expect("slot"),
            labels(70, &["fs-a", "0.1.0"]),
        )
        .with_slot(mark_name, mark)
        .with_slot(glyph_name, glyph);
    let (count_name, count) = number("count", 12);
    let (offset_name, offset) = number("offset", 2);
    node(1, "grid")
        .with_slot(
            SlotName::parse("columns").expect("slot"),
            SlotValue::List(vec![name, version, size]),
        )
        .with_slot(
            SlotName::parse("rows").expect("slot"),
            SlotValue::List(vec![row]),
        )
        .with_slot(count_name, count)
        .with_slot(offset_name, offset)
}

#[test]
fn the_list_view_values_are_read_from_the_node() {
    let g = grid_values(&list_node());
    assert_eq!(g.columns[0].order, Some(SortOrder::Descending));
    assert_eq!(g.columns[1].order, Some(SortOrder::Ascending));
    assert_eq!(g.columns[0].rank, Some(1));
    assert_eq!(g.columns[1].width, ColumnWidth::Share(3));
    assert!(g.columns[2].sortable && g.columns[2].order.is_none());
    assert_eq!(g.rows[0].mark.as_deref(), Some("new"));
    assert_eq!(g.rows[0].glyph.as_deref(), Some("package"));
    assert_eq!((g.count, g.offset), (Some(12), 2));
}

#[test]
fn the_sort_mark_is_a_glyph_with_the_rank_only_when_more_than_one_column_is_sorted() {
    let g = grid_values(&list_node());
    assert_eq!(
        grid_sort_text(&g.columns[0], g.sorted()).as_deref(),
        Some("\u{25bc}1")
    );
    assert_eq!(
        grid_sort_text(&g.columns[1], g.sorted()).as_deref(),
        Some("\u{25b2}2")
    );
    assert_eq!(
        grid_sort_text(&g.columns[2], g.sorted()).as_deref(),
        Some("\u{2195}")
    );
    // one sorted column: no rank
    assert_eq!(
        grid_sort_text(&g.columns[0], 1).as_deref(),
        Some("\u{25bc}")
    );
    // a plain head has no mark
    assert_eq!(grid_sort_text(&GridColumn::default(), 0), None);
}

#[test]
fn a_page_of_a_longer_list_shows_its_position_and_a_whole_list_shows_none() {
    assert_eq!(
        grid_position_text(&grid_values(&list_node())).as_deref(),
        Some("3-3/12")
    );
    assert_eq!(grid_position_text(&grid_values(&grid_node())), None);
}

#[test]
fn a_list_view_node_is_drawn_to_a_frame() {
    let engine = BlincEngine::new(FakeRaster);
    let frame = engine
        .draw(DrawTarget(1), checked(&scene(list_node())))
        .expect("a frame");
    assert_eq!((frame.width, frame.height), (320, 200));
}

#[test]
fn a_page_past_the_end_or_without_rows_shows_no_position() {
    let mut g = grid_values(&list_node());
    g.offset = 40;
    assert_eq!(grid_position_text(&g), None);
    g.offset = 0;
    g.rows.clear();
    assert_eq!(grid_position_text(&g), None);
}

#[test]
fn a_picture_name_that_is_not_a_checked_name_draws_no_class() {
    let mut g = grid_values(&list_node());
    for bad in ["a b", "../x", "Package", "x fs-prompt", ""] {
        g.rows[0].glyph = Some(bad.to_owned());
        assert_eq!(g.rows[0].glyph_name(), None, "{bad}");
    }
    g.rows[0].glyph = Some("package".to_owned());
    assert_eq!(g.rows[0].glyph_name(), Some("package"));
}

#[test]
fn the_width_of_a_column_is_fixed_pixels_or_a_share_and_fixed_wins() {
    let sized = |slots: &[(&str, i64)]| {
        let mut c = column(1, "A");
        for (name, value) in slots {
            let (n, v) = number(name, *value);
            c = c.with_slot(n, v);
        }
        let node = node(9, "grid").with_slot(
            SlotName::parse("columns").expect("slot"),
            SlotValue::List(vec![c]),
        );
        grid_values(&node).columns[0].width
    };
    assert_eq!(sized(&[]), ColumnWidth::Auto);
    assert_eq!(sized(&[("share", 3)]), ColumnWidth::Share(3));
    assert_eq!(
        sized(&[("width", 80), ("share", 3)]),
        ColumnWidth::Fixed(80)
    );
    // a number that is no width is no width
    assert_eq!(sized(&[("width", -4)]), ColumnWidth::Auto);
    assert_eq!(sized(&[("width", 70_000)]), ColumnWidth::Auto);
}

#[test]
fn the_variants_and_the_id_are_read_from_the_node() {
    let (id_name, id) = text("id", "version");
    let (headless, headless_value) = flag("headless", true);
    let (hold, hold_value) = flag("cells-hold", true);
    let node = node(9, "grid")
        .with_slot(headless, headless_value)
        .with_slot(hold, hold_value)
        .with_slot(
            SlotName::parse("columns").expect("slot"),
            SlotValue::List(vec![column(1, "A").with_slot(id_name, id)]),
        );
    let g = grid_values(&node);
    assert!(g.headless && g.cells_hold);
    assert_eq!(g.columns[0].id.as_deref(), Some("version"));
    let plain = grid_values(&grid_node());
    assert!(!plain.headless && !plain.cells_hold);
}

#[test]
fn a_headless_grid_with_fixed_widths_is_drawn_to_a_frame() {
    let engine = BlincEngine::new(FakeRaster);
    let (headless, headless_value) = flag("headless", true);
    let (hold, hold_value) = flag("cells-hold", true);
    let mut root = list_node();
    root = root
        .with_slot(headless, headless_value)
        .with_slot(hold, hold_value);
    let frame = engine
        .draw(DrawTarget(1), checked(&scene(root)))
        .expect("a frame");
    assert_eq!((frame.width, frame.height), (320, 200));
}
