//! The column drag of a grid: while a head is dragged the grid node carries `drag-column`, `drag-x` and `drop-index` (the compositor's
//! state); the drawer shows a ghost of the head label under the pointer, a drop marker and a small preview of the head row as it looks
//! when dropped. The engine only reads the three numbers and the column nodes: the layout itself is the compositor's.
//!
//! Pattern: Value reader (the three numbers) and Builder (the elements of the drag).

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_engine::Node;

use super::read::number_of;

/// The most room the ghost takes, in logical pixels.
const GHOST_MAX: f32 = 220.0;
/// The gap between the head row and the preview strip, in logical pixels.
const PREVIEW_GAP: f32 = 6.0;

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

/// The elements of the drag over the grid: the ghost, the drop marker and the preview strip. `labels` and `widths` are per column (logical
/// pixels), `scroll` the horizontal scroll, `head` the height of the head row.
pub fn overlay(labels: &[String], widths: &[f32], scroll: f32, head: f32, drag: &Drag) -> Vec<Div> {
    if drag.column >= labels.len() {
        return Vec::new();
    }
    let order = order_after_drop(labels.len(), drag);
    let ghost_width = widths
        .get(drag.column)
        .copied()
        .unwrap_or(GHOST_MAX)
        .min(GHOST_MAX);
    let ghost = div()
        .class("fs-grid-ghost")
        .absolute()
        .left((drag.x - ghost_width / 2.0).max(0.0))
        .top(0.0)
        .w(ghost_width)
        .h(head)
        .px(2.0)
        .child(text(&labels[drag.column]));
    // the left edge of the dragged column after the drop: the widths of the columns that stand before it
    let before: f32 = order
        .iter()
        .take_while(|at| **at != drag.column)
        .map(|at| widths.get(*at).copied().unwrap_or(0.0))
        .sum();
    let marker = div()
        .class("fs-grid-drop-marker")
        .absolute()
        .left((before - scroll - 1.0).max(0.0))
        .top(0.0)
        .w(2.0)
        .h(head);
    let mut preview = div()
        .class("fs-grid-preview")
        .absolute()
        .left(8.0)
        .top(head + PREVIEW_GAP)
        .flex_row();
    for at in order {
        let mut chip = div().class("fs-grid-preview-chip").child(text(&labels[at]));
        if at == drag.column {
            chip = chip.class("fs-grid-preview-moved");
        }
        preview = preview.child(chip);
    }
    vec![ghost, marker, preview]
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
}
