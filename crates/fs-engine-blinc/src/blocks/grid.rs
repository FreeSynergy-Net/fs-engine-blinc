//! The drawer of the block `grid`: rows and columns the person moves through with keys.
//!
//! Pattern: Adapter – the parts are the ones the block names (`root`, `head`, `row`, `cell`). The node carries `columns` (a list of nodes,
//! each with the displayed text slot `label`) and `rows` (a list of nodes, each with `cells`, a list of nodes with the slot `label`, and the
//! flags `selected` and `current`). The key of a row is the id of its node, never a record id.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_component::grid::{Grid, GridColumn, GridRow};
use fs_core_engine::{Node, SceneRefusal};

use super::grid_drag;
use super::grid_marks::SortMarks;
use super::grid_text::{HEAD_BOLD_FACTOR, fit_label};
use super::read::{flag_of, list_of, number_of, text_of};
use super::scrollbar;

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 4] = ["root", "head", "row", "cell"];

/// The text of a head cell: the label, and the mark of the order when the column node carries the slot `order` (`ascending` or
/// `descending`; the state is the compositor's, the drawer only shows it as text, never by colour alone).
pub fn head_text(column: &Node, marks: &SortMarks) -> String {
    let label = text_of(column, "label").unwrap_or_default();
    match text_of(column, "order")
        .as_deref()
        .and_then(|order| marks.mark(order))
    {
        Some(mark) => format!("{label} {mark}"),
        None => label,
    }
}

/// The values the node carries.
pub fn values(node: &Node) -> Grid {
    let marks = SortMarks::of(node);
    Grid {
        columns: list_of(node, "columns")
            .iter()
            .map(|column| GridColumn::new(head_text(column, &marks)))
            .collect(),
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
                ..GridRow::default()
            })
            .collect(),
        ..Grid::default()
    }
}

/// The element of the grid: the head, then one row per row of the values with exactly as many cells as there are columns.
pub fn draw_values(view: &Grid) -> Div {
    draw_values_with_widths(view, &[])
}

/// The widths in logical pixels that the column nodes carry in the slot `width` (none when the node has no usable one).
pub fn column_widths(node: &Node) -> Vec<Option<u32>> {
    list_of(node, "columns")
        .iter()
        .map(|c| {
            number_of(c, "width")
                .and_then(|w| u32::try_from(w).ok())
                .filter(|w| *w > 0)
                // else the width the compositor gave the head: the scene geometry is where the head is (the hit-test of a border)
                .or_else(|| Some(c.geometry.width()).filter(|w| *w > 0))
        })
        .collect()
}

/// The padding of the table and the height of its head row in the default look (`--fs-space-large`, 28 px): the body starts below them.
/// The padding of the table (none: the cells sit at the geometry of the scene) and the height of the head row when the scene gives none.
const TABLE_PADDING: f32 = 0.0;
const HEAD_HEIGHT: f32 = 28.0;

/// The width of a column that has none of its own, in logical pixels.
pub const DEFAULT_COLUMN_WIDTH: u32 = 150;

/// The padding at each side of the label of a cell in Blinc units of 4 logical pixels (8 pixels).
const CELL_PADDING_UNITS: f32 = 2.0;
/// The padding at each side of the label of a cell in logical pixels.
pub(super) const CELL_PADDING: f32 = 8.0;
/// A cell of the given width (the default width when there is none) with its label: the label sits in an inner box with padding at
/// both sides and is cut at the real width of the cell minus both paddings, so two cells never touch.
fn cell_box(width: Option<u32>, label: &str, keep: &str, factor: f32) -> Div {
    #[allow(clippy::cast_precision_loss)]
    let wide = width.unwrap_or(DEFAULT_COLUMN_WIDTH) as f32;
    let shown = fit_label(label, keep, wide - 2.0 * CELL_PADDING, factor);
    div().class("fs-grid-cell").w(wide).child(
        div()
            .class("fs-grid-cell-text")
            .w_full()
            .px(CELL_PADDING_UNITS)
            .child(text(&shown)),
    )
}

/// A head text split into its label and the order mark that was appended to it (a space and the mark of the order, never cut).
fn split_mark<'a>(text: &'a str, marks: &SortMarks) -> (&'a str, &'a str) {
    for mark in [&marks.ascending, &marks.descending] {
        if let Some(label) = text
            .strip_suffix(mark.as_str())
            .and_then(|t| t.strip_suffix(' '))
        {
            let at = label.len();
            return (&text[..at], &text[at..]);
        }
    }
    (text, "")
}

/// The element of the grid with the widths of its columns (one per column; a missing one is the look's width).
pub fn draw_values_with_widths(view: &Grid, widths: &[Option<u32>]) -> Div {
    draw_values_scrolled(view, widths, 0.0, Heights::default(), &SortMarks::default())
}

/// The heights the scene gives the head row and the rows (none: the look's height).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Heights {
    /// The height of the head row.
    pub head: Option<f32>,
    /// The height of every row.
    pub row: Option<f32>,
}

