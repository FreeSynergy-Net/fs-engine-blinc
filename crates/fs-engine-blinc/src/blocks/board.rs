//! The drawers of the blocks `board`, `board-column` and `board-card`: the kanban board of the Tasks case.
//!
//! Pattern: Adapter – the parts are the ones the blocks name. The node of a board has the columns as children and the node of a column
//! has the cards as children (the engine draws children in order). A board node carries `notice` (displayed text); a column `heading`; a
//! card `title`, `facts` (a list of nodes, each with the displayed text slot `label`), `colour` (a number, 0 to 6) and the flags `cursor`,
//! `held`, `carried` and `locked`.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_compositor_component::board::{BoardCard, CardMarks};
use fs_core_engine::{Node, SceneRefusal};

use super::read::{flag_of, list_of, number_of, text_of};

/// The parts the board drawer sets as classes.
pub const BOARD_PARTS_USED: [&str; 2] = ["root", "notice"];
/// The parts the column drawer sets as classes.
pub const COLUMN_PARTS_USED: [&str; 3] = ["root", "heading", "cards"];
/// The parts the card drawer sets as classes.
pub const CARD_PARTS_USED: [&str; 3] = ["root", "title", "meta"];

/// The card the node carries.
pub fn card_values(node: &Node) -> BoardCard {
    BoardCard {
        title: text_of(node, "title").unwrap_or_default(),
        facts: list_of(node, "facts")
            .iter()
            .filter_map(|fact| text_of(fact, "label"))
            .collect(),
        colour: number_of(node, "colour").and_then(|n| u8::try_from(n).ok()),
        marks: CardMarks {
            cursor: flag_of(node, "cursor"),
            held: flag_of(node, "held"),
            carried: flag_of(node, "carried"),
            locked: flag_of(node, "locked"),
        },
    }
}

/// The element of a card.
pub fn draw_card(card: &BoardCard) -> Div {
    let mut root = div().class("fs-board-card");
    if let Some(variant) = card.colour_variant() {
        root = root.class(format!("fs-board-card-{variant}"));
    }
    for (on, state) in [
        (card.marks.cursor, "cursor"),
        (card.marks.held, "held"),
        (card.marks.carried, "carried"),
        (card.marks.locked, "locked"),
    ] {
        if on {
            root = root.class(format!("fs-board-card-{state}"));
        }
    }
    root = root.child(div().class("fs-board-card-title").child(text(&card.title)));
    let shown = card.shown_facts();
    if !shown.is_empty() {
        root = root.child(
            div()
                .class("fs-board-card-meta")
                .child(text(shown.join(" · "))),
        );
    }
    root
}

/// The drawer of a `board-card` node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw_card_node(node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_card(&card_values(node)))
}

/// The drawer of a `board-column` node: the heading; the cards are its children.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw_column_node(node: &Node) -> Result<Div, SceneRefusal> {
    Ok(div().class("fs-board-column").child(
        div()
            .class("fs-board-column-heading")
            .child(text(text_of(node, "heading").unwrap_or_default())),
    ))
}

/// The drawer of a `board` node: the notice line when there is one; the columns are its children.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw_board_node(node: &Node) -> Result<Div, SceneRefusal> {
    let mut root = div().class("fs-board");
    if let Some(notice) = text_of(node, "notice") {
        root = root.child(div().class("fs-board-notice").child(text(notice)));
    }
    Ok(root)
}
