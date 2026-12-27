//! The engine: the check, the element of every client node, the trusted layer last, the raster.
//!
//! Layout rule (geometry wins): the frame root is one div of the root size. Every client node that carries a non-zero size is placed
//! at its own geometry (x, y, width, height in logical pixels, window-relative, so absolute in the frame) as an absolutely positioned
//! clipping box directly in that root, in the order of `draw_order` (a parent before its children, later children on top); the
//! trusted layer comes last. The children of a node are NOT nested in its element, so the flow of a drawer cannot move them. Text
//! cannot leave its box (the box clips). A node with a zero width or height has no place of its own: it is nested in the flow of its
//! parent element, as before. Items a drawer draws itself from a slot list (grid, table, select) stay inside that drawer.
//!
//! Pattern: Facade over the drawers and the raster port.

use std::collections::HashMap;
use std::sync::Mutex;

use blinc_layout::div::{Div, div};
use fs_core_engine_contract::{
    CheckedScene, ConnectionAudience, DrawTarget, EngineCapabilities, EngineDraw, Frame,
    FrameFormat, MaxSize, Node, SceneCode, SceneEvent, SceneRefusal, TrustedEvent, refuse,
};

use crate::{Drawers, Raster, RasterFault};

/// The largest frame this engine draws per side.
const MAX_SIDE: u32 = 8192;

/// The 2D engine on Blinc.
pub struct BlincEngine<R: Raster> {
    drawers: Drawers,
    raster: R,
    events: Mutex<HashMap<DrawTarget, Vec<SceneEvent>>>,
}

impl<R: Raster> BlincEngine<R> {
    /// An engine with the drawers of the first light and this raster.
    pub fn new(raster: R) -> Self {
        crate::BlincRaster::prepare();
        Self {
            drawers: Drawers::first_light(),
            raster,
            events: Mutex::new(HashMap::new()),
        }
    }

    /// The own element of a node; the nodes with a size of their own are placed into `later`, the others nest in the flow.
    fn flow(&self, node: &Node, later: &mut Vec<Div>) -> Result<Div, SceneRefusal> {
        let mut element = self.drawers.draw(node)?;
        for child in &node.children {
            if is_placed(child) {
                self.place(child, later)?;
            } else {
                element = element.child(self.flow(child, later)?);
            }
        }
        Ok(element)
    }

    /// The box of a node at its geometry, then the boxes of its descendants (draw order).
    fn place(&self, node: &Node, out: &mut Vec<Div>) -> Result<(), SceneRefusal> {
        let mut later = Vec::new();
        let element = self.flow(node, &mut later)?;
        let g = node.geometry;
        #[allow(clippy::cast_precision_loss)]
        let (x, y, width, height) = (
            g.x() as f32,
            g.y() as f32,
            g.width() as f32,
            g.height() as f32,
        );
        out.push(
            div()
                .absolute()
                .left(x)
                .top(y)
                .w(width)
                .h(height)
                .overflow_clip()
                .child(element.w(width).h(height)),
        );
        out.extend(later);
        Ok(())
    }
}

/// Does the node carry a size of its own (so geometry places it)?
fn is_placed(node: &Node) -> bool {
    node.geometry.width() > 0 && node.geometry.height() > 0
}

impl<R: Raster> EngineDraw for BlincEngine<R> {
    fn capabilities(&self) -> EngineCapabilities {
        EngineCapabilities {
            blocks: self.drawers.blocks(),
            max_size: MaxSize {
                width: MAX_SIDE,
                height: MAX_SIDE,
            },
            formats: vec![FrameFormat::Png],
        }
    }

    fn draw(&self, target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        let scene = scene.scene();
        let geometry = scene.root.geometry;
        let (width, height) = (geometry.width(), geometry.height());
        #[allow(clippy::cast_precision_loss)]
        let mut root = div().w(width as f32).h(height as f32).overflow_clip();
        let mut boxes = Vec::new();
        self.place(&scene.root, &mut boxes)?;
        for placed in boxes {
            root = root.child(placed);
        }
        // the trusted layer last: above the whole client tree, with drawers no client block name can reach
        for surface in crate::trusted::surfaces(&scene.trusted) {
            root = root.child(surface);
        }
        if width > MAX_SIDE || height > MAX_SIDE {
            return Err(refuse(SceneCode::SizeUnsupported)
                .with_number("width", u64::from(width))
                .with_number("height", u64::from(height)));
        }
        // a target the engine has not seen gets its (empty) queue now, so a later `forget` has something to drop
        self.queues().entry(target).or_default();
        self.raster
            .render(root, width, height, FrameFormat::Png)
            .map_err(|fault| match fault {
                RasterFault::Unavailable => refuse(SceneCode::EngineFailed),
                _ => refuse(SceneCode::SizeUnsupported)
                    .with_number("width", u64::from(width))
                    .with_number("height", u64::from(height)),
            })
    }

    fn deliver_client(&self, target: DrawTarget) -> Vec<SceneEvent> {
        self.queues()
            .get_mut(&target)
            .map(std::mem::take)
            .unwrap_or_default()
    }

    fn deliver_trusted(
        &self,
        _target: DrawTarget,
        audience: ConnectionAudience,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal> {
        if audience != ConnectionAudience::Compositor {
            return Err(refuse(SceneCode::TrustedEventsNeedCompositorAudience));
        }
        Ok(Vec::new())
    }

    fn forget(&self, target: DrawTarget) {
        self.queues().remove(&target);
    }
}

impl<R: Raster> BlincEngine<R> {
    fn queues(&self) -> std::sync::MutexGuard<'_, HashMap<DrawTarget, Vec<SceneEvent>>> {
        self.events
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
