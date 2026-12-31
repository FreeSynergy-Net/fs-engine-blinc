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

use std::collections::HashMap;
use std::sync::Mutex;

use blinc_layout::div::{Div, div};
use fs_core_engine::{
    CheckedScene, ClipText, ConnectionAudience, Cursor, DrawTarget, EngineCapabilities, EngineDraw,
    EngineProfile, Frame, FrameFormat, LookName, MaxSize, Node, NodeId, SceneCode, SceneEvent,
    SceneRefusal, SetText, TEXT_MAX_BYTES_CEILING, TrustedEvent, refuse,
};

use crate::popup::popup_classes;
use crate::{Drawers, Raster, RasterFault};

/// The largest frame this engine draws per side.
const MAX_SIDE: u32 = 8192;

/// The 2D engine on Blinc.
pub struct BlincEngine<R: Raster> {
    drawers: Drawers,
    raster: R,
    events: Mutex<HashMap<DrawTarget, Vec<SceneEvent>>>,
    live: crate::live_state::LiveState,
    fits: crate::fit_state::FitState,
}

impl<R: Raster> BlincEngine<R> {
    /// An engine with the drawers of the first light and this raster.
    pub fn new(raster: R) -> Self {
        crate::BlincRaster::prepare();
        Self {
            drawers: Drawers::first_light(),
            raster,
            events: Mutex::new(HashMap::new()),
            live: crate::live_state::LiveState::default(),
            fits: crate::fit_state::FitState::default(),
        }
    }

    /// The cursor the host asked for last for `target` (`Cursor::Default` before any ask): the live window applies it to its window.
    pub fn cursor_of(&self, target: DrawTarget) -> Cursor {
        self.live.cursor_of(target)
    }

    /// The texts the host set for `target` since the last call (only the latest of each node), each handed over once: the live window gives
    /// each to the editor of its node.
    pub fn take_texts(&self, target: DrawTarget) -> Vec<(NodeId, SetText)> {
        self.live.take_texts(target)
    }

    /// The own element of a node; the nodes with a size of their own are placed into `layers`, the others nest in the flow.
    fn flow(&self, node: &Node, layers: &mut Layers) -> Result<Div, SceneRefusal> {
        let mut element = self.drawers.draw(node)?;
        for child in &node.children {
            if is_placed(child) {
                self.place(child, Some(node), layers)?;
            } else {
                element = element.child(self.flow(child, layers)?);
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
    ) -> Result<(), SceneRefusal> {
        let mut inner = Layers::default();
        let element = self.flow(node, &mut inner)?;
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
        if node.block.as_str() == "grid" {
            // the parts of a drag are lifted shells of their own at the grid's place, never nested in it: they paint below the trusted layer
            for part in crate::blocks::grid::overlay_of(node) {
                let (left, top, wide, high) = part.rect;
                layers.overlay.push(
                    div()
                        .absolute()
                        .left(x + left)
                        .top(y + top)
                        .w(wide)
                        .h(high)
                        .overflow_clip()
                        .overlay_root()
                        .child(part.element),
                );
            }
        }
        Ok(())
    }
}

/// The placed boxes: the body in draw order, then the overlay of the open menus.
#[derive(Default)]
struct Layers {
    body: Vec<Div>,
    overlay: Vec<Div>,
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
            looks: vec![LookName::parse("default").expect("a look name")],
            // the profile is data of the engine (a card): until it is written the engine claims no capability and requires no token
            profile: EngineProfile::default(),
        }
    }

    fn draw(&self, target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        let scene = scene.scene();
        // a look the engine does not have is refused before anything is drawn (conformance row E9)
        self.capabilities().check_look(scene)?;
        self.live.drawn(target, &scene.root);
        self.fits.drawn(target, &scene.root);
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
        self.place(&scene.root, None, &mut layers)?;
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

    fn set_text(
        &self,
        target: DrawTarget,
        node: NodeId,
        text: SetText,
    ) -> Result<(), SceneRefusal> {
        if text.text.len() > TEXT_MAX_BYTES_CEILING {
            return Err(refuse(SceneCode::TextTooLong));
        }
        self.live.set_text(target, node, text);
        Ok(())
    }

    fn set_cursor(&self, target: DrawTarget, cursor: Cursor) {
        self.live.set_cursor(target, cursor);
    }

    /// Writes the text to the clipboard of the system through the path Blinc has (write only: the contract has no read). The host calls it
    /// inside the press, which is what Wayland needs for the write to count.
    fn set_clipboard(&self, _target: DrawTarget, text: ClipText) -> Result<(), SceneRefusal> {
        if blinc_layout::widgets::text_edit::clipboard_write(text.as_str()) {
            Ok(())
        } else {
            Err(refuse(SceneCode::ClipboardUnsupported))
        }
    }

    fn fit_width(&self, target: DrawTarget, node: NodeId, column: u32) -> Option<u32> {
        self.fits.width(target, node, column)
    }

    fn forget(&self, target: DrawTarget) {
        self.live.forget(target);
        self.fits.forget(target);
        self.queues().remove(&target);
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
