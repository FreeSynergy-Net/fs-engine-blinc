//! Tests: the engine draws a scene of the first light, refuses a block it has no drawer for and a scene that fails the check, and
//! hands the raster the size of the root node.

use blinc_layout::div::Div;
use fs_core_compositor_scene::{
    AiMark, BlockName, CompositorSeal, DisplayText, DrawTarget, EngineConnection, EngineDraw,
    Frame, FrameFace, FrameFormat, Geometry, IconName, LookName, Node, NodeId, Scene, SceneCode,
    SlotName, SlotValue, TrustedLayer,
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
    let seal = CompositorSeal::issue(&EngineConnection::of_compositor_audience());
    let frame = FrameFace {
        program: DisplayText::new("Tasks").expect("text"),
        icon: IconName::parse("tasks").expect("icon"),
    };
    let trusted = TrustedLayer::new(
        seal,
        frame,
        AiMark::Absent,
        Geometry::new(0, 0, 320, 8).expect("zone"),
        None,
    );
    Scene::new(LookName::parse("default").expect("look"), root, trusted)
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
    let frame = engine.draw(DrawTarget(1), &scene(root)).expect("a frame");
    assert_eq!((frame.width, frame.height), (320, 200));
}

#[test]
fn a_block_without_a_drawer_is_refused_with_its_name() {
    let engine = BlincEngine::new(FakeRaster);
    let refused = engine
        .draw(DrawTarget(1), &scene(node(1, "kanban")))
        .unwrap_err();
    assert_eq!(refused.code(), SceneCode::BlockUnsupported);
}

#[test]
fn a_trusted_block_in_the_client_tree_is_refused_before_anything_is_drawn() {
    let engine = BlincEngine::new(FakeRaster);
    let refused = engine
        .draw(DrawTarget(1), &scene(node(1, "trusted-frame")))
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
    assert_eq!(blocks, ["empty-state"]);
    assert!(engine.deliver().is_empty());
}
