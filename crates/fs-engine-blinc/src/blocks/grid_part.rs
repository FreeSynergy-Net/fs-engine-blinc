//! A part a drag puts over the grid: an element and the rectangle it stands at inside the grid node.
//!
//! Pattern: Value Object – the engine places each part as a lifted shell of its OWN at that rectangle (a shell that moves with the
//! pointer is moved by its own place; Blinc keeps the place of a child of an overlay root that only changed its offset).

use blinc_layout::div::Div;

/// One part over the grid.
pub struct Part {
    /// Left, top, width and height inside the grid node, in logical pixels.
    pub rect: (f32, f32, f32, f32),
    /// The element; it fills the rectangle and sets no place of its own.
    pub element: Div,
}
