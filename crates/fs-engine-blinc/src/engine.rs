//! The engine: the check, the element of every client node, the trusted layer last, the raster.
//!
//! Pattern: Facade over the drawers and the raster port.

use std::collections::HashMap;
use std::sync::Mutex;

use blinc_layout::div::{Div, div};
use fs_core_block_empty_state::{EmptyState, draw as draw_empty_state};
use fs_core_engine_contract::{
    CheckedScene, ConnectionAudience, DrawTarget, EngineCapabilities, EngineDraw, Frame,
    FrameFormat, MaxSize, Node, SceneCode, SceneEvent, SceneRefusal, SlotValue, TrustedEvent,
    refuse,
};

use crate::{Drawers, Raster, RasterFault};

/// The largest frame this engine draws per side.
const MAX_SIDE: u32 = 8192;

fn text_of(node: &Node, slot: &str) -> Option<String> {
    node.slots
        .iter()
        .find(|s| s.name.as_str() == slot)
        .and_then(|s| match &s.value {
            SlotValue::Text(t) => Some(t.as_str().to_owned()),
            _ => None,
        })
}

/// The drawer of the block `empty-state`: slots `title` and `text` (displayed text), `icon` (a picture name) and `activate` (a list
/// of nodes, each with the displayed text slot `label`).
pub(crate) fn empty_state(node: &Node) -> Result<Div, SceneRefusal> {
    let icon = node
        .slots
        .iter()
        .find(|s| s.name.as_str() == "icon")
        .and_then(|s| match &s.value {
            SlotValue::Picture(p) => Some(p.as_str().to_owned()),
            _ => None,
        });
    let actions = node
        .slots
        .iter()
        .find(|s| s.name.as_str() == "activate")
        .map(|s| match &s.value {
            SlotValue::List(items) => items.iter().filter_map(|i| text_of(i, "label")).collect(),
            _ => Vec::new(),
        })
        .unwrap_or_default();
    Ok(draw_empty_state(&EmptyState {
        icon,
        title: text_of(node, "title").unwrap_or_default(),
        text: text_of(node, "text"),
        actions,
    }))
}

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

    fn element(&self, node: &Node) -> Result<Div, SceneRefusal> {
        let mut root = self.drawers.draw(node)?;
        for child in &node.children {
            root = root.child(self.element(child)?);
        }
        Ok(root)
    }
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
        let root = div().child(self.element(&scene.root)?);
        let geometry = scene.root.geometry;
        let (width, height) = (geometry.width(), geometry.height());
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
