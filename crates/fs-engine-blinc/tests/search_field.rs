//! Tests: the engine draws the block `search-field` from a scene node; the marks of the states are text, the drawer uses only parts of
//! its block, and a node with no slot is an empty plain field.

mod common;

use common::{FakeRaster, checked, flag, node, scene, text};
use fs_core_component::{BlockName, Catalog};
use fs_core_engine_contract::{DrawTarget, EngineDraw, NodeState, SlotName, SlotValue, StateFlag};
use fs_engine_blinc::BlincEngine;
use fs_engine_blinc::blocks_parts::{
    FIELD_DISABLED_MARK, FIELD_FOCUS_MARK, FIELD_PLACEHOLDER_MARK, SEARCH_BUSY_MARK,
    SEARCH_CLEAR_MARK, SEARCH_FIELD, SEARCH_ICON_MARK, draw_search_field, search_field_count,
    search_field_input, search_field_values,
};

fn hits(n: i64) -> (SlotName, SlotValue) {
    (SlotName::parse("hits").expect("slot"), SlotValue::Number(n))
}

fn field() -> fs_core_engine_contract::Node {
    let (q, qv) = text("query", "ada");
    node(1, "search-field").with_slot(q, qv)
}

#[test]
fn the_values_come_from_the_slots_and_the_node_states() {
    let (p, pv) = text("placeholder", "search");
    let (h, hv) = hits(3);
    let mut n = field().with_slot(p, pv).with_slot(h, hv);
    n.state = NodeState::default()
        .with(StateFlag::Disabled)
        .with(StateFlag::Focused)
        .with(StateFlag::Busy);
    let view = search_field_values(&n);
    assert_eq!(view.query, "ada");
    assert_eq!(view.placeholder.as_deref(), Some("search"));
    assert_eq!(view.hits, Some(3));
    assert!(view.busy && view.disabled && view.focused);
    assert_eq!(view.states(), ["focus", "filled", "busy", "disabled"]);
}

#[test]
fn a_node_without_slots_is_an_empty_plain_field() {
    let view = search_field_values(&node(1, "search-field"));
    assert!(view.is_empty() && view.states().is_empty() && view.hits.is_none());
}

#[test]
fn a_negative_number_of_hits_is_no_count() {
    let (h, hv) = hits(-1);
    let view = search_field_values(&field().with_slot(h, hv));
    assert_eq!(view.hits, None);
}

#[test]
fn the_count_part_shows_the_hits_or_a_busy_mark_that_is_text() {
    let (h, hv) = hits(12);
    let mut view = search_field_values(&field().with_slot(h, hv));
    assert_eq!(search_field_count(&view).as_deref(), Some("12"));
    view.busy = true;
    assert_eq!(search_field_count(&view).as_deref(), Some(SEARCH_BUSY_MARK));
    view.busy = false;
    view.query.clear();
    assert_eq!(search_field_count(&view), None);
}

#[test]
fn the_marks_have_one_meaning_each_and_the_focus_mark_is_the_one_of_form_field() {
    assert_eq!(FIELD_FOCUS_MARK, "|");
    assert_ne!(SEARCH_ICON_MARK, SEARCH_CLEAR_MARK);
    assert_ne!(SEARCH_BUSY_MARK, "");
}

#[test]
fn a_placeholder_has_its_mark_and_a_disabled_field_says_off_in_words() {
    let (p, pv) = text("placeholder", "search");
    let mut n = node(1, "search-field").with_slot(p, pv);
    let view = search_field_values(&n);
    assert_eq!(
        search_field_input(&view),
        [FIELD_PLACEHOLDER_MARK, "search"]
    );
    n.state = NodeState::default().with(StateFlag::Disabled);
    let off = search_field_values(&n);
    assert_eq!(
        search_field_input(&off),
        [FIELD_PLACEHOLDER_MARK, "search", FIELD_DISABLED_MARK]
    );
    let typed = search_field_values(&field());
    assert_eq!(search_field_input(&typed), ["ada"]);
    assert_eq!(
        search_field_input(&search_field_values(&node(2, "search-field"))),
        Vec::<String>::new()
    );
}

#[test]
fn the_classes_of_the_root_follow_the_states() {
    let classes = |view: &fs_core_component::search_field::SearchField| -> Vec<String> {
        draw_search_field(view)
            .classes()
            .iter()
            .map(ToString::to_string)
            .collect()
    };
    let mut view = search_field_values(&node(1, "search-field"));
    assert_eq!(classes(&view), ["fs-search-field"]);
    view.query = "ada".into();
    view.focused = true;
    assert_eq!(
        classes(&view),
        [
            "fs-search-field",
            "fs-search-field-focus",
            "fs-search-field-filled"
        ]
    );
}

#[test]
fn busy_has_one_source_the_state_flag_of_the_node_and_a_slot_named_busy_is_ignored() {
    let (b, bv) = flag("busy", true);
    let view = search_field_values(&field().with_slot(b, bv));
    assert!(!view.busy);
}

#[test]
fn the_drawer_uses_only_parts_of_its_block() {
    let catalog = Catalog::first_light();
    let block = catalog
        .get(&BlockName::parse("search-field").expect("name"))
        .expect("the block");
    for part in SEARCH_FIELD {
        assert!(block.has_part(part), "{part} is no part of the block");
    }
}

#[test]
fn a_search_field_node_is_drawn_to_a_frame() {
    let engine = BlincEngine::new(FakeRaster);
    let frame = engine
        .draw(DrawTarget(1), checked(&scene(field())))
        .expect("a frame");
    assert_eq!((frame.width, frame.height), (320, 200));
}
