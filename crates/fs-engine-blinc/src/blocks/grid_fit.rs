//! The best fit of a grid column: the width that shows the widest cell of the column (and its head) whole.
//!
//! Pattern: Value reader – a pure function over one grid node and the text measure of the engine. The compositor asks for it on a double
//! click on a head border and hands the number to `GridLayout::best_fit`, which clamps it to the bounds of the column.

use fs_core_engine::Node;

use super::grid::{CELL_PADDING, head_text};
use super::grid_marks::SortMarks;
use super::grid_text::{HEAD_BOLD_FACTOR, measured};
use super::read::{list_of, text_of};

/// The width in logical pixels of column number `column` (counted from 0 over the column nodes) of the grid node `node` so that nothing
/// in it is cut: the widest of the head (bold, with its order mark) and of every cell, plus the padding of both sides and the 1 px head
/// separator. None when the node has no such column.
pub fn best_fit_width(node: &Node, column: usize) -> Option<u32> {
    let head = list_of(node, "columns").get(column)?;
    let widest = list_of(node, "rows")
        .iter()
        .filter_map(|row| list_of(row, "cells").get(column))
        .map(|cell| measured(&text_of(cell, "label").unwrap_or_default(), 1.0))
        .fold(
            measured(&head_text(head, &SortMarks::of(node)), HEAD_BOLD_FACTOR),
            f32::max,
        );
    // the measure is a positive number of pixels that fits a u32 by far; the sum is rounded up so that the text never touches the border
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let width = (widest + 2.0 * CELL_PADDING + 1.0).ceil().max(0.0) as u32;
    Some(width)
}
