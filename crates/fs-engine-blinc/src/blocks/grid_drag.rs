//! The column drag of a grid: while a head is dragged the grid node carries `drag-column`, `drag-x` and `drop-index` (the compositor's
//! state); the drawer shows a slightly transparent copy of the head (the ghost) under the pointer and the head row with a gap at the place
//! the column would get (in place of the heads). The engine only reads the three numbers and the column nodes: the layout itself is the compositor's.
//!
//! Pattern: Value reader (the numbers) and Builder (the elements of the drag).

use blinc_layout::div::div;
use blinc_layout::text;
use fs_core_compositor_component::grid::{Grid, GridColumn};
use fs_core_engine::Node;

use super::grid_part::Part;
use super::grid_resize;
use super::read::number_of;

/// How much of the ghost stays inside the grid at least when the pointer is far outside it, in logical pixels.
const GHOST_MARGIN: f32 = 16.0;
/// How opaque the ghost is: a little transparent, still readable.
const GHOST_OPACITY: f32 = 0.85;

/// A column drag in progress.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drag {
    /// The index of the dragged column among the column nodes.
    pub column: usize,
    /// The RAW pointer x relative to the table, in logical pixels.
    pub x: f32,
    /// Where inside the dragged head the person took hold of it (pointer x minus the left edge of the head at the press); none: the middle.
    pub grab: Option<f32>,
    /// The number of the OTHER columns left of the pointer middle: the place the column gets if it is dropped now.
    pub drop: usize,
}

