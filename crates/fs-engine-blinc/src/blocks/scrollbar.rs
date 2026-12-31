//! The scroll bar of the drawers: a visible track with a thumb whose size is the visible share, shown without hovering.
//!
//! Pattern: Adapter – the rows and columns that scroll are WINDOWED by the compositor (`count`, `offset`, `scroll-x`), so Blinc never
//! scrolls the content and its own scroll widget does not apply; this helper only draws the position. One helper for every drawer
//! (grid today; list, text view and detail page use it instead of a position line of their own).

use blinc_layout::div::{Div, div};

/// The width of the track in logical pixels.
pub const TRACK: f32 = 10.0;
/// The shortest a thumb is drawn, so it can always be seen and grabbed.
pub const MIN_THUMB: f32 = 16.0;

/// The start and the length of the thumb on a track of `track` pixels when `visible` of `total` units show from `offset`.
/// None when everything is visible (no bar).
pub fn thumb(total: f64, offset: f64, visible: f64, track: f32) -> Option<(f32, f32)> {
    if total <= 0.0 || visible >= total || track <= 0.0 {
        return None;
    }
    let share = (visible / total).clamp(0.0, 1.0);
    #[allow(clippy::cast_possible_truncation)]
    let len = ((f64::from(track) * share) as f32).clamp(MIN_THUMB.min(track), track);
    let room = f64::from(track - len);
    let moved = (offset / (total - visible)).clamp(0.0, 1.0);
    #[allow(clippy::cast_possible_truncation)]
    let start = (room * moved) as f32;
    Some((start, len))
}

/// The classes a bar sets besides the generic ones: the part of its block that it is (the grid names `scrollbar-y`, `scrollbar-x`, `thumb`).
#[derive(Clone, Copy)]
pub struct Parts {
    /// The class of the bar.
    pub bar: &'static str,
    /// The class of the thumb.
    pub thumb: &'static str,
}

/// The vertical bar at the right edge of a table, starting `top` pixels below its top (under the head) and `height` pixels long, showing `shown` of `count` rows from `offset`.
#[allow(clippy::cast_precision_loss)]
pub fn vertical(
    count: i64,
    offset: i64,
    shown: usize,
    top: f32,
    height: f32,
    parts: Parts,
) -> Option<Div> {
    let (start, len) = thumb(count as f64, offset as f64, shown as f64, height)?;
    Some(
        div()
            .class("fs-scrollbar")
            .class(parts.bar)
            .absolute()
            .right(0.0)
            .top(top)
            .w(TRACK)
            .h(height)
            .child(
                div()
                    .class("fs-scrollbar-thumb")
                    .class(parts.thumb)
                    .absolute()
                    .left(2.0)
                    .top(start)
                    .w(TRACK - 4.0)
                    .h(len),
            ),
    )
}

/// The horizontal bar at the bottom edge of a pane of `width` pixels showing `visible` of `total` pixels from `scroll`.
pub fn horizontal(total: f32, scroll: f32, visible: f32, width: f32, parts: Parts) -> Option<Div> {
    let (start, len) = thumb(
        f64::from(total),
        f64::from(scroll),
        f64::from(visible),
        width,
    )?;
    Some(
        div()
            .class("fs-scrollbar")
            .class(parts.bar)
            .absolute()
            .left(0.0)
            .bottom(0.0)
            .w(width)
            .h(TRACK)
            .child(
                div()
                    .class("fs-scrollbar-thumb")
                    .class(parts.thumb)
                    .absolute()
                    .top(2.0)
                    .left(start)
                    .w(len)
                    .h(TRACK - 4.0),
            ),
    )
}
