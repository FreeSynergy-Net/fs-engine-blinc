//! The drawer of the block `grid`: rows and columns the person moves through with keys.
//!
//! Pattern: Adapter – the parts are the ones the block names (`root`, `head`, `row`, `cell`). The node carries `columns` (a list of nodes,
//! each with the displayed text slot `label`) and `rows` (a list of nodes, each with `cells`, a list of nodes with the slot `label`, and the
//! flags `selected` and `current`, and the optional text slots `mark` and `glyph`). A column node may also carry the text `id`, the flag
//! `sortable`, the text `order` (`ascending` or `descending`), and the numbers `rank`, `width` (fixed pixels) and `share`. The grid node may carry
//! the flags `headless` and `cells-hold` and the numbers `count` and `offset` (a page of a longer list: a position line is drawn). The key of a
//! row is the id of its node, never a record id.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_component::grid::{ColumnWidth, Grid, GridColumn, GridRow, SortOrder};
use fs_core_engine_contract::{Node, SceneRefusal};

use super::read::{flag_of, list_of, number_of, text_of};

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 8] = [
    "root", "head", "sort", "row", "cell", "mark", "glyph", "position",
];

/// The mark of a head sorted smallest first (a glyph, so the order does not rest on colour).
pub const ASCENDING_MARK: &str = "\u{25b2}";
/// The mark of a head sorted largest first.
pub const DESCENDING_MARK: &str = "\u{25bc}";
/// The mark of a head that can sort and is not sorted now.
pub const SORTABLE_MARK: &str = "\u{2195}";

/// The values the node carries; a missing slot is an empty list, no count and no mark.
pub fn values(node: &Node) -> Grid {
    Grid {
        columns: list_of(node, "columns")
            .iter()
            .map(|c| GridColumn {
                id: text_of(c, "id"),
                label: text_of(c, "label").unwrap_or_default(),
                sortable: flag_of(c, "sortable"),
                order: text_of(c, "order").and_then(|w| SortOrder::from_word(&w)),
                rank: number_of(c, "rank").and_then(|n| u8::try_from(n).ok()),
                width: width_of(c),
            })
            .collect(),
        rows: list_of(node, "rows")
            .iter()
            .map(|row| GridRow {
                key: row.id.value().to_string(),
                cells: list_of(row, "cells")
                    .iter()
                    .map(|c| text_of(c, "label").unwrap_or_default())
                    .collect(),
                mark: text_of(row, "mark"),
                glyph: text_of(row, "glyph"),
                selected: flag_of(row, "selected"),
                current: flag_of(row, "current"),
            })
            .collect(),
        headless: flag_of(node, "headless"),
        cells_hold: flag_of(node, "cells-hold"),
        count: number_of(node, "count").and_then(|n| usize::try_from(n).ok()),
        offset: number_of(node, "offset")
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(0),
    }
}

/// The room a column node asks for: `width` (fixed logical pixels) wins over `share` (a weight); neither is the room its words need.
fn width_of(column: &Node) -> ColumnWidth {
    let whole = |slot: &str| number_of(column, slot).and_then(|n| u16::try_from(n).ok());
    match (whole("width"), whole("share")) {
        (Some(pixels), _) => ColumnWidth::Fixed(pixels),
        (None, Some(weight)) => ColumnWidth::Share(weight),
        (None, None) => ColumnWidth::Auto,
    }
}

/// Gives a cell element the room its column asks for.
fn sized(cell: Div, width: ColumnWidth) -> Div {
    match width {
        ColumnWidth::Auto => cell,
        ColumnWidth::Fixed(pixels) => cell.w(f32::from(pixels)),
        ColumnWidth::Share(weight) => cell.flex_grow_value(f32::from(weight)),
    }
}

/// The text of the sort mark of a head: the order as a glyph, with the rank when more than one column is sorted, or the quiet mark of a
/// head that can sort; none for a plain head.
pub fn sort_text(column: &GridColumn, sorted: usize) -> Option<String> {
    let mark = match column.order {
        Some(SortOrder::Ascending) => ASCENDING_MARK,
        Some(SortOrder::Descending) => DESCENDING_MARK,
        None if column.sortable => return Some(SORTABLE_MARK.to_owned()),
        None => return None,
    };
    Some(match column.rank {
        Some(rank) if sorted > 1 => format!("{mark}{rank}"),
        _ => mark.to_owned(),
    })
}

/// The position line of a page of a longer list (`3-5/12`), when the values say a count and the page has rows inside the list.
pub fn position_text(view: &Grid) -> Option<String> {
    let (first, last, count) = view.window()?;
    Some(format!("{first}-{last}/{count}"))
}

/// The element of the grid: the head, then one row per row of the values with exactly as many cells as there are columns, then the position line
/// when the list is a page.
pub fn draw_values(view: &Grid) -> Div {
    let mut root = div().class("fs-grid");
    if view.cells_hold {
        root = root.class("fs-grid-cells-hold");
    }
    if !view.headless {
        let sorted = view.sorted();
        let mut head = div().class("fs-grid-head");
        for column in view.columns.iter().take(view.width()) {
            let mut cell = div().class("fs-grid-cell").child(text(&column.label));
            if let Some(mark) = sort_text(column, sorted) {
                cell = cell.child(div().class("fs-grid-sort").child(text(mark)));
            }
            head = head.child(sized(cell, column.width));
        }
        root = root.child(head);
    }
    for (at, data) in view.rows.iter().enumerate() {
        let mut row = div().class("fs-grid-row");
        if data.selected {
            row = row.class("fs-grid-row-selected");
        }
        if data.current {
            row = row.class("fs-grid-row-current");
        }
        // only a checked name reaches a class: a client string never names a style of another surface
        if let Some(glyph) = data.glyph_name() {
            row = row.child(
                div()
                    .class("fs-grid-glyph")
                    .class(format!("fs-glyph-{glyph}")),
            );
        }
        if let Some(mark) = &data.mark {
            row = row.child(div().class("fs-grid-mark").child(text(mark)));
        }
        for (column, cell) in view.cells(at).into_iter().enumerate() {
            let shown = div().class("fs-grid-cell").child(text(&cell));
            let width = view
                .columns
                .get(column)
                .map_or(ColumnWidth::Auto, |c| c.width);
            row = row.child(sized(shown, width));
        }
        root = root.child(row);
    }
    if let Some(line) = position_text(view) {
        root = root.child(div().class("fs-grid-position").child(text(line)));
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
