//! Tests: the engine draws the block `form-field` from a scene node; the marks of the states are text, the drawer uses only parts of
//! its block, and a node with no slot is an empty row.

mod common;

use common::{FakeRaster, checked, flag, node, scene, text};
use fs_core_component::form_field::{FieldChoice, FieldVariant};
use fs_core_component::{BlockName, Catalog};
use fs_core_engine_contract::{
    DrawTarget, EngineDraw, Node, NodeState, SlotName, SlotValue, StateFlag,
};
use fs_engine_blinc::BlincEngine;
use fs_engine_blinc::blocks_parts::{
    FIELD_CHECKED_MARK, FIELD_DISABLED_MARK, FIELD_FOCUS_MARK, FIELD_PLACEHOLDER_MARK,
    FIELD_PROBLEM_MARK, FIELD_REQUIRED_MARK, FIELD_UNCHECKED_MARK, draw_form_field,
    form_field_input, form_field_label, form_field_more_choices, form_field_note, form_field_tick,
    form_field_values,
};

fn choice(id: u64, label: &str, checked: bool) -> Node {
    let (n, v) = text("label", label);
    let (cn, cv) = flag("checked", checked);
    node(id, "text").with_slot(n, v).with_slot(cn, cv)
}

fn row() -> Node {
    let (l, lv) = text("label", "Name");
    let (v, vv) = text("value", "Ada");
    node(1, "form-field").with_slot(l, lv).with_slot(v, vv)
}

#[test]
fn a_disabled_row_and_a_display_row_give_no_event() {
    use fs_core_component::field_event::FieldGesture;
    let mut view = form_field_values(&row());
    assert!(view.event(FieldGesture::FocusIn).is_some());
    view.disabled = true;
    assert_eq!(view.event(FieldGesture::Typed("x".into())), None);
    view.disabled = false;
    view.variant = FieldVariant::Display;
    assert_eq!(view.event(FieldGesture::FocusIn), None);
}

#[test]
fn the_key_of_a_row_is_the_id_of_its_node() {
    assert_eq!(form_field_values(&row()).key, "1");
}

#[test]
fn the_values_of_a_row_come_from_its_slots_and_its_node_states() {
    let (r, rv) = flag("required", true);
    let (p, pv) = text("problem", "too short");
    let mut n = row().with_slot(r, rv).with_slot(p, pv);
    n.state = NodeState::default()
        .with(StateFlag::Disabled)
        .with(StateFlag::Focused);
    let view = form_field_values(&n);
    assert_eq!(view.label, "Name");
    assert_eq!(view.value, "Ada");
    assert!(view.required && view.disabled && view.focused && view.variant == FieldVariant::Input);
    assert_eq!(view.problem.as_deref(), Some("too short"));
    assert_eq!(view.states(), ["required", "invalid", "disabled", "focus"]);
}

#[test]
fn the_choices_are_named_by_their_node_ids() {
    let n = row().with_slot(
        SlotName::parse("choices").expect("slot"),
        SlotValue::List(vec![choice(7, "Red", false), choice(8, "Green", true)]),
    );
    let view = form_field_values(&n);
    let keys: Vec<&str> = view.choices.iter().map(|c| c.key.as_str()).collect();
    assert_eq!(keys, ["7", "8"]);
    assert_eq!(view.states(), ["checked"]);
}

#[test]
fn a_node_without_slots_is_an_empty_plain_row() {
    let view = form_field_values(&node(1, "form-field"));
    assert!(view.label.is_empty() && view.is_empty() && view.states().is_empty());
}

#[test]
fn a_state_has_a_mark_that_is_text_not_only_a_colour() {
    let mut view = form_field_values(&row());
    assert_eq!(form_field_label(&view), "Name");
    view.required = true;
    assert_eq!(
        form_field_label(&view),
        format!("Name {FIELD_REQUIRED_MARK}")
    );
    view.hint = Some("your name".into());
    assert_eq!(form_field_note(&view).as_deref(), Some("your name"));
    view.problem = Some("too short".into());
    assert_eq!(
        form_field_note(&view),
        Some(format!("{FIELD_PROBLEM_MARK} too short"))
    );
    assert_ne!(FIELD_CHECKED_MARK, FIELD_UNCHECKED_MARK);
    let ticked = FieldChoice {
        checked: true,
        ..FieldChoice::default()
    };
    assert_eq!(form_field_tick(&ticked), FIELD_CHECKED_MARK);
    assert_eq!(
        form_field_tick(&FieldChoice::default()),
        FIELD_UNCHECKED_MARK
    );
}

#[test]
fn the_classes_of_the_root_follow_the_states_and_the_variant() {
    let classes = |view: &fs_core_component::form_field::FormField| -> Vec<String> {
        draw_form_field(view, None)
            .classes()
            .iter()
            .map(ToString::to_string)
            .collect()
    };
    let mut view = form_field_values(&row());
    assert_eq!(classes(&view), ["fs-form-field"]);
    view.required = true;
    view.focused = true;
    assert_eq!(
        classes(&view),
        [
            "fs-form-field",
            "fs-form-field-required",
            "fs-form-field-focus"
        ]
    );
    view.variant = FieldVariant::Display;
    assert!(classes(&view).contains(&"fs-form-field-display".to_owned()));
}

#[test]
fn a_disabled_row_a_placeholder_and_cut_ticks_have_marks_that_are_text() {
    let mut view = form_field_values(&row());
    view.disabled = true;
    assert_eq!(
        form_field_label(&view),
        format!("Name {FIELD_DISABLED_MARK}")
    );
    view.value.clear();
    view.placeholder = Some("your name".into());
    assert_eq!(
        form_field_input(&view),
        Some(format!("{FIELD_PLACEHOLDER_MARK} your name"))
    );
    view.choices = (0..52)
        .map(|n| FieldChoice {
            key: n.to_string(),
            label: n.to_string(),
            checked: n >= 50,
        })
        .collect();
    assert_eq!(
        form_field_more_choices(&view, None),
        format!("+2 (2 {FIELD_CHECKED_MARK})")
    );
}

#[test]
fn the_focus_mark_is_a_caret_of_one_bar() {
    assert_eq!(FIELD_FOCUS_MARK, "|");
}

#[test]
fn the_drawer_uses_only_parts_of_its_block() {
    let catalog = Catalog::first_light();
    let block = catalog
        .get(&BlockName::parse("form-field").expect("name"))
        .expect("the block");
    for part in fs_engine_blinc::blocks_parts::FORM_FIELD {
        assert!(block.has_part(part), "{part} is no part of the block");
    }
}

#[test]
fn a_form_field_node_is_drawn_to_a_frame() {
    let engine = BlincEngine::new(FakeRaster);
    let frame = engine
        .draw(DrawTarget(1), checked(&scene(row())))
        .expect("a frame");
    assert_eq!((frame.width, frame.height), (320, 200));
}
