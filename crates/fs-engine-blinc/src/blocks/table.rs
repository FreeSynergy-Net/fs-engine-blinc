//! The drawer of the block `table`: static rows and columns for reading.
//!
//! Pattern: Adapter – the parts are the ones the block names (`root`, `caption`, `head`, `row`, `cell`). The node carries `caption` (displayed
//! text), `columns` (a list of nodes, each with the displayed text slot `label`) and `rows` (a list of nodes, each with `cells`, a list of
//! nodes with the slot `label`). The values hold no record: a row is only the words of its cells.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_component::table::Table;
use fs_core_engine_contract::{Node, SceneRefusal};

use super::read::{list_of, text_of};

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 5] = ["root", "caption", "head", "row", "cell"];

/// The values the node carries.
pub fn values(node: &Node) -> Table {
    Table {
        caption: text_of(node, "caption"),
        columns: list_of(node, "columns")
            .iter()
            .map(|c| text_of(c, "label").unwrap_or_default())
            .collect(),
        rows: list_of(node, "rows")
            .iter()
            .map(|row| {
                list_of(row, "cells")
                    .iter()
                    .map(|c| text_of(c, "label").unwrap_or_default())
                    .collect()
            })
            .collect(),
    }
}

/// The element of the table: the head, then one row per row of the values, each with exactly as many cells as the table has columns.
pub fn draw_values(view: &Table) -> Div {
    let mut root = div().class("fs-table").flex_col().w_full();
    if let Some(caption) = &view.caption {
        root = root.child(div().class("fs-table-caption").child(text(caption)));
    }
    let mut head = div().class("fs-table-head").flex_row().w_full().gap(2.0);
    for label in view.columns.iter().take(view.width()) {
        head = head.child(div().class("fs-table-cell").flex_grow().child(text(label)));
    }
    root = root.child(head);
    for at in 0..view.rows.len() {
        let mut row = div().class("fs-table-row").flex_row().w_full().gap(2.0);
        for cell in view.cells(at) {
            row = row.child(div().class("fs-table-cell").flex_grow().child(text(&cell)));
        }
        root = root.child(row);
    }
    root
}

/// The drawer of a scene node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw(node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_values(&values(node)))
}
