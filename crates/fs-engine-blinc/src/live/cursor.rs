//! The cursor of a window: what the host asked for (the contract's [`Cursor`]) as the cursor style of Blinc.
//!
//! Blinc sets a cursor PER ELEMENT (the deepest hovered element that carries one wins, else its parents), so the shell of each window
//! carries the cursor the host asked for last; an element inside the window with its own cursor would win over it.
//!
//! Pattern: Adapter – the words of the contract in, the words of Blinc out.

use blinc_layout::CursorStyle;
use fs_core_engine::Cursor;

/// The Blinc cursor style for a cursor of the contract.
pub fn style_of(cursor: Cursor) -> CursorStyle {
    match cursor {
        Cursor::Default => CursorStyle::Default,
        Cursor::Pointer => CursorStyle::Pointer,
        Cursor::Text => CursorStyle::Text,
        Cursor::ResizeHorizontal => CursorStyle::ResizeEW,
        Cursor::ResizeVertical => CursorStyle::ResizeNS,
        Cursor::Grab => CursorStyle::Grab,
        Cursor::Grabbing => CursorStyle::Grabbing,
        // a word added to the contract later shows the arrow until the engine maps it
        _ => CursorStyle::Default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cursor_has_its_style() {
        assert_eq!(style_of(Cursor::Default), CursorStyle::Default);
        assert_eq!(style_of(Cursor::ResizeHorizontal), CursorStyle::ResizeEW);
        assert_eq!(style_of(Cursor::ResizeVertical), CursorStyle::ResizeNS);
        assert_eq!(style_of(Cursor::Pointer), CursorStyle::Pointer);
        assert_eq!(style_of(Cursor::Text), CursorStyle::Text);
        assert_eq!(style_of(Cursor::Grab), CursorStyle::Grab);
        assert_eq!(style_of(Cursor::Grabbing), CursorStyle::Grabbing);
    }
}
