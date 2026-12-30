//! `fs-engine-blinc`: the 2D engine of the compositor on Blinc. It implements `EngineDraw`: it checks the scene, builds one element
//! per client node with the drawer of its block, draws the trusted layer last with its own built-in drawers and answers the frame.
//! The engine reads no record, calls no module and decides no action: a gesture goes back as a [`SceneEvent`] aimed at a node id.
//!
//! Blocks drawn today: `empty-state`, `form-field`, `board`, `board-column`, `board-card` and `text` (the blocks the cases of the first goal use); the
//! other blocks of `fs-core-component` join one by one. The raster step (element to frame) is a port ([`Raster`]); the Blinc raster
//! draws the pixels. The trusted layer (frame with the program name, the AI mark, the safe zone, the vault or door prompt) is drawn LAST
//! above the client tree with built-in drawers that no block name can reach; a layer is never dropped.
//!
//! Pattern: Adapter (scene in, Blinc element out) with a Registry of drawers found by block name.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate)]
// Every drawer has the type `Drawer` and may refuse; a drawer that cannot refuse today still returns the `Result`.
#![allow(clippy::unnecessary_wraps)]

mod blocks;
mod drawers;
mod engine;
mod fit_state;
pub mod live;
mod live_state;
mod look;
mod popup;
mod raster;
mod trusted;

pub use drawers::{Drawer, Drawers};
pub use engine::BlincEngine;
pub use live::WindowRaster;
pub use look::DEFAULT_LOOK;
pub use raster::{BlincRaster, Raster, RasterFault};

/// What the tests of the drawers need to see (the drawers themselves are found through [`Drawers`]).
pub mod blocks_parts {
    pub use crate::blocks::app_window::PARTS_USED as APP_WINDOW;
    pub use crate::blocks::avatar::{
        PARTS_USED as AVATAR, draw_group_values as draw_avatar_group, draw_values as draw_avatar,
        group_values as avatar_group_values, presence_of as avatar_presence_of,
        presence_text as avatar_presence_text, values as avatar_values,
    };
    pub use crate::blocks::board::{
        BOARD_PARTS_USED as BOARD, CARD_PARTS_USED as BOARD_CARD,
        COLUMN_PARTS_USED as BOARD_COLUMN, card_values, draw_card,
    };
    pub use crate::blocks::checklist::PARTS_USED as CHECKLIST;
    pub use crate::blocks::detail_page::{
        PARTS_USED as DETAIL_PAGE, draw_values as draw_detail_page,
        field_more as detail_field_more, icon_class as detail_icon_class,
        values as detail_page_values,
    };
    pub use crate::blocks::empty_state::PARTS_USED as EMPTY_STATE;
    pub use crate::blocks::empty_state::draw_values as draw_empty_state;
    pub use crate::blocks::form_field::{
        CHECKED_MARK as FIELD_CHECKED_MARK, DISABLED_MARK as FIELD_DISABLED_MARK,
        FOCUS_MARK as FIELD_FOCUS_MARK, PARTS_USED as FORM_FIELD,
        PLACEHOLDER_MARK as FIELD_PLACEHOLDER_MARK, PROBLEM_MARK as FIELD_PROBLEM_MARK,
        REQUIRED_MARK as FIELD_REQUIRED_MARK, UNCHECKED_MARK as FIELD_UNCHECKED_MARK,
        draw_values as draw_form_field, input_words as form_field_input,
        label_text as form_field_label, more_choices_text as form_field_more_choices,
        note_text as form_field_note, tick_of as form_field_tick, values as form_field_values,
    };
    pub use crate::blocks::gantt::{
        MILESTONE_MARK, PARTS_USED as GANTT, draw_values as draw_gantt, values as gantt_values,
    };
    pub use crate::blocks::gantt_kept::kept as gantt_kept;
    pub use crate::blocks::grid::{
        PARTS_USED as GRID, draw_values as draw_grid, values as grid_values,
    };
    pub use crate::blocks::grid_fit::best_fit_width as grid_best_fit_width;
    pub use crate::blocks::list::{
        ITEM_PARTS_USED as ITEM, Item, LIST_PARTS_USED as LIST,
        SELECTED_MARK as ITEM_SELECTED_MARK, draw_list, draw_values as draw_item, scroll_text,
        values as item_values,
    };
    pub use crate::blocks::menu::{
        BAR_PARTS_USED as MENU_BAR, ENTRY_PARTS_USED as MENU_ENTRY, MenuEntry, RULE,
        draw_bar as draw_menu_bar, draw_values as draw_menu_entry, values as menu_entry_values,
    };
    pub use crate::blocks::partial_notice::PARTS_USED as PARTIAL_NOTICE;
    pub use crate::blocks::select::{
        PARTS_USED as SELECT, draw_values as draw_select, values as select_values,
    };
    pub use crate::blocks::status_line::{
        INFO_MARK, PARTS_USED as STATUS_LINE, PROBLEM_MARK, StatusLine,
        draw_values as draw_status_line, values as status_line_values,
    };
    pub use crate::blocks::table::{
        PARTS_USED as TABLE, draw_values as draw_table, values as table_values,
    };
    pub use crate::blocks::text::{PARTS_USED as TEXT, draw_values as draw_text, style_of};
    pub use crate::blocks::workbench::PARTS_USED as WORKBENCH;
    pub use crate::trusted::surfaces as trusted_surfaces;
}
