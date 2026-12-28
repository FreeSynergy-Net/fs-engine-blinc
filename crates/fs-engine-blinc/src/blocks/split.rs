//! The drawer of the block `split`: a frame that divides its area into panes along one axis.
//!
//! Pattern: Adapter – the panes are the children of the node and the compositor gives each its own area, so the drawer draws only the
//! area of the frame and a divider line at every inner edge between two panes. The axis is read from where the panes stand: panes side
//! by side (left edges differ) get vertical lines, panes stacked get horizontal lines.

use blinc_layout::div::{Div, div};
use fs_core_engine_contract::{Node, SceneRefusal};

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 2] = ["root", "divider"];

/// The width of a divider line, in logical pixels.
pub const DIVIDER_WIDTH: f32 = 1.0;

/// The inner edges of the panes, relative to the area of the frame: `(along_row, offset)` for every pane after the first.
fn edges(node: &Node) -> Vec<(bool, f32)> {
    let origin = node.geometry;
    let mut panes = node.children.iter().map(|c| c.geometry);
    let Some(first) = panes.next() else {
        return Vec::new();
    };
    let mut edges = Vec::new();
    for pane in panes {
        let along_row = pane.x() != first.x();
        let at = if along_row {
            pane.x() - origin.x()
        } else {
            pane.y() - origin.y()
        };
        // a pane that starts at the frame's own edge has no line before it
        if at > 0 {
            edges.push((along_row, f32::from(u16::try_from(at).unwrap_or(u16::MAX))));
        }
    }
    edges
}

/// The element of the split: the area, and a one pixel line at the start of every pane after the first.
pub fn draw_area(node: &Node) -> Div {
    let mut root = div().class("fs-split");
    for (along_row, at) in edges(node) {
        let line = div().class("fs-split-divider").absolute();
        let line = if along_row {
            line.left((at - DIVIDER_WIDTH).max(0.0))
                .top(0.0)
                .bottom(0.0)
                .w(DIVIDER_WIDTH)
        } else {
            line.top((at - DIVIDER_WIDTH).max(0.0))
                .left(0.0)
                .right(0.0)
                .h(DIVIDER_WIDTH)
        };
        root = root.child(line);
    }
    root
}

/// The drawer of a scene node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw(node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_area(node))
}

#[cfg(test)]
mod tests;
