//! The drawer of the block `partial-notice`: a quiet line that says some of the data is hidden or not available.
//!
//! Pattern: Adapter – the node carries `text` (displayed text); a node without it draws an empty line (the words come with the description).

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_compositor_component::partial_notice::PartialNotice;
use fs_core_engine::{Node, SceneRefusal};

use super::read::text_of;

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 2] = ["root", "text"];

/// The values the node carries.
pub fn values(node: &Node) -> PartialNotice {
    PartialNotice {
        text: text_of(node, "text").unwrap_or_default(),
    }
}

/// The element of the notice.
pub fn draw_values(notice: &PartialNotice) -> Div {
    div()
        .class("fs-partial-notice")
        .padding_x_px(12.0)
        .padding_y_px(4.0)
        .child(
            div()
                .class("fs-partial-notice-text")
                .child(text(&notice.text)),
        )
}

/// The drawer of a scene node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw(node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_values(&values(node)))
}
