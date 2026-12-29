//! The engine: the check, the element of every client node, the trusted layer last, the raster.
//!
//! Layout rule (geometry wins): the frame root is one div of the root size. Every client node that carries a non-zero size is placed
//! at its own geometry (x, y, width, height in logical pixels, window-relative, so absolute in the frame) as an absolutely positioned
//! clipping box directly in that root, in the order of `draw_order` (a parent before its children, later children on top); the
//! lines of an open menu (entries below an entry) are placed after the whole body, so they are above it; the trusted layer comes last. The children of a node are NOT nested in its element, so the flow of a drawer cannot move them. Text
//! cannot leave its box (the box clips). A node with a zero width or height has no place of its own: it is nested in the flow of its
//! parent element, as before. Items a drawer draws itself from a slot list (grid, table, select) stay inside that drawer.
//!
//! Pattern: Facade over the drawers and the raster port.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use blinc_layout::div::{Div, div};
use fs_core_engine_contract::{
    CheckedScene, ConnectionAudience, DrawTarget, EngineCapabilities, EngineDraw, Frame,
    FrameFormat, MENU_ENTRY, MaxSize, Node, SceneCode, SceneEvent, SceneRefusal, TrustedEvent,
    refuse,
};

use crate::blocks::code_editor::Editors;
use crate::{Drawers, Raster, RasterFault};

/// The largest frame this engine draws per side.
const MAX_SIDE: u32 = 8192;

/// The 2D engine on Blinc.
pub struct BlincEngine<R: Raster> {
    drawers: Drawers,
    raster: R,
    events: Mutex<HashMap<DrawTarget, Vec<SceneEvent>>>,
    editors: Editors,
}

/// What one frame knows while its elements are built: the target and the ids of the live editors it drew.
struct Pass {
    target: DrawTarget,
    editors_seen: HashSet<u64>,
}

impl<R: Raster> BlincEngine<R> {
    /// An engine with the drawers of the first light and this raster.
    pub fn new(raster: R) -> Self {
        crate::BlincRaster::prepare();
        Self {
            drawers: Drawers::first_light(),
            raster,
            events: Mutex::new(HashMap::new()),
            editors: Editors::default(),
        }
    }

    /// The own element of a node; the nodes with a size of their own are placed into `layers`, the others nest in the flow.
    fn flow(&self, node: &Node, layers: &mut Layers, pass: &mut Pass) -> Result<Div, SceneRefusal> {
        let mut element = if node.block.as_str() == "code-editor" {
            pass.editors_seen.insert(node.id.value());
            self.editors.element(pass.target, node)?
        } else {
            self.drawers.draw(node)?
        };
        for child in &node.children {
            if is_placed(child) {
                self.place(child, Some(node), layers, pass)?;
            } else {
                element = element.child(self.flow(child, layers, pass)?);
            }
        }
        Ok(element)
    }

    /// The box of a node at its geometry, then the boxes of its descendants (draw order). The lines of an open menu go to the
    /// overlay (above the whole body), so the content never draws over them.
    fn place(
        &self,
        node: &Node,
        parent: Option<&Node>,
        layers: &mut Layers,
        pass: &mut Pass,
    ) -> Result<(), SceneRefusal> {
        let mut inner = Layers::default();
        let element = self.flow(node, &mut inner, pass)?;
        let g = node.geometry;
        #[allow(clippy::cast_precision_loss)]
        let (x, y, width, height) = (
            g.x() as f32,
            g.y() as f32,
            g.width() as f32,
            g.height() as f32,
        );
        let popup = popup_classes(node, parent);
        let mut shell = div();
        for class in &popup {
            shell = shell.class(*class);
        }
        let mut shell = shell
            .absolute()
            .left(x)
            .top(y)
            .w(width)
            .h(height)
            .overflow_clip()
            .child(element.w(width).h(height));
        if !popup.is_empty() {
            // text paints above the boxes of the body unless the box is an overlay root (set here: CSS has no such property)
            shell = shell.overlay_root();
        }
        let target = if popup.is_empty() {
            &mut layers.body
        } else {
            &mut layers.overlay
        };
        target.push(shell);
        if popup.is_empty() {
            layers.body.extend(inner.body);
        } else {
            layers.overlay.extend(inner.body);
        }
        layers.overlay.extend(inner.overlay);
        Ok(())
    }
}

/// The placed boxes: the body in draw order, then the overlay of the open menus.
#[derive(Default)]
struct Layers {
    body: Vec<Div>,
    overlay: Vec<Div>,
}

/// The classes of the box of a line that opens below a menu entry (the look gives it an opaque panel); the last line closes the panel.
fn popup_classes(node: &Node, parent: Option<&Node>) -> Vec<&'static str> {
    let Some(parent) = parent else {
        return Vec::new();
    };
    if node.block.as_str() != MENU_ENTRY || parent.block.as_str() != MENU_ENTRY {
        return Vec::new();
    }
    let last = parent.children.last().is_some_and(|l| l.id == node.id);
    if last {
        vec!["fs-popup-line", "fs-popup-last"]
    } else {
        vec!["fs-popup-line"]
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
        // the canvas is the whole window: the root sits at its own place (below the frame bar of the trusted layer), so the canvas
        // reaches to the far edge of the root, not only as far as the root is big
        let width = u32::try_from(geometry.x())
            .unwrap_or(0)
            .saturating_add(geometry.width());
        let height = u32::try_from(geometry.y())
            .unwrap_or(0)
            .saturating_add(geometry.height());
        // the size is checked before any element is built: a client cannot make the engine build a tree for a window it will not draw
        if width > MAX_SIDE || height > MAX_SIDE {
            return Err(refuse(SceneCode::SizeUnsupported)
                .with_number("width", u64::from(width))
                .with_number("height", u64::from(height)));
        }
        #[allow(clippy::cast_precision_loss)]
        let mut root = div().w(width as f32).h(height as f32).overflow_clip();
        let mut layers = Layers::default();
        let mut pass = Pass {
            target,
            editors_seen: HashSet::new(),
        };
        self.place(&scene.root, None, &mut layers, &mut pass)?;
        // an editor whose node is gone loses its live state
        self.editors.keep_only(target, &pass.editors_seen);
        for placed in layers.body.into_iter().chain(layers.overlay) {
            root = root.child(placed);
        }
        // the trusted layer last: above the whole client tree, with drawers no client block name can reach
        for surface in crate::trusted::surfaces(&scene.trusted) {
            root = root.child(surface);
        }
        // a target the engine has not seen gets its (empty) queue now, so a later `forget` has something to drop
        self.queues().entry(target).or_default();
        self.raster
            .render(target, root, width, height, FrameFormat::Png)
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
        self.editors.forget(target);
        self.raster.forget(target);
    }
}

impl<R: Raster> BlincEngine<R> {
    fn queues(&self) -> std::sync::MutexGuard<'_, HashMap<DrawTarget, Vec<SceneEvent>>> {
        self.events
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
