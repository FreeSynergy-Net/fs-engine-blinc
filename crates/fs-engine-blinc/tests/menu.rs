//! Tests: the engine draws the blocks `menu-bar` and `menu-entry` from scene nodes; a disabled line and a separator look different.

mod common;

use common::{FakeRaster, checked, flag, node, scene, text};
use fs_core_engine_contract::{DrawTarget, EngineDraw, Frame, Node, NodeState, StateFlag};
use fs_engine_blinc::blocks_parts::menu_entry_values;
use fs_engine_blinc::{BlincEngine, BlincRaster};

fn entry(id: u64, label: &str, shortcut: Option<&str>) -> Node {
    let (name, value) = text("label", label);
    let mut line = node(id, "menu-entry").with_slot(name, value);
    if let Some(keys) = shortcut {
        let (name, value) = text("shortcut", keys);
        line = line.with_slot(name, value);
    }
    line
}

fn bar(entries: Vec<Node>) -> Node {
    let mut root = node(1, "menu-bar");
    for line in entries {
        root = root.with_child(line);
    }
    root
}

fn real_frame(root: Node) -> Option<Frame> {
    if !BlincRaster::available() {
        eprintln!("NOT RUN: no graphics adapter, the menu picture row did not run here");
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
fn the_values_of_an_entry_are_label_shortcut_separator_and_disabled() {
    let line = entry(2, "Open", Some("ctrl+o")).with_state(disabled());
    let view = menu_entry_values(&line);
    assert_eq!(
        (view.label.as_str(), view.shortcut.as_deref()),
        ("Open", Some("ctrl+o"))
    );
    assert!(view.disabled && !view.separator);
    let (name, value) = flag("separator", true);
    assert!(menu_entry_values(&node(3, "menu-entry").with_slot(name, value)).separator);
}

#[test]
fn an_entry_without_slots_is_an_empty_enabled_line() {
    let view = menu_entry_values(&node(2, "menu-entry"));
    assert!(view.label.is_empty() && view.shortcut.is_none() && !view.separator && !view.disabled);
}

#[test]
fn a_menu_with_children_is_drawn_to_a_frame_and_an_empty_label_does_not_panic() {
    let engine = BlincEngine::new(FakeRaster);
    let (sep_name, sep_value) = flag("separator", true);
    let file = entry(2, "File", None)
        .with_child(entry(3, "Open", Some("ctrl+o")))
        .with_child(node(4, "menu-entry").with_slot(sep_name, sep_value))
        .with_child(entry(5, "", None).with_state(disabled()));
    let root = bar(vec![file, entry(6, "Edit", None)]);
    let frame = engine
        .draw(DrawTarget(1), checked(&scene(root)))
        .expect("a frame");
    assert_eq!((frame.width, frame.height), (320, 200));
}

#[test]
fn a_disabled_entry_has_other_pixels_than_an_enabled_one() {
    let (Some(on), Some(off)) = (
        real_frame(bar(vec![entry(2, "Open", Some("ctrl+o"))])),
        real_frame(bar(vec![
            entry(2, "Open", Some("ctrl+o")).with_state(disabled()),
        ])),
    ) else {
        return;
    };
    assert_ne!(on.bytes, off.bytes);
}

#[test]
fn a_separator_draws_a_rule_and_no_label() {
    let (name, value) = flag("separator", true);
    let (label_name, label_value) = text("label", "Hidden words");
    let plain = bar(vec![entry(2, "", None)]);
    let rule = bar(vec![
        node(2, "menu-entry")
            .with_slot(name, value)
            .with_slot(label_name, label_value),
    ]);
    let (Some(plain), Some(rule_frame)) = (real_frame(plain), real_frame(rule.clone())) else {
        return;
    };
    assert_ne!(plain.bytes, rule_frame.bytes);
    // the label of a separator is not drawn: the same rule without any label slot gives the same bytes
    let (name, value) = flag("separator", true);
    let bare =
        real_frame(bar(vec![node(2, "menu-entry").with_slot(name, value)])).expect("a frame");
    assert_eq!(rule_frame.bytes, bare.bytes);
}

#[test]
fn the_same_scene_gives_the_same_bytes_and_a_shortcut_changes_them() {
    let Some(first) = real_frame(bar(vec![entry(2, "Open", Some("ctrl+o"))])) else {
        return;
    };
    let again = real_frame(bar(vec![entry(2, "Open", Some("ctrl+o"))])).expect("a frame");
    assert_eq!(first.bytes, again.bytes);
    let without = real_frame(bar(vec![entry(2, "Open", None)])).expect("a frame");
    assert_ne!(first.bytes, without.bytes);
}
