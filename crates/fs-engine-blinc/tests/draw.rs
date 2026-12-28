//! Tests: the engine draws a scene of the first light, refuses a block it has no drawer for and a scene that fails the check, and
//! hands the raster the size of the root node.

use blinc_layout::div::Div;
use fs_core_engine_contract::{
    AiMark, BlockName, ConnectionAudience, DisplayText, DrawTarget, EngineDraw, Frame, FrameFace,
    FrameFormat, Geometry, IconName, LookName, Node, NodeId, Scene, SceneCode, SlotName, SlotValue,
    TrustedLayer,
};
use fs_engine_blinc::{BlincEngine, Raster, RasterFault};

struct FakeRaster;

impl Raster for FakeRaster {
    fn render(
        &self,
        _root: Div,
        width: u32,
        height: u32,
        format: FrameFormat,
    ) -> Result<Frame, RasterFault> {
        Ok(Frame {
            format,
            width,
            height,
            bytes: Vec::new(),
        })
    }
}

fn geometry() -> Geometry {
    Geometry::new(0, 0, 320, 200).expect("geometry")
}

fn node(id: u64, block: &str) -> Node {
    Node::new(
        NodeId::new(id),
        BlockName::parse(block).expect("block"),
        geometry(),
    )
}

fn scene(root: Node) -> Scene {
    let frame = FrameFace {
        program: DisplayText::new("Tasks").expect("text"),
        icon: IconName::parse("tasks").expect("icon"),
        geometry: Geometry::new(0, 0, 320, 4).expect("frame"),
    };
    let trusted = TrustedLayer::new(
        frame,
        AiMark::Absent,
        Geometry::new(0, 4, 320, 4).expect("zone"),
        None,
    );
    Scene::new(LookName::parse("default").expect("look"), root, trusted)
}

fn checked(scene: &Scene) -> fs_core_engine_contract::CheckedScene<'_> {
    scene
        .check_for(ConnectionAudience::Compositor)
        .expect("a checked scene")
}

fn text(name: &str, value: &str) -> (SlotName, SlotValue) {
    (
        SlotName::parse(name).expect("slot"),
        SlotValue::Text(DisplayText::new(value).expect("text")),
    )
}

#[test]
fn an_empty_state_scene_is_drawn_at_the_size_of_its_root() {
    let engine = BlincEngine::new(FakeRaster);
    let (title_name, title) = text("title", "Nothing here");
    let root = node(1, "empty-state").with_slot(title_name, title);
    let frame = engine
        .draw(DrawTarget(1), checked(&scene(root)))
        .expect("a frame");
    assert_eq!((frame.width, frame.height), (320, 200));
}

#[test]
fn a_block_without_a_drawer_is_refused_with_its_name() {
    let engine = BlincEngine::new(FakeRaster);
    let refused = engine
        .draw(DrawTarget(1), checked(&scene(node(1, "kanban"))))
        .unwrap_err();
    assert_eq!(refused.code(), SceneCode::BlockUnsupported);
}

#[test]
fn a_trusted_block_in_the_client_tree_is_refused_before_anything_is_drawn() {
    let refused = scene(node(1, "trusted-frame"))
        .check_for(ConnectionAudience::Compositor)
        .unwrap_err();
    assert_eq!(refused.code(), SceneCode::TrustedNodeInClientTree);
}

#[test]
fn the_capabilities_name_exactly_the_registered_blocks() {
    let engine = BlincEngine::new(FakeRaster);
    let blocks: Vec<String> = engine
        .capabilities()
        .blocks
        .iter()
        .map(|b| b.as_str().to_owned())
        .collect();
    assert_eq!(
        blocks,
        ["board", "board-card", "board-column", "empty-state", "text"]
    );
    assert_eq!(engine.deliver_client(DrawTarget(1)).len(), 0);
}

#[test]
fn two_windows_have_queues_of_their_own_and_a_forgotten_one_delivers_nothing() {
    let engine = BlincEngine::new(FakeRaster);
    let one = scene(node(1, "empty-state"));
    let two = scene(node(1, "empty-state"));
    engine.draw(DrawTarget(1), checked(&one)).expect("a frame");
    engine.draw(DrawTarget(2), checked(&two)).expect("a frame");
    assert_eq!(engine.deliver_client(DrawTarget(1)).len(), 0);
    engine.forget(DrawTarget(1));
    assert_eq!(engine.deliver_client(DrawTarget(1)).len(), 0);
    assert!(
        engine.deliver_client(DrawTarget(99)).is_empty(),
        "an unknown target is empty, not an error"
    );
    engine.forget(DrawTarget(99));
}

#[test]
fn the_trusted_events_are_answered_only_to_the_compositor() {
    let engine = BlincEngine::new(FakeRaster);
    assert!(
        engine
            .deliver_trusted(DrawTarget(1), ConnectionAudience::Compositor)
            .is_ok()
    );
    let refused = engine
        .deliver_trusted(DrawTarget(1), ConnectionAudience::Other)
        .unwrap_err();
    assert_eq!(
        refused.code(),
        SceneCode::TrustedEventsNeedCompositorAudience
    );
}

fn flag(name: &str, value: bool) -> (SlotName, SlotValue) {
    (SlotName::parse(name).expect("slot"), SlotValue::Flag(value))
}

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
    let (a, b) = text("text", "Hello");
    let (c, d) = text("style", "shouting");
    let refused = engine
        .draw(
            DrawTarget(1),
            checked(&scene(node(1, "text").with_slot(a, b).with_slot(c, d))),
        )
        .unwrap_err();
    assert_eq!(refused.code(), SceneCode::NameBad);
    let (e, f) = text("text", "Hello");
    let (g, h) = text("style", "mono");
    engine
        .draw(
            DrawTarget(1),
            checked(&scene(node(1, "text").with_slot(e, f).with_slot(g, h))),
        )
        .expect("a known style draws");
}
