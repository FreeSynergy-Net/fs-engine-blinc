//! Tests: the engine draws the board of the Tasks case through its children, and a text run with its style.

mod common;

use common::{FakeRaster, checked, flag, node, scene, text};
use fs_core_engine_contract::{DrawTarget, EngineDraw, Node, SceneCode, SlotName, SlotValue};
use fs_engine_blinc::BlincEngine;

fn card(id: u64, title: &str, facts: &[&str], colour: i64) -> Node {
    let facts = facts
        .iter()
        .enumerate()
        .map(|(i, label)| {
            let (n, v) = text("label", label);
            node(id * 100 + i as u64, "text").with_slot(n, v)
        })
        .collect();
    let (title_name, title) = text("title", title);
    let (held_name, held) = flag("held", true);
    node(id, "board-card")
        .with_slot(title_name, title)
        .with_slot(
            SlotName::parse("facts").expect("slot"),
            SlotValue::List(facts),
        )
        .with_slot(
            SlotName::parse("colour").expect("slot"),
            SlotValue::Number(colour),
        )
        .with_slot(held_name, held)
}

#[test]
fn a_board_of_one_column_and_two_cards_is_drawn_through_its_children() {
    let engine = BlincEngine::new(FakeRaster);
    let (heading_name, heading) = text("heading", "To do");
    let column = node(2, "board-column")
        .with_slot(heading_name, heading)
        .with_child(card(3, "Write the plan", &["Ada", "tomorrow"], 2))
        .with_child(card(4, "Test the plan", &[], 9));
    let (notice_name, notice) = text("notice", "One card is locked");
    let board = node(1, "board")
        .with_slot(notice_name, notice)
        .with_child(column);
    let frame = engine
        .draw(DrawTarget(1), checked(&scene(board)))
        .expect("a frame");
    assert_eq!((frame.width, frame.height), (320, 200));
}

#[test]
fn a_text_run_with_a_style_the_block_does_not_have_is_refused() {
    let engine = BlincEngine::new(FakeRaster);
    let (text_name, text_value) = text("text", "Hello");
    let (style_name, style_value) = text("style", "shouting");
    let refused = engine
        .draw(
            DrawTarget(1),
            checked(&scene(
                node(1, "text")
                    .with_slot(text_name, text_value)
                    .with_slot(style_name, style_value),
            )),
        )
        .unwrap_err();
    assert_eq!(refused.code(), SceneCode::NameBad);
    let (known_text_name, known_text) = text("text", "Hello");
    let (known_name, known) = text("style", "mono");
    engine
        .draw(
            DrawTarget(1),
            checked(&scene(
                node(1, "text")
                    .with_slot(known_text_name, known_text)
                    .with_slot(known_name, known),
            )),
        )
        .expect("a known style draws");
}

#[test]
fn a_clock_window_is_one_text_run_and_a_new_time_gives_new_pixels() {
    use fs_core_engine_contract::Frame;
    use fs_engine_blinc::BlincRaster;
    if !BlincRaster::available() {
        eprintln!("NOT RUN: no graphics adapter, the clock picture row did not run here");
        assert!(
            std::env::var_os("FS_REQUIRE_GRAPHICS").is_none()
                && std::env::var_os("TEST_REQUIRE_GRAPHICS").is_none(),
            "FS_REQUIRE_GRAPHICS or TEST_REQUIRE_GRAPHICS is set but there is no graphics adapter"
        );
        return;
    }
    let engine = BlincEngine::new(BlincRaster);
    let frame_at = |time: &str| -> Frame {
        let (text_name, text_value) = text("text", time);
        let (style_name, style_value) = text("style", "mono");
        let clock = node(1, "text")
            .with_slot(text_name, text_value)
            .with_slot(style_name, style_value);
        engine
            .draw(DrawTarget(1), checked(&scene(clock)))
            .expect("a frame")
    };
    assert_ne!(frame_at("12:34:56").bytes, frame_at("12:34:57").bytes);
    assert_eq!(frame_at("12:34:56").bytes, frame_at("12:34:56").bytes);
}
