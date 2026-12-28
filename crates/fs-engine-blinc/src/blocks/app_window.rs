//! The drawer of the block `app-window`: the area of an application window; the blocks of the page are its children.
//!
//! Pattern: Adapter – the node carries no slot; the engine draws the children of a node in order inside the element. The trusted frame is
//! not drawn here: only the compositor's trusted layer has it, and it is drawn last.

use blinc_layout::div::{Div, div};
use fs_core_engine_contract::{Node, SceneRefusal};

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 1] = ["root"];

/// The element of the window area.
pub fn draw_area() -> Div {
    div().class("fs-app-window")
}

/// The drawer of a scene node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw(_node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_area())
}
