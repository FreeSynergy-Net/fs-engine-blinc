//! The engine behind the connection of the compositor, shared with the live host (the host reads the cursor from it).
//!
//! Pattern: Adapter – the `EngineDraw` port of the compositor's connection over one shared engine.

use std::sync::Arc;

use fs_core_engine::{
    CheckedScene, ConnectionAudience, Cursor, DrawTarget, EngineCapabilities, EngineDraw, Frame,
    NodeId, SceneEvent, SceneRefusal, SetText, TrustedEvent,
};
use fs_engine_blinc::{BlincEngine, WindowRaster};

/// The engine behind the connection of the compositor, shared with the live host (it reads the cursor from it).
pub struct Shared(pub Arc<BlincEngine<WindowRaster>>);

impl EngineDraw for Shared {
    fn capabilities(&self) -> EngineCapabilities {
        self.0.capabilities()
    }
    fn draw(&self, target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        self.0.draw(target, scene)
    }
    fn deliver_client(&self, target: DrawTarget) -> Vec<SceneEvent> {
        self.0.deliver_client(target)
    }
    fn deliver_trusted(
        &self,
        target: DrawTarget,
        audience: ConnectionAudience,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal> {
        self.0.deliver_trusted(target, audience)
    }
    fn set_text(
        &self,
        target: DrawTarget,
        node: NodeId,
        text: SetText,
    ) -> Result<(), SceneRefusal> {
        self.0.set_text(target, node, text)
    }
    fn set_cursor(&self, target: DrawTarget, cursor: Cursor) {
        self.0.set_cursor(target, cursor);
    }
    fn forget(&self, target: DrawTarget) {
        self.0.forget(target);
    }
    fn fit_width(&self, target: DrawTarget, node: NodeId, column: u32) -> Option<u32> {
        self.0.fit_width(target, node, column)
    }
}
