//! The Blinc drawers of the blocks of `fs-core-component`, one module per block: scene node in, element out.
//!
//! Pattern: Adapter – block values in (the engine-free part lives in `fs-core-component`), Blinc element out.

pub mod app_window;
pub mod avatar;
pub mod board;
pub mod checklist;
pub mod detail_page;
pub mod empty_state;
pub mod form_field;
pub mod gantt;
pub mod gantt_kept;
pub mod grid;
pub mod grid_drag;
pub mod grid_fit;
pub mod grid_marks;
pub mod grid_metrics;
pub mod grid_part;
pub mod grid_resize;
pub mod grid_text;
pub mod list;
pub mod menu;
pub mod partial_notice;
mod read;
pub mod scrollbar;
pub mod select;
pub mod status_line;
pub mod table;
pub mod text;
pub mod workbench;
