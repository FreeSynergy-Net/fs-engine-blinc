//! The drawers of the blocks `tile-grid` and `tile`: the records of a list as tiles (the pictures of the screenshot program).
//!
//! Pattern: Adapter – the compositor gives every tile its own area (rows left to right, then down, no gap), so the grid draws only its area
//! and, when it carries the numbers `count` and `offset`, a scroll position line; a tile draws its face, title, number and facts inside its
//! own area. The face is a picture NAME (the scene carries no bytes): it is set as the attribute `data-picture`, the look and the host
//! resolve it; a tile with no face, or a name nothing resolves, shows an empty face and the title, never a made-up image. The layout is set
//! on the elements (the stylesheet drops a whole rule when one property does not parse). The drawers read only displayed values.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_engine_contract::{Node, SceneRefusal, SlotValue, StateFlag};

use super::list::scroll_text;
use super::read::{list_of, number_of, text_of};

/// The parts the grid drawer sets as classes.
pub const GRID_PARTS_USED: [&str; 2] = ["root", "scroll"];

/// The parts the tile drawer sets as classes.
pub const TILE_PARTS_USED: [&str; 9] = [
    "root",
    "face",
    "head",
    "title",
    "number",
    "facts",
    "fact",
    "fact-label",
    "fact-value",
];

/// How many facts a tile draws; the rest is left out.
pub const MOST_FACTS: usize = 4;

/// How dim a number and a fact label are drawn.
const DIM: f32 = 0.6;

/// What a tile shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tile {
    /// The picture name of the face, when the record has one.
    pub face: Option<String>,
    /// The title.
    pub title: String,
    /// The number in the corner, when there is one.
    pub number: Option<String>,
    /// The quiet facts: label and value.
    pub facts: Vec<(String, String)>,
    /// Is the tile the chosen one?
    pub selected: bool,
}

/// The values the node carries; a missing slot is an empty tile.
pub fn values(node: &Node) -> Tile {
    let face = node
        .slots
        .iter()
        .find(|s| s.name.as_str() == "face")
        .and_then(|s| match &s.value {
            SlotValue::Picture(p) => Some(p.as_str().to_owned()),
            _ => None,
        });
    Tile {
        face,
        title: text_of(node, "title").unwrap_or_default(),
        number: text_of(node, "number"),
        facts: list_of(node, "facts")
            .iter()
            .map(|f| {
                (
                    text_of(f, "label").unwrap_or_default(),
                    text_of(f, "value").unwrap_or_default(),
                )
            })
            .collect(),
        selected: node.state.has(StateFlag::Selected),
    }
}

/// The element of a tile.
pub fn draw_tile(tile: &Tile) -> Div {
    let mut root = div().class("fs-tile").flex_col().gap(1.0).p(2.0);
    if tile.selected {
        root = root.class("fs-tile-selected");
    }
    let mut face = div().class("fs-tile-face").flex_grow();
    if let Some(name) = &tile.face {
        face = face.attr("data-picture", name);
    }
    root = root.child(face);
    let mut head = div().class("fs-tile-head").flex_row().gap(2.0);
    head = head.child(div().class("fs-tile-title").child(text(&tile.title)));
    if let Some(number) = &tile.number {
        head = head.child(
            div()
                .class("fs-tile-number")
                .opacity(DIM)
                .child(text(number)),
        );
    }
    root = root.child(head);
    if !tile.facts.is_empty() {
        let mut facts = div().class("fs-tile-facts").flex_col();
        for (label, value) in tile.facts.iter().take(MOST_FACTS) {
            facts = facts.child(
                div()
                    .class("fs-tile-fact")
                    .flex_row()
                    .gap(1.0)
                    .child(
                        div()
                            .class("fs-tile-fact-label")
                            .opacity(DIM)
                            .child(text(label)),
                    )
                    .child(div().class("fs-tile-fact-value").child(text(value))),
            );
        }
        root = root.child(facts);
    }
    root
}

/// The drawer of a `tile` node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw_tile_node(node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_tile(&values(node)))
}

/// The drawer of a `tile-grid` node; with the slots `count` and `offset` it carries the scroll position line.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw_grid_node(node: &Node) -> Result<Div, SceneRefusal> {
    let grid = div().class("fs-tile-grid");
    let (Some(count), Some(offset)) = (number_of(node, "count"), number_of(node, "offset")) else {
        return Ok(grid);
    };
    let line = scroll_text(count, offset, node.children.len());
    Ok(grid.child(
        div()
            .class("fs-tile-grid-scroll")
            .absolute()
            .right(0.0)
            .bottom(0.0)
            .child(text(&line)),
    ))
}

#[cfg(test)]
mod tests;
