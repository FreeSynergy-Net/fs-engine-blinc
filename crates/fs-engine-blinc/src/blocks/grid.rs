//! The drawer of the block `grid`: rows and columns the person moves through with keys.
//!
//! Pattern: Adapter – the parts are the ones the block names (`root`, `head`, `row`, `cell`). The node carries `columns` (a list of nodes,
//! each with the displayed text slot `label`) and `rows` (a list of nodes, each with `cells`, a list of nodes with the slot `label`, and the
//! flags `selected` and `current`). The key of a row is the id of its node, never a record id.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_component::grid::{Grid, GridRow};
use fs_core_engine::{Node, SceneRefusal};

use super::read::{flag_of, list_of, text_of};

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 4] = ["root", "head", "row", "cell"];

/// The mark after the label of a column that orders the rows ascending.
pub const ASCENDING_MARK: &str = "\u{25b2}";
/// The mark after the label of a column that orders the rows descending.
pub const DESCENDING_MARK: &str = "\u{25bc}";

/// The text of a head cell: the label, and the mark of the order when the column node carries the slot `order` (`ascending` or
/// `descending`; the state is the compositor's, the drawer only shows it as text, never by colour alone).
pub fn head_text(column: &Node) -> String {
    let label = text_of(column, "label").unwrap_or_default();
    match text_of(column, "order").as_deref() {
        Some("ascending") => format!("{label} {ASCENDING_MARK}"),
        Some("descending") => format!("{label} {DESCENDING_MARK}"),
        _ => label,
    }
}

/// The values the node carries.
pub fn values(node: &Node) -> Grid {
    Grid {
        columns: list_of(node, "columns").iter().map(head_text).collect(),
        rows: list_of(node, "rows")
            .iter()
            .map(|row| GridRow {
                key: row.id.value().to_string(),
                cells: list_of(row, "cells")
                    .iter()
                    .map(|c| text_of(c, "label").unwrap_or_default())
                    .collect(),
                selected: flag_of(row, "selected"),
                current: flag_of(row, "current"),
            })
            .collect(),
    }
}

/// The element of the grid: the head, then one row per row of the values with exactly as many cells as there are columns.
pub fn draw_values(view: &Grid) -> Div {
    let mut root = div().class("fs-grid");
    let mut head = div().class("fs-grid-head");
    for label in view.columns.iter().take(view.width()) {
        head = head.child(div().class("fs-grid-cell").child(text(label)));
    }
    root = root.child(head);
    for (at, data) in view.rows.iter().enumerate() {
        let mut row = div().class("fs-grid-row");
        if data.selected {
            row = row.class("fs-grid-row-selected");
        }
        if data.current {
            row = row.class("fs-grid-row-current");
        }
        for cell in view.cells(at) {
            row = row.child(div().class("fs-grid-cell").child(text(&cell)));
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
