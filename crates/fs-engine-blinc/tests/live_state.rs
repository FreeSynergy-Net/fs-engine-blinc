//! Rows of what the engine keeps from the host (`set_text`, `set_cursor`): only for a target that was drawn and a node that is in its scene; anything
//! else is ignored (no refusal, no growth); a text for a node that left the scene is dropped; `forget` clears it all.
//!
//! Pattern: Example-based rows with a real engine and a fake raster.

use fs_core_engine::{
    BlockName, ConnectionAudience, Cursor, DrawTarget, EngineDraw, Geometry, LookName, Node,
    NodeId, Revision, Scene, SetText, TrustedLayer,
};
mod common;

use common::FakeRaster;
use fs_engine_blinc::BlincEngine;

fn text(body: &str) -> SetText {
    SetText {
        revision: Revision::first(),
        text: body.to_owned(),
        cursor: None,
    }
}

fn scene_with(ids: &[u64]) -> Scene {
    let mut root = Node::new(
        NodeId::new(1),
        BlockName::parse("text").unwrap(),
        Geometry::new(0, 0, 40, 10).unwrap(),
    );
    for id in ids {
        root = root.with_child(Node::new(
            NodeId::new(*id),
            BlockName::parse("text").unwrap(),
            Geometry::new(0, 0, 10, 2).unwrap(),
        ));
    }
    Scene::new(
        LookName::parse("default").unwrap(),
        root,
        TrustedLayer::empty(),
    )
}

fn draw(engine: &BlincEngine<FakeRaster>, target: u64, scene: &Scene) {
    let checked = scene
        .check_for(ConnectionAudience::Compositor)
        .expect("a scene");
    let _ = engine.draw(DrawTarget(target), checked);
}

#[test]
fn only_a_drawn_target_and_a_node_of_its_scene_keep_a_text_or_a_cursor() {
    let engine = BlincEngine::new(FakeRaster);
    // never drawn: ignored
    assert!(
        engine
            .set_text(DrawTarget(9), NodeId::new(2), text("x"))
            .is_ok()
    );
    engine.set_cursor(DrawTarget(9), Cursor::Text);
    assert_eq!(engine.cursor_of(DrawTarget(9)), Cursor::Default);
    assert_eq!(engine.take_texts(DrawTarget(9)).len(), 0);
    draw(&engine, 1, &scene_with(&[2, 3]));
    // a node that is not in the scene: ignored; a node that is: kept
    engine
        .set_text(DrawTarget(1), NodeId::new(77), text("nope"))
        .unwrap();
    engine
        .set_text(DrawTarget(1), NodeId::new(2), text("kept"))
        .unwrap();
    engine.set_cursor(DrawTarget(1), Cursor::ResizeHorizontal);
    assert_eq!(engine.cursor_of(DrawTarget(1)), Cursor::ResizeHorizontal);
    let taken = engine.take_texts(DrawTarget(1));
    assert_eq!(taken.len(), 1);
    assert_eq!(taken[0].0, NodeId::new(2));
}

#[test]
fn a_text_of_a_node_that_left_the_scene_is_dropped_and_forget_clears_all() {
    let engine = BlincEngine::new(FakeRaster);
    draw(&engine, 1, &scene_with(&[2, 3]));
    engine
        .set_text(DrawTarget(1), NodeId::new(3), text("a"))
        .unwrap();
    draw(&engine, 1, &scene_with(&[2]));
    assert_eq!(engine.take_texts(DrawTarget(1)).len(), 0);
    engine
        .set_text(DrawTarget(1), NodeId::new(2), text("b"))
        .unwrap();
    engine.set_cursor(DrawTarget(1), Cursor::Pointer);
    engine.forget(DrawTarget(1));
    assert_eq!(engine.take_texts(DrawTarget(1)).len(), 0);
    assert_eq!(engine.cursor_of(DrawTarget(1)), Cursor::Default);
    engine
        .set_text(DrawTarget(1), NodeId::new(2), text("c"))
        .unwrap();
    assert_eq!(engine.take_texts(DrawTarget(1)).len(), 0);
}
