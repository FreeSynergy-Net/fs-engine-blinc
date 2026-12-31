//! The drawer of the block `grid`: rows and columns the person moves through with keys.
//!
//! Pattern: Adapter – the parts are the ones the block names (`root`, `head`, `row`, `cell`). The node carries `columns` (a list of nodes,
//! each with the displayed text slot `label`) and `rows` (a list of nodes, each with `cells`, a list of nodes with the slot `label`, and the
//! flags `selected` and `current`). The key of a row is the id of its node, never a record id.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_compositor_component::grid::{Grid, GridColumn, GridRow};
use fs_core_engine::{Node, SceneRefusal};

use super::grid_drag;
use super::grid_marks::SortMarks;
use super::grid_metrics::Metrics;
use super::grid_part::Part;
use super::grid_text::{HEAD_BOLD_FACTOR, fit_label};
use super::read::{flag_of, list_of, number_of, text_of};
use super::scrollbar;

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 11] = [
    "root",
    "head",
    "row",
    "cell",
    "scrollbar-x",
    "scrollbar-y",
    "thumb",
    "gap",
    "ghost",
    "guide",
    "readout",
];

/// The classes of the vertical and the horizontal bar (parts of the block).
const BAR_Y: scrollbar::Parts = scrollbar::Parts {
    bar: "fs-grid-scrollbar-y",
    thumb: "fs-grid-thumb",
};
const BAR_X: scrollbar::Parts = scrollbar::Parts {
    bar: "fs-grid-scrollbar-x",
    thumb: "fs-grid-thumb",
};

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
pub(super) const TABLE_PADDING: f32 = 0.0;
pub(super) const HEAD_HEIGHT: f32 = 28.0;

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

/// The drawer of a scene node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw(node: &Node) -> Result<Div, SceneRefusal> {
    let metrics = Metrics::of(node);
    // while a column is dragged the body opens the gap of the head (the columns in the order after the drop, an empty one for the dragged)
    let dragged = grid_drag::drag_of(node)
        .map(|drag| grid_drag::reordered(&metrics.view, &metrics.widths, &drag));
    let (shown, shown_widths) = dragged
        .as_ref()
        .map_or((&metrics.view, &metrics.widths), |(v, w)| (v, w));
    let mut grid = draw_values_scrolled(
        shown,
        shown_widths,
        metrics.scroll,
        metrics.heights,
        &SortMarks::of(node),
    );
    let corner = if metrics.sideways {
        scrollbar::TRACK
    } else {
        0.0
    };
    if let Some((count, offset)) = metrics.rows
        && let Some(bar) = scrollbar::vertical(
            count,
            offset,
            metrics.view.rows.len(),
            metrics.body_top,
            (metrics.frame_height - metrics.body_top - corner).max(0.0),
            BAR_Y,
        )
    {
        grid = grid.child(bar);
    }
    if metrics.sideways
        && let Some(bar) = scrollbar::horizontal(
            metrics.total,
            metrics.scroll,
            metrics.visible,
            metrics.frame_width - metrics.track,
            BAR_X,
        )
    {
        grid = grid.child(bar);
    }
    Ok(grid)
}

/// The elements a column drag or a border drag puts over the grid, each as its OWN element: the engine places every one as a lifted shell
/// of its own over the grid (like a popup), so they paint below the trusted layer; nested in the grid they would paint above it.
#[allow(clippy::cast_precision_loss)]
pub fn overlay_of(node: &Node) -> Vec<Part> {
    let metrics = Metrics::of(node);
    let pixels: Vec<f32> = (0..metrics.view.columns.len())
        .map(|at| {
            metrics
                .widths
                .get(at)
                .copied()
                .flatten()
                .unwrap_or(DEFAULT_COLUMN_WIDTH) as f32
        })
        .collect();
    let labels: Vec<String> = metrics
        .view
        .columns
        .iter()
        .map(|column| column.label.clone())
        .collect();
    grid_drag::parts(
        node,
        &labels,
        &pixels,
        (metrics.frame_width, metrics.frame_height),
        metrics.scroll,
        metrics.body_top,
    )
}
