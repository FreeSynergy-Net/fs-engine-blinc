//! The column drag of a grid: while a head is dragged the grid node carries `drag-column`, `drag-x` and `drop-index` (the compositor's
//! state); the drawer shows a slightly transparent copy of the head (the ghost) under the pointer and the head row with a gap at the place
//! the column would get (in place of the heads). The engine only reads the three numbers and the column nodes: the layout itself is the compositor's.
//!
//! The same module shows a border drag (resizing a column): the node carries `resize-column` and `resize-width`; the drawer shows a strong
//! border line at the right edge of that column and a readout of its width, so the person sees how much they resized while they drag.
//!
//! Pattern: Value reader (the numbers) and Builder (the elements of the drag).

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_engine::Node;

use super::read::number_of;

/// The most room the ghost takes, in logical pixels.
const GHOST_MAX: f32 = 220.0;
/// How opaque the ghost is: a little transparent, still readable.
const GHOST_OPACITY: f32 = 0.85;

/// A column drag in progress.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drag {
    /// The index of the dragged column among the column nodes.
    pub column: usize,
    /// The pointer x relative to the table, in logical pixels.
    pub x: f32,
    /// The number of the OTHER columns left of the pointer middle: the place the column gets if it is dropped now.
    pub drop: usize,
}

/// The drag the node carries; none unless all three numbers are there.
#[allow(clippy::cast_precision_loss)]
pub fn drag_of(node: &Node) -> Option<Drag> {
    let column = usize::try_from(number_of(node, "drag-column")?).ok()?;
    let drop = usize::try_from(number_of(node, "drop-index")?).ok()?;
    let x = number_of(node, "drag-x")? as f32;
    Some(Drag { column, x, drop })
}

/// The order of the columns after the drop: the dragged one taken out and put in at `drop` among the others (never past the end).
pub fn order_after_drop(count: usize, drag: &Drag) -> Vec<usize> {
    if drag.column >= count {
        return (0..count).collect();
    }
    let mut order: Vec<usize> = (0..count).filter(|at| *at != drag.column).collect();
    order.insert(drag.drop.min(order.len()), drag.column);
    order
}

/// The elements of the drag over the grid, bottom to top: the head row with a GAP (a free slot as wide as the dragged column) at the place
/// the column would get, and the ghost, a slightly transparent copy of the dragged head under the pointer. The row replaces the heads, so
/// it hides no data; the gap moves with the pointer. `labels` and `widths` are per column (logical pixels), `frame` the width of the grid
/// node (nothing of the drag leaves it: the pointer position is client data), `scroll` the horizontal scroll, `head` the height of the head
/// row. Both parts are overlay roots: Blinc paints the text of the body above the boxes of a sibling, so only an overlay root really covers
/// the real heads below.
pub fn overlay(
    labels: &[String],
    widths: &[f32],
    frame: f32,
    scroll: f32,
    head: f32,
    drag: &Drag,
) -> Vec<Div> {
    if drag.column >= labels.len() {
        return Vec::new();
    }
    let width_of = |at: usize| widths.get(at).copied().unwrap_or(0.0);
    let mut row = div()
        .class("fs-grid-preview")
        .absolute()
        .left(-scroll)
        .top(0.0)
        .h(head)
        .flex_row()
        .overlay_root();
    // the order after the drop; the place of the dragged column is the gap, as wide as that column
    for at in order_after_drop(labels.len(), drag) {
        row = row.child(if at == drag.column {
            div().class("fs-grid-gap").w(width_of(at)).h(head)
        } else {
            div()
                .class("fs-grid-preview-chip")
                .w(width_of(at))
                .h(head)
                .px(2.0)
                .child(text(&labels[at]))
        });
    }
    let ghost_width = width_of(drag.column).min(GHOST_MAX).min(frame);
    let ghost = div()
        .class("fs-grid-ghost")
        .absolute()
        .left((drag.x - ghost_width / 2.0).clamp(0.0, (frame - ghost_width).max(0.0)))
        .top(0.0)
        .w(ghost_width)
        .h(head)
        .px(2.0)
        .opacity(GHOST_OPACITY)
        .overlay_root()
        .child(text(&labels[drag.column]));
    vec![row, ghost]
}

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
) -> Vec<Div> {
    if resize.column >= widths.len() {
        return Vec::new();
    }
    let edge: f32 = widths.iter().take(resize.column + 1).sum::<f32>() - scroll;
    let line = div()
        .class("fs-grid-resize-line")
        .absolute()
        .left((edge - 1.0).clamp(0.0, (frame - 2.0).max(0.0)))
        .top(0.0)
        .w(2.0)
        .h(height)
        .overlay_root();
    let readout = div()
        .class("fs-grid-resize-readout")
        .absolute()
        .left((edge - READOUT_WIDTH - 4.0).clamp(0.0, (frame - READOUT_WIDTH).max(0.0)))
        .top(0.0)
        .w(READOUT_WIDTH)
        .h(head)
        .px(2.0)
        .overlay_root()
        .child(text(&format!("{} px", resize.width)));
    vec![line, readout]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drag(column: usize, drop: usize) -> Drag {
        Drag {
            column,
            x: 0.0,
            drop,
        }
    }

    #[test]
    fn the_dragged_column_goes_to_the_place_among_the_others() {
        assert_eq!(order_after_drop(4, &drag(0, 2)), [1, 2, 0, 3]);
        assert_eq!(order_after_drop(4, &drag(3, 0)), [3, 0, 1, 2]);
        assert_eq!(order_after_drop(4, &drag(1, 1)), [0, 1, 2, 3]);
    }

    #[test]
    fn a_drop_index_past_the_end_puts_the_column_last() {
        assert_eq!(order_after_drop(3, &drag(0, 9)), [1, 2, 0]);
    }

    #[test]
    fn a_column_that_does_not_exist_changes_nothing() {
        assert_eq!(order_after_drop(3, &drag(7, 1)), [0, 1, 2]);
    }

    #[test]
    fn the_overlay_is_the_row_with_the_gap_and_the_ghost() {
        let labels: Vec<String> = ["a", "b", "c"].iter().map(|l| (*l).to_owned()).collect();
        let parts = overlay(&labels, &[100.0; 3], 300.0, 0.0, 28.0, &drag(0, 1));
        assert_eq!(parts.len(), 2);
        assert!(overlay(&labels, &[100.0; 3], 300.0, 0.0, 28.0, &drag(9, 1)).is_empty());
    }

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

    #[test]
    fn moving_the_last_column_left_and_back_right_lands_where_the_gap_is() {
        // 4 columns, the last one dragged: to the front, in the middle, and back to the end
        assert_eq!(order_after_drop(4, &drag(3, 0)), [3, 0, 1, 2]);
        assert_eq!(order_after_drop(4, &drag(3, 2)), [0, 1, 3, 2]);
        assert_eq!(order_after_drop(4, &drag(3, 3)), [0, 1, 2, 3]);
    }

    #[test]
    fn moving_a_middle_column_right_counts_the_others_without_the_dragged_one() {
        // drop = the number of OTHER columns before the gap: from column 1 one place right is drop 2, not 3
        assert_eq!(order_after_drop(4, &drag(1, 2)), [0, 2, 1, 3]);
        assert_eq!(order_after_drop(4, &drag(1, 3)), [0, 2, 3, 1]);
        assert_eq!(order_after_drop(4, &drag(0, 3)), [1, 2, 3, 0]);
    }
}
