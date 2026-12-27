//! The drawer of the block `status-line`: one line of words at the foot of a window, either information or a problem.
//!
//! Pattern: Adapter – the node carries `text` (displayed text) and `problem` (a flag); the kind is a class and also a mark glyph, so a
//! problem line differs from an info line even where no style sheet is loaded and for readers who do not see colour.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_engine_contract::{Node, SceneRefusal};

use super::read::{flag_of, text_of};

/// The parts this drawer sets as classes.
pub const PARTS_USED: [&str; 3] = ["root", "mark", "text"];

/// The mark in front of an information line.
pub const INFO_MARK: &str = "i";

/// The mark in front of a problem line.
pub const PROBLEM_MARK: &str = "!";

/// What a status line shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusLine {
    /// The words of the line; empty draws an empty line.
    pub text: String,
    /// Is the line a problem (it stands out) and not information?
    pub problem: bool,
}

impl StatusLine {
    /// The word of the kind (the class suffix).
    pub const fn kind(&self) -> &'static str {
        if self.problem { "problem" } else { "info" }
    }
}

/// The values the node carries; a missing slot is an empty information line.
pub fn values(node: &Node) -> StatusLine {
    StatusLine {
        text: text_of(node, "text").unwrap_or_default(),
        problem: flag_of(node, "problem"),
    }
}

/// The element of the status line.
pub fn draw_values(view: &StatusLine) -> Div {
    let mark = if view.problem {
        PROBLEM_MARK
    } else {
        INFO_MARK
    };
    div()
        .class("fs-status-line")
        .class(format!("fs-status-line-{}", view.kind()))
        .child(div().class("fs-status-line-mark").child(text(mark)))
        .child(div().class("fs-status-line-text").child(text(&view.text)))
}

/// The drawer of a scene node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw(node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_values(&values(node)))
}
