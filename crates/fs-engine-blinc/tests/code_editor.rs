//! Tests: the engine draws the block `code-editor` from a scene node; the marks of problems are words with a glyph (never colour only), the
//! drawer uses only parts of its block, and the live state of an editor is kept per target and node and dropped when the node is gone.

mod common;

use std::collections::HashSet;

use common::{FakeRaster, checked, flag, node, scene, text};
use fs_core_component::code_editor::Severity;
use fs_core_component::{BlockName, Catalog};
use fs_core_engine_contract::{
    DrawTarget, EngineDraw, Node, NodeState, SlotName, SlotValue, StateFlag,
};
use fs_engine_blinc::BlincEngine;
use fs_engine_blinc::blocks_parts::{
    CODE_EDITOR, Editors, code_editor_glyph, code_editor_mark_lines, code_editor_values,
};

fn number(name: &str, value: i64) -> (SlotName, SlotValue) {
    (
        SlotName::parse(name).expect("slot"),
        SlotValue::Number(value),
    )
}

fn mark(id: u64, line: i64, severity: &str, words: &str) -> Node {
    let (sn, sv) = text("severity", severity);
    let (wn, wv) = text("words", words);
    let (ln, lv) = number("line", line);
    let (bn, bv) = number("start", 2);
    let (en, ev) = number("end", 4);
    node(id, "text")
        .with_slot(sn, sv)
        .with_slot(wn, wv)
        .with_slot(ln, lv)
        .with_slot(bn, bv)
        .with_slot(en, ev)
}

fn editor(id: u64, body: &str) -> Node {
    let (t, tv) = text("text", body);
    let (l, lv) = text("language", "rust");
    let (cl, clv) = number("cursor-line", 1);
    let (cc, ccv) = number("cursor-column", 3);
    let (n, nv) = flag("line-numbers", true);
    node(id, "code-editor")
        .with_slot(t, tv)
        .with_slot(l, lv)
        .with_slot(cl, clv)
        .with_slot(cc, ccv)
        .with_slot(n, nv)
        .with_slot(
            SlotName::parse("marks").expect("slot"),
            SlotValue::List(vec![
                mark(11, 1, "error", "no semicolon"),
                mark(12, 0, "warning", "unused"),
            ]),
        )
}

#[test]
fn the_values_come_from_the_slots_and_the_node_states() {
    let mut n = editor(1, "fn a() {}\nlet x = 1\n");
    n.state = NodeState::default().with(StateFlag::Focused);
    let view = code_editor_values(&n);
    assert_eq!(view.language, "rust");
    assert_eq!((view.cursor.line, view.cursor.column), (1, 3));
    assert!(view.line_numbers && view.focused && !view.disabled);
    assert_eq!(view.marks.len(), 2);
    assert_eq!(view.states(), ["invalid", "focus"]);
}

#[test]
fn a_mark_is_words_with_a_glyph_in_line_order() {
    let view = code_editor_values(&editor(1, "a\nb\n"));
    assert_eq!(
        code_editor_mark_lines(&view, None),
        ["? 1:2 unused", "! 2:2 no semicolon"]
    );
    let glyphs: HashSet<&str> = Severity::ALL.into_iter().map(code_editor_glyph).collect();
    assert_eq!(glyphs.len(), 4);
}

#[test]
fn a_mark_on_a_line_the_text_does_not_have_is_counted_not_hidden() {
    let view = code_editor_values(&editor(1, "one line"));
    let lines = code_editor_mark_lines(&view, None);
    assert_eq!(lines, ["? 1:3 unused", "+1"]);
}

#[test]
fn the_drawer_uses_only_parts_of_its_block() {
    let catalog = Catalog::first_light();
    let block = catalog
        .get(&BlockName::parse("code-editor").expect("name"))
        .expect("block");
    for part in CODE_EDITOR {
        assert!(block.has_part(part), "{part}");
    }
}

#[test]
fn the_live_state_is_kept_per_target_and_node_and_dropped_when_the_node_is_gone() {
    let editors = Editors::default();
    let target = DrawTarget(1);
    let other = DrawTarget(2);
    let a = editor(1, "a\nb\n");
    let b = editor(2, "c\nd\n");
    editors.element(target, &a).expect("element");
    editors.element(target, &a).expect("again");
    editors.element(target, &b).expect("element");
    editors.element(other, &a).expect("element");
    assert_eq!(editors.len(), 3);
    editors.keep_only(target, &HashSet::from([1]));
    assert_eq!(editors.len(), 2);
    editors.forget(other);
    assert_eq!(editors.len(), 1);
}

#[test]
fn the_engine_draws_a_scene_with_an_editor_twice() {
    let engine = BlincEngine::new(FakeRaster);
    let root = scene(node(1, "empty-state").with_child(editor(2, "fn a() {}\n")));
    let target = DrawTarget(1);
    engine.draw(target, checked(&root)).expect("first frame");
    engine.draw(target, checked(&root)).expect("second frame");
    engine.forget(target);
}

#[test]
fn a_severity_word_the_engine_does_not_know_is_shown_as_an_error() {
    let n = node(1, "code-editor")
        .with_slot(SlotName::parse("text").expect("slot"), text("text", "a").1)
        .with_slot(
            SlotName::parse("marks").expect("slot"),
            SlotValue::List(vec![mark(11, 0, "dreadful", "odd")]),
        );
    let view = code_editor_values(&n);
    assert_eq!(view.marks[0].severity, Severity::Error);
    assert_eq!(view.states(), ["invalid"]);
}

#[test]
fn a_selection_past_the_last_line_reaches_the_live_state_inside_the_text() {
    use fs_core_component::code_editor::Position;
    let editors = Editors::default();
    let mut view = code_editor_values(&editor(1, "ab\r\ncd"));
    view.selection_from = Some(Position {
        line: 50,
        column: 50,
    });
    view.cursor = Position { line: 0, column: 0 };
    let state = blinc_layout::prelude::code_editor_state("x");
    fs_engine_blinc::blocks_parts::code_editor_push(&state, &view);
    let data = state.lock().expect("state");
    assert_eq!(data.lines, ["ab", "cd"]);
    let from = data.selection_start.expect("a selection");
    assert_eq!((from.line, from.column), (1, 2));
    assert!(editors.is_empty());
}