/// The drag the node carries; none unless all three numbers are there.
#[allow(clippy::cast_precision_loss)]
pub fn drag_of(node: &Node) -> Option<Drag> {
    let column = usize::try_from(number_of(node, "drag-column")?).ok()?;
    let drop = usize::try_from(number_of(node, "drop-index")?).ok()?;
    let x = number_of(node, "drag-x")? as f32;
    let grab = number_of(node, "drag-grab").map(|grab| grab as f32);
    Some(Drag {
        column,
        x,
        grab,
        drop,
    })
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

/// The left edge of the ghost: exactly where the pointer took hold (the raw pointer x minus the grab offset, the middle of the head when
/// there is none), every move. Only when the pointer is far outside the grid does a margin of the ghost stay in it (client data bound).
pub fn ghost_left(drag: &Drag, width: f32, frame: f32) -> f32 {
    let grab = drag.grab.unwrap_or(width / 2.0);
    let keep = GHOST_MARGIN.min(width);
    (drag.x - grab).clamp(keep - width, (frame - keep).max(keep - width))
}

/// The elements of the drag over the grid, bottom to top: the head row with a GAP (a free slot as wide as the dragged column) at the place
/// the column would get, and the ghost, a slightly transparent copy of the dragged head under the pointer. The row replaces the heads, so
/// it hides no data; the gap moves with the pointer. `labels` and `widths` are per column (logical pixels), `frame` the width of the grid
/// node (nothing of the drag leaves it: the pointer position is client data), `scroll` the horizontal scroll, `head` the height of the head
/// row. Both parts are placed by the engine as lifted shells of their own (Blinc paints the text of the body above the boxes of a
/// sibling, so only an overlay root really covers the real heads below).
pub fn overlay(
    labels: &[String],
    widths: &[f32],
    frame: f32,
    scroll: f32,
    head: f32,
    drag: &Drag,
) -> Vec<Part> {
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
        .flex_row();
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
    let ghost_width = width_of(drag.column);
    let ghost = div()
        .class("fs-grid-ghost")
        .w(ghost_width)
        .h(head)
        .px(2.0)
        .opacity(GHOST_OPACITY)
        .child(text(&labels[drag.column]));
    vec![
        Part {
            rect: (0.0, 0.0, frame, head),
            element: row,
        },
        Part {
            rect: (ghost_left(drag, ghost_width, frame), 0.0, ghost_width, head),
            element: ghost,
        },
    ]
}

/// The grid as it looks while a column is dragged: the columns in the order after the drop, and in the place of the dragged one an EMPTY
/// column of the same width (the gap), in the head and in every row, so the body opens the same gap as the head row.
pub fn reordered(view: &Grid, widths: &[Option<u32>], drag: &Drag) -> (Grid, Vec<Option<u32>>) {
    let order = order_after_drop(view.columns.len(), drag);
    let mut shown = view.clone();
    shown.columns = order
        .iter()
        .map(|at| {
            if *at == drag.column {
                GridColumn::new("")
            } else {
                view.columns[*at].clone()
            }
        })
        .collect();
    shown.rows = view
        .rows
        .iter()
        .map(|row| {
            let mut moved = row.clone();
            moved.cells = order
                .iter()
                .map(|at| {
                    if *at == drag.column {
                        String::new()
                    } else {
                        row.cells.get(*at).cloned().unwrap_or_default()
                    }
                })
                .collect();
            moved
        })
        .collect();
    let widths = order
        .iter()
        .map(|at| widths.get(*at).copied().flatten())
        .collect();
    (shown, widths)
}

/// The elements a column drag or a border drag puts over the grid (none when no drag runs): the state is the compositor's, the drawer only
/// shows it. `labels` and `pixels` are per column of the grid as the scene gives it, `frame` the size of the grid node.
pub fn parts(
    node: &Node,
    labels: &[String],
    pixels: &[f32],
    frame: (f32, f32),
    scroll: f32,
    head: f32,
) -> Vec<Part> {
    let mut parts = Vec::new();
    if let Some(drag) = drag_of(node) {
        parts.extend(overlay(labels, pixels, frame.0, scroll, head, &drag));
    }
    if let Some(resize) = grid_resize::resize_of(node) {
        parts.extend(grid_resize::resize_overlay(
            pixels, frame.0, frame.1, scroll, head, &resize,
        ));
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drag(column: usize, drop: usize) -> Drag {
        Drag {
            column,
            x: 0.0,
            grab: None,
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

    #[test]
    fn the_body_opens_the_same_gap_as_the_head() {
        let mut view = Grid {
            columns: ["a", "b", "c"]
                .iter()
                .map(|l| GridColumn::new(*l))
                .collect(),
            ..Grid::default()
        };
        view.rows = vec![fs_core_compositor_component::grid::GridRow {
            cells: ["1", "2", "3"].iter().map(|c| (*c).to_owned()).collect(),
            ..fs_core_compositor_component::grid::GridRow::default()
        }];
        let (shown, widths) = reordered(&view, &[Some(10), Some(20), Some(30)], &drag(0, 1));
        let heads: Vec<&str> = shown.columns.iter().map(|c| c.label.as_str()).collect();
        assert_eq!(heads, ["b", "", "c"]);
        assert_eq!(shown.rows[0].cells, ["2", "", "3"]);
        assert_eq!(widths, [Some(20), Some(10), Some(30)]);
    }

    #[test]
    fn the_ghost_sits_exactly_where_the_head_was_taken() {
        let at = |x: f32, grab: Option<f32>| Drag {
            column: 0,
            x,
            grab,
            drop: 0,
        };
        // grabbed 30 px inside the head: the left edge is the pointer minus 30 at every pointer position, also over the last column
        for x in [100.0, 333.0, 640.0, 760.0] {
            assert!(
                (ghost_left(&at(x, Some(30.0)), 200.0, 800.0) - (x - 30.0)).abs() < f32::EPSILON
            );
        }
        // no grab offset: the middle of the head under the pointer
        assert!((ghost_left(&at(400.0, None), 200.0, 800.0) - 300.0).abs() < f32::EPSILON);
        // far outside the grid a margin of the ghost stays inside it
        assert!((ghost_left(&at(5000.0, Some(30.0)), 200.0, 800.0) - 784.0).abs() < f32::EPSILON);
        assert!((ghost_left(&at(-900.0, Some(30.0)), 200.0, 800.0) - -184.0).abs() < f32::EPSILON);
    }
}
