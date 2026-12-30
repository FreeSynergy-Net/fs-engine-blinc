//! The drawer of the block `grid`: rows and columns the person moves through with keys.
//!
//! Pattern: Adapter – the parts are the ones the block names (`root`, `head`, `row`, `cell`). The node carries `columns` (a list of nodes,
//! each with the displayed text slot `label`) and `rows` (a list of nodes, each with `cells`, a list of nodes with the slot `label`, and the
//! flags `selected` and `current`). The key of a row is the id of its node, never a record id.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_component::grid::{Grid, GridRow};
use fs_core_engine::{Node, SceneRefusal};

use super::read::{flag_of, list_of, number_of, text_of};
use super::scrollbar;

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
        })
        .collect()
}

/// The padding of the table and the height of its head row in the default look (`--fs-space-large`, 28 px): the body starts below them.
const TABLE_PADDING: f32 = 12.0;
const BODY_TOP: f32 = TABLE_PADDING + 28.0;

/// The width of a column that has none of its own, in logical pixels.
pub const DEFAULT_COLUMN_WIDTH: u32 = 150;

/// The padding at each side of the label of a cell in Blinc units of 4 logical pixels (8 pixels).
const CELL_PADDING_UNITS: f32 = 2.0;
/// The padding at each side of the label of a cell in logical pixels.
pub(super) const CELL_PADDING: f32 = 8.0;
/// The size of the text of a cell, as Blinc draws it without a rule of the look.
const CELL_FONT_SIZE: f32 = 14.0;
/// The head is bold: its glyphs are a little wider than the measure of the regular face says.
pub(super) const HEAD_BOLD_FACTOR: f32 = 1.08;
/// The mark that shows a cut label.
const ELLIPSIS: &str = "\u{2026}";

/// The width of `label` in logical pixels as the engine's text measure says (`factor` widens it for a bold face).
pub(super) fn measured(label: &str, factor: f32) -> f32 {
    blinc_layout::text_measure::measure_text(label, CELL_FONT_SIZE).width * factor
}

/// The label cut with an ellipsis so that it, and `keep` (a mark that is never cut, for example the order mark), fit in `room` logical
/// pixels. A label that fits is never cut; the cut happens at the real width, not at a guess.
pub fn fit_label(label: &str, keep: &str, room: f32, factor: f32) -> String {
    let keep_width = if keep.is_empty() {
        0.0
    } else {
        measured(keep, factor)
    };
    let free = room - keep_width;
    if measured(label, factor) <= free {
        return format!("{label}{keep}");
    }
    let chars: Vec<char> = label.chars().collect();
    let candidate = |length: usize| {
        let head: String = chars[..length].iter().collect();
        format!("{}{ELLIPSIS}", head.trim_end())
    };
    // the longest cut that fits, found by halving (a longer cut is never narrower): the measure runs log2(length) times, not length times
    let (mut low, mut high) = (0, chars.len());
    while low < high {
        let middle = (low + high).div_ceil(2);
        if measured(&candidate(middle), factor) <= free {
            low = middle;
        } else {
            high = middle - 1;
        }
    }
    if low > 0 {
        return format!("{}{keep}", candidate(low));
    }
    format!("{ELLIPSIS}{keep}")
}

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

/// A head text split into its label and the order mark that was appended to it (` ▲` or ` ▼`, never cut).
fn split_mark(text: &str) -> (&str, &str) {
    for mark in [ASCENDING_MARK, DESCENDING_MARK] {
        if let Some(label) = text.strip_suffix(mark).and_then(|t| t.strip_suffix(' ')) {
            let at = label.len();
            return (&text[..at], &text[at..]);
        }
    }
    (text, "")
}

/// The element of the grid with the widths of its columns (one per column; a missing one is the look's width).
pub fn draw_values_with_widths(view: &Grid, widths: &[Option<u32>]) -> Div {
    draw_values_scrolled(view, widths, 0.0)
}

/// The same, with the columns moved `scroll` pixels to the left under the clip of the head and of every row (the horizontal scroll).
pub fn draw_values_scrolled(view: &Grid, widths: &[Option<u32>], scroll: f32) -> Div {
    let width_of = |at: usize| widths.get(at).copied().flatten();
    // a negative left margin on the first cell moves all the cells of the row; the margin is in units of 4 pixels
    let shifted = |cell: Div, first: bool| if first { cell.ml(-scroll / 4.0) } else { cell };
    let mut root = div().class("fs-grid");
    let mut head = div().class("fs-grid-head");
    for (at, label) in view.columns.iter().take(view.width()).enumerate() {
        let (name, mark) = split_mark(label);
        head = head.child(shifted(
            cell_box(width_of(at), name, mark, HEAD_BOLD_FACTOR),
            at == 0,
        ));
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
#[allow(clippy::cast_precision_loss)]
pub fn draw(node: &Node) -> Result<Div, SceneRefusal> {
    let view = values(node);
    let widths = column_widths(node);
    // the bars belong to the table: its node geometry (head and body) is their frame; the head row stays above the vertical bar and the
    // corner square where the two bars meet is left free
    let (frame_width, frame_height) = (node.geometry.width() as f32, node.geometry.height() as f32);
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
    let mut grid = draw_values_scrolled(&view, &widths, scroll);
    let corner = if sideways { scrollbar::TRACK } else { 0.0 };
    if let Some((count, offset)) = rows
        && let Some(bar) = scrollbar::vertical(
            count,
            offset,
            view.rows.len(),
            BODY_TOP,
            (frame_height - BODY_TOP - corner).max(0.0),
        )
    {
        grid = grid.child(bar);
    }
    if sideways
        && let Some(bar) = scrollbar::horizontal(total, scroll, visible, frame_width - track)
    {
        grid = grid.child(bar);
    }
    Ok(grid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_that_fits_is_not_cut() {
        assert_eq!(fit_label("Name", "", 400.0, 1.0), "Name");
    }

    #[test]
    fn a_very_long_label_is_cut_at_the_room_and_keeps_its_mark() {
        let long = "x".repeat(5000);
        let shown = fit_label(&long, " \u{25b2}", 120.0, 1.08);
        assert!(shown.ends_with(" \u{25b2}"), "the order mark is never cut");
        assert!(shown.contains(ELLIPSIS));
        assert!(measured(&shown, 1.08) <= 120.0 + 1.0, "it fits the room");
        assert!(shown.len() < long.len());
    }
}
