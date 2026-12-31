//! The border drag of a grid (resizing a column): while it runs the node carries `resize-column` and `resize-width` (the compositor's
//! state); the drawer shows a strong border line at the right edge of that column and a readout of its width, so the person sees how much
//! they resized while they drag.
//!
//! Pattern: Value reader (the two numbers) and Builder (the line and the readout).

use blinc_layout::div::div;
use blinc_layout::text;
use fs_core_engine::Node;

use super::grid_part::Part;
use super::read::number_of;

/// A border drag (a column being resized) in progress.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Resize {
    /// The index of the column among the column nodes whose right border is dragged.
    pub column: usize,
    /// The width the column has now, in logical pixels.
    pub width: u32,
}

/// The border drag the node carries; none unless both numbers are there.
pub fn resize_of(node: &Node) -> Option<Resize> {
    let column = usize::try_from(number_of(node, "resize-column")?).ok()?;
    let width = u32::try_from(number_of(node, "resize-width")?).ok()?;
    Some(Resize { column, width })
}

/// The width of the readout chip in logical pixels.
const READOUT_WIDTH: f32 = 64.0;

/// The elements of a border drag over the grid: the border line at the right edge of the column (the whole height of the grid) and the
/// readout of its width at the end of the head row. Both are overlay roots and are kept inside the grid node (`frame` wide and `height`
/// high), since the numbers are client data.
pub fn resize_overlay(
    widths: &[f32],
    frame: f32,
    height: f32,
    scroll: f32,
    head: f32,
    resize: &Resize,
) -> Vec<Part> {
    if resize.column >= widths.len() {
        return Vec::new();
    }
    let edge: f32 = widths.iter().take(resize.column + 1).sum::<f32>() - scroll;
    let line = div().class("fs-grid-resize-line").w(2.0).h(height);
    let readout = div()
        .class("fs-grid-resize-readout")
        .w(READOUT_WIDTH)
        .h(head)
        .px(2.0)
        .child(text(format!("{} px", resize.width)));
    vec![
        Part {
            rect: (
                (edge - 1.0).clamp(0.0, (frame - 2.0).max(0.0)),
                0.0,
                2.0,
                height,
            ),
            element: line,
        },
        Part {
            rect: (
                (edge - READOUT_WIDTH - 4.0).clamp(0.0, (frame - READOUT_WIDTH).max(0.0)),
                0.0,
                READOUT_WIDTH,
                head,
            ),
            element: readout,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_border_drag_draws_the_line_and_the_readout_and_a_missing_column_nothing() {
        let resize = Resize {
            column: 1,
            width: 120,
        };
        assert_eq!(
            resize_overlay(&[100.0; 3], 300.0, 200.0, 0.0, 28.0, &resize).len(),
            2
        );
        let missing = Resize {
            column: 5,
            width: 120,
        };
        assert!(resize_overlay(&[100.0; 3], 300.0, 200.0, 0.0, 28.0, &missing).is_empty());
    }
}
