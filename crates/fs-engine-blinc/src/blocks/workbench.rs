//! The drawer of the block `workbench`: the area of a page with a list at the side and the detail beside it.
//!
//! Pattern: Adapter – the places `side` and `main` are the children of the node; the compositor gives each its own area, so the drawer
//! draws only the area of the frame and the divider line. The node may carry `side-width` (a whole number of logical pixels, where the
//! side ends); without it, or when it is not above zero, no divider is drawn.

use blinc_layout::div::{Div, div};
use fs_core_engine::{Node, SceneRefusal};

use super::read::number_of;

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 2] = ["root", "divider"];

/// The width of the divider line, in logical pixels.
pub const DIVIDER_WIDTH: f32 = 6.0;

/// How far the grip reaches beyond the divider line at each side, and its length, in logical pixels.
const GRIP_OVERHANG: f32 = 1.0;
const GRIP_LENGTH: f32 = 40.0;

/// The element of the workbench: the area, and the divider at `side_width` when there is one.
pub fn draw_area(side_width: Option<u32>) -> Div {
    let mut root = div().class("fs-workbench");
    if let Some(width) = side_width.filter(|w| *w > 0) {
        // the divider is the right edge of the side, absolutely placed in the area (the places are drawn as their own nodes)
        let at = f32::from(u16::try_from(width).unwrap_or(u16::MAX)) - DIVIDER_WIDTH;
        // a box over the whole height whose middle holds the grip
        root = root.child(
            div()
                .absolute()
                .left((at - GRIP_OVERHANG).max(0.0))
                .top(0.0)
                .bottom(0.0)
                .w(DIVIDER_WIDTH + 2.0 * GRIP_OVERHANG)
                .flex_col()
                .justify_center()
                .child(
                    div()
                        .class("fs-workbench-grip")
                        .w_full()
                        .h(GRIP_LENGTH)
                        .child(div().class("fs-workbench-dot").w(2.0).h(2.0))
                        .child(div().class("fs-workbench-dot").w(2.0).h(2.0))
                        .child(div().class("fs-workbench-dot").w(2.0).h(2.0)),
                ),
        );
        root = root.child(
            div()
                .class("fs-workbench-divider")
                .absolute()
                .left(at.max(0.0))
                .top(0.0)
                .bottom(0.0)
                .w(DIVIDER_WIDTH),
        );
    }
    root
}

/// The drawer of a scene node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw(node: &Node) -> Result<Div, SceneRefusal> {
    let width = number_of(node, "side-width").and_then(|n| u32::try_from(n).ok());
    Ok(draw_area(width))
}
