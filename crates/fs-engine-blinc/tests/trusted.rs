//! Tests: the trusted layer is drawn last by built-in drawers, and never dropped: every surface of the layer is an element, and with a
//! graphics adapter the frame differs when the AI mark is present.

mod common;

use common::{checked, node};
use fs_core_engine_contract::{
    AiMark, DisplayText, DrawTarget, EngineDraw, FrameFace, Geometry, IconName, LookName,
    PromptFace, PromptKind, Scene, TrustedLayer,
};
use fs_engine_blinc::{BlincEngine, BlincRaster};

fn layer(ai: AiMark, prompt: bool) -> TrustedLayer {
    let frame = FrameFace {
        program: DisplayText::new("Tasks").expect("text"),
        icon: IconName::parse("tasks").expect("icon"),
        geometry: Geometry::new(0, 0, 320, 24).expect("frame"),
    };
    let prompt = prompt.then(|| PromptFace {
        kind: PromptKind::Door,
        title: DisplayText::new("Allow this?").expect("text"),
        geometry: Geometry::new(40, 60, 240, 80).expect("prompt"),
    });
    TrustedLayer::new(
        frame,
        ai,
        Geometry::new(0, 24, 320, 8).expect("zone"),
        prompt,
    )
}

#[test]
fn every_surface_of_the_layer_is_an_element_and_the_empty_layer_has_none() {
    use fs_engine_blinc::blocks_parts::trusted_surfaces;
    assert!(trusted_surfaces(&TrustedLayer::empty()).is_empty());
    assert_eq!(trusted_surfaces(&layer(AiMark::Absent, false)).len(), 2);
    let with_prompt = trusted_surfaces(&layer(AiMark::Present, true));
    assert_eq!(with_prompt.len(), 3);
    assert!(
        with_prompt
            .last()
            .is_some_and(|prompt| prompt.classes().iter().any(|c| &**c == "fs-trusted-prompt")),
        "the prompt is drawn last, above everything"
    );
}

#[test]
fn the_ai_mark_changes_the_pixels_of_the_frame() {
    if !BlincRaster::available() {
        eprintln!("NOT RUN: no graphics adapter, the AI mark picture row did not run here");
        assert!(
            std::env::var_os("FS_REQUIRE_GRAPHICS").is_none()
                && std::env::var_os("TEST_REQUIRE_GRAPHICS").is_none(),
            "FS_REQUIRE_GRAPHICS or TEST_REQUIRE_GRAPHICS is set but there is no graphics adapter"
        );
        return;
    }
    let engine = BlincEngine::new(BlincRaster);
    let draw = |ai| {
        let scene = Scene::new(
            LookName::parse("default").expect("look"),
            node(1, "empty-state"),
            layer(ai, false),
        );
        engine
            .draw(DrawTarget(1), checked(&scene))
            .expect("a frame")
            .bytes
    };
    assert_ne!(draw(AiMark::Present), draw(AiMark::Absent));
}
