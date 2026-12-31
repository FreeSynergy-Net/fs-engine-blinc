//! The measures of a grid node that the drawer and the overlay parts share: one place computes them.
//!
//! Pattern: Value Object – computed once from a node, read by `grid::draw` and `grid::overlay_of`.

use fs_core_compositor_component::grid::Grid;
use fs_core_engine::Node;

use super::grid::{
    DEFAULT_COLUMN_WIDTH, HEAD_HEIGHT, Heights, TABLE_PADDING, column_widths, values,
};
use super::read::{list_of, number_of};
use super::scrollbar;

/// The measures of one grid node.
pub struct Metrics {
    /// The values the node carries.
    pub view: Grid,
    /// The width of every column (none: the look's width).
    pub widths: Vec<Option<u32>>,
    /// The width of the node.
    pub frame_width: f32,
    /// The height of the node.
    pub frame_height: f32,
    /// The heights the scene gives the head and the rows.
    pub heights: Heights,
    /// Where the body starts (the height of the head).
    pub body_top: f32,
    /// The sum of the widths of all columns.
    pub total: f32,
    /// The rows in all and the first shown, when the rows scroll.
    pub rows: Option<(i64, i64)>,
    /// The width of the vertical track (none when the rows do not scroll).
    pub track: f32,
    /// The visible width of the columns.
    pub visible: f32,
    /// Do the columns reach beyond the visible width?
    pub sideways: bool,
    /// The horizontal offset, never past the end of the columns.
    pub scroll: f32,
}

impl Metrics {
    /// The measures of a node.
    #[allow(clippy::cast_precision_loss)]
    pub fn of(node: &Node) -> Self {
        let view = values(node);
        let widths = column_widths(node);
        let (frame_width, frame_height) =
            (node.geometry.width() as f32, node.geometry.height() as f32);
        // the head and the rows are as high as the scene says (the compositor lays them out; the hit-test of a border needs the same)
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
        // ONE visible width for the decision and for the thumb
        let track = if rows.is_some() {
            scrollbar::TRACK
        } else {
            0.0
        };
        let visible = frame_width - 2.0 * TABLE_PADDING - track;
        let scroll = (number_of(node, "scroll-x").unwrap_or(0).max(0) as f32)
            .min((total - visible).max(0.0));
        Self {
            view,
            widths,
            frame_width,
            frame_height,
            heights,
            body_top,
            total,
            rows,
            track,
            visible,
            sideways: total > visible,
            scroll,
        }
    }
}
