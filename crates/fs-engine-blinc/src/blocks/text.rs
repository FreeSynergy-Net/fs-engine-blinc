//! The drawer of the block `text`: a run of text with its type style.
//!
//! Pattern: Adapter – the node carries `text` (displayed text) and, for any style but plain, `style` (the variant name of the block).

use blinc_layout::div::{Div, div};
use blinc_layout::text as run;
use fs_core_compositor_component::text::{Text, TextStyle};
use fs_core_engine::{Node, SceneCode, SceneRefusal, refuse};

use super::read::text_of;

/// The parts the drawer sets as classes.
pub const PARTS_USED: [&str; 1] = ["run"];

/// The style named by a variant word.
pub fn style_of(word: &str) -> Option<TextStyle> {
    TextStyle::ALL
        .into_iter()
        .find(|s| s.variant() == Some(word))
}

/// The element of a run of text.
pub fn draw_values(view: &Text) -> Div {
    let mut root = div().class("fs-text");
    if let Some(variant) = view.style.variant() {
        root = root.class(format!("fs-text-{variant}"));
    }
    root.child(div().class("fs-text-run").child(run(&view.text)))
}

/// The drawer of a scene node.
///
/// # Errors
/// `name-bad` (what: `style`) when the node names a style the block does not have.
pub fn draw(node: &Node) -> Result<Div, SceneRefusal> {
    let style = match text_of(node, "style") {
        None => TextStyle::Plain,
        Some(word) => {
            style_of(&word).ok_or_else(|| refuse(SceneCode::NameBad).with_text("what", "style"))?
        }
    };
    Ok(draw_values(&Text {
        text: text_of(node, "text").unwrap_or_default(),
        style,
    }))
}
