//! Shared helpers of the engine tests: a raster that draws nothing, and builders of scenes and slots.

#![allow(dead_code)]

use blinc_layout::div::Div;
use fs_core_engine_contract::{
    AiMark, BlockName, CheckedScene, ConnectionAudience, DisplayText, Frame, FrameFace,
    FrameFormat, Geometry, IconName, LookName, Node, NodeId, Scene, SlotName, SlotValue,
    TrustedLayer,
};
use fs_engine_blinc::{Raster, RasterFault};

pub struct FakeRaster;

impl Raster for FakeRaster {
    fn render(
        &self,
        _target: fs_core_engine_contract::DrawTarget,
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

pub fn geometry() -> Geometry {
    Geometry::new(0, 0, 320, 200).expect("geometry")
}

pub fn node(id: u64, block: &str) -> Node {
    Node::new(
        NodeId::new(id),
        BlockName::parse(block).expect("block"),
        geometry(),
    )
}

pub fn scene(root: Node) -> Scene {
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

pub fn checked(scene: &Scene) -> CheckedScene<'_> {
    scene
        .check_for(ConnectionAudience::Compositor)
        .expect("a checked scene")
}

pub fn text(name: &str, value: &str) -> (SlotName, SlotValue) {
    (
        SlotName::parse(name).expect("slot"),
        SlotValue::Text(DisplayText::new(value).expect("text")),
    )
}

pub fn flag(name: &str, value: bool) -> (SlotName, SlotValue) {
    (SlotName::parse(name).expect("slot"), SlotValue::Flag(value))
}
