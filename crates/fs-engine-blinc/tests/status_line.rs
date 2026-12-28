//! Tests: the engine draws the block `status-line` from a scene node; `problem` makes the line look different.

mod common;

use common::{FakeRaster, checked, flag, node, scene, text};
use fs_core_engine_contract::{DrawTarget, EngineDraw, Frame, Node};
use fs_engine_blinc::blocks_parts::status_line_values;
use fs_engine_blinc::{BlincEngine, BlincRaster};

fn line(words: &str, problem: bool) -> Node {
    let (text_name, text_value) = text("text", words);
    let (flag_name, flag_value) = flag("problem", problem);
    node(1, "status-line")
        .with_slot(text_name, text_value)
        .with_slot(flag_name, flag_value)
}

fn real_frame(root: Node) -> Option<Frame> {
    if !BlincRaster::available() {
        eprintln!("NOT RUN: no graphics adapter, the status line picture row did not run here");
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

#[test]
fn the_values_of_a_status_line_node_are_the_text_and_the_problem_flag() {
    let info = status_line_values(&line("Saved", false));
    assert_eq!(
        (info.text.as_str(), info.problem, info.kind()),
        ("Saved", false, "info")
    );
    let problem = status_line_values(&line("Disk full", true));
    assert_eq!(
        (problem.text.as_str(), problem.problem, problem.kind()),
        ("Disk full", true, "problem")
    );
}

#[test]
fn a_status_line_without_slots_is_an_empty_info_line() {
    let view = status_line_values(&node(1, "status-line"));
    assert!(view.text.is_empty() && !view.problem);
}

#[test]
fn a_status_line_is_drawn_to_a_frame_and_an_empty_text_does_not_panic() {
    let engine = BlincEngine::new(FakeRaster);
    for (words, problem) in [
        ("Saved", false),
        ("Disk full", true),
        ("", false),
        ("", true),
    ] {
        let frame = engine
            .draw(DrawTarget(1), checked(&scene(line(words, problem))))
            .expect("a frame");
        assert_eq!((frame.width, frame.height), (320, 200));
    }
}

#[test]
fn a_problem_line_has_other_pixels_than_an_info_line() {
    let (Some(info), Some(problem)) = (
        real_frame(line("Disk full", false)),
        real_frame(line("Disk full", true)),
    ) else {
        return;
    };
    assert_ne!(info.bytes, problem.bytes);
}

#[test]
fn the_same_scene_gives_the_same_bytes_and_an_empty_text_draws_an_empty_line() {
    let Some(first) = real_frame(line("Saved", false)) else {
        return;
    };
    let again = real_frame(line("Saved", false)).expect("a frame");
    assert_eq!(first.bytes, again.bytes);
    let empty = real_frame(line("", false)).expect("an empty line is a frame");
    assert_ne!(first.bytes, empty.bytes);
}