/// The same, with the columns moved `scroll` pixels to the left under the clip of the head and of every row (the horizontal scroll) and
/// the heights the scene gives.
pub fn draw_values_scrolled(
    view: &Grid,
    widths: &[Option<u32>],
    scroll: f32,
    heights: Heights,
    marks: &SortMarks,
) -> Div {
    let width_of = |at: usize| widths.get(at).copied().flatten();
    // a negative left margin on the first cell moves all the cells of the row; the margin is in units of 4 pixels
    let shifted = |cell: Div, first: bool| if first { cell.ml(-scroll / 4.0) } else { cell };
    let mut root = div().class("fs-grid");
    let mut head = div().class("fs-grid-head");
    if let Some(high) = heights.head {
        head = head.h(high);
    }
    for (at, column) in view.columns.iter().take(view.width()).enumerate() {
        let (name, mark) = split_mark(&column.label, marks);
        head = head.child(shifted(
            cell_box(width_of(at), name, mark, HEAD_BOLD_FACTOR),
            at == 0,
        ));
    }
    root = root.child(head);
    for (at, data) in view.rows.iter().enumerate() {
        let mut row = div().class("fs-grid-row");
        if let Some(high) = heights.row {
            row = row.h(high);
        }
        if data.selected {
            row = row.class("fs-grid-row-selected");
        }
        if data.current {
            row = row.class("fs-grid-row-current");
        }
        for (column, cell) in view.cells(at).into_iter().enumerate() {
            row = row.child(shifted(
                cell_box(width_of(column), &cell, "", 1.0),
                column == 0,
            ));
        }
        root = root.child(row);
    }
    root
}

/// The elements a column drag or a border drag puts over the grid (none when no drag runs): the state is the compositor's, the drawer only
/// shows it.
#[allow(clippy::cast_precision_loss)]
fn drag_parts(
    node: &Node,
    view: &Grid,
    widths: &[Option<u32>],
    frame: (f32, f32),
    scroll: f32,
    head: f32,
) -> Vec<Div> {
    let pixels: Vec<f32> = (0..view.columns.len())
        .map(|at| {
            widths
                .get(at)
                .copied()
                .flatten()
                .unwrap_or(DEFAULT_COLUMN_WIDTH) as f32
        })
        .collect();
    let mut parts = Vec::new();
    if let Some(drag) = grid_drag::drag_of(node) {
        let labels: Vec<String> = view
            .columns
            .iter()
            .map(|column| column.label.clone())
            .collect();
        parts.extend(grid_drag::overlay(
            &labels, &pixels, frame.0, scroll, head, &drag,
        ));
    }
    if let Some(resize) = grid_drag::resize_of(node) {
        parts.extend(grid_drag::resize_overlay(
            &pixels, frame.0, frame.1, scroll, head, &resize,
        ));
    }
    parts
}

/// The drawer of a scene node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
#[allow(clippy::cast_precision_loss)]
pub fn draw(node: &Node) -> Result<Div, SceneRefusal> {
    let view = values(node);
    let widths = column_widths(node);
    // the bars belong to the table: its node geometry (head and body) is their frame; the head row stays above the vertical bar and the
    // corner square where the two bars meet is left free
    let (frame_width, frame_height) = (node.geometry.width() as f32, node.geometry.height() as f32);
    // the head and the rows are as high as the scene says (the compositor lays them out; the hit-test of a border needs the same places)
    let high = |nodes: &[Node]| {
        nodes
            .first()
            .map(|n| n.geometry.height() as f32)
            .filter(|h| *h > 0.0)
    };
    let heights = Heights {
        head: high(list_of(node, "columns")),
        row: high(list_of(node, "rows")),
    };
    let body_top = heights.head.unwrap_or(HEAD_HEIGHT);
    let total: f32 = (0..view.width())
        .map(|at| {
            widths
                .get(at)
                .copied()
                .flatten()
                .unwrap_or(DEFAULT_COLUMN_WIDTH) as f32
        })
        .sum();
    // the rows that scroll are windowed by the compositor: `count` rows in all, the first shown is `offset`
    let rows = match (number_of(node, "count"), number_of(node, "offset")) {
        (Some(count), Some(offset))
            if count > i64::try_from(view.rows.len()).unwrap_or(i64::MAX) =>
        {
            Some((count, offset))
        }
        _ => None,
    };
    // ONE visible width for the decision and for the thumb: the frame minus both paddings minus the vertical track when there is one
    let track = if rows.is_some() {
        scrollbar::TRACK
    } else {
        0.0
    };
    let visible = frame_width - 2.0 * TABLE_PADDING - track;
    let sideways = total > visible;
    // the offset never passes the end of the columns (else the columns leave the clip while the thumb stops)
    let scroll =
        (number_of(node, "scroll-x").unwrap_or(0).max(0) as f32).min((total - visible).max(0.0));
    let mut grid = draw_values_scrolled(&view, &widths, scroll, heights, &SortMarks::of(node));
    let corner = if sideways { scrollbar::TRACK } else { 0.0 };
    if let Some((count, offset)) = rows
        && let Some(bar) = scrollbar::vertical(
            count,
            offset,
            view.rows.len(),
            body_top,
            (frame_height - body_top - corner).max(0.0),
        )
    {
        grid = grid.child(bar);
    }
    if sideways
        && let Some(bar) = scrollbar::horizontal(total, scroll, visible, frame_width - track)
    {
        grid = grid.child(bar);
    }
    for part in drag_parts(
        node,
        &view,
        &widths,
        (frame_width, frame_height),
        scroll,
        body_top,
    ) {
        grid = grid.child(part);
    }
    Ok(grid)
}
