//! The drawers of the blocks: a scene node in, an element out.
//!
//! Pattern: Registry – found by the block name; an engine draws only the blocks it registered.

use std::collections::BTreeMap;

use blinc_layout::div::Div;
use fs_core_engine_contract::{
    BlockName, MENU_BAR, MENU_ENTRY, Node, STATUS_LINE, SceneCode, SceneRefusal, refuse,
};

use crate::blocks::{
    app_window, board, checklist, detail_page, empty_state, gantt, grid, list, menu,
    partial_notice, select, split, status_line, table, text, tile, workbench,
};

/// The drawer of one block.
pub type Drawer = fn(&Node) -> Result<Div, SceneRefusal>;

/// The registered drawers.
#[derive(Clone, Debug, Default)]
pub struct Drawers {
    by_block: BTreeMap<String, Drawer>,
}

impl Drawers {
    /// The drawers of the first light.
    pub fn first_light() -> Self {
        let mut all = Self::default();
        for (name, drawer) in [
            ("empty-state", empty_state::draw as Drawer),
            ("app-window", app_window::draw as Drawer),
            ("board", board::draw_board_node as Drawer),
            ("board-column", board::draw_column_node as Drawer),
            ("board-card", board::draw_card_node as Drawer),
            ("checklist", checklist::draw as Drawer),
            ("detail-page", detail_page::draw as Drawer),
            ("gantt", gantt::draw as Drawer),
            ("grid", grid::draw as Drawer),
            ("partial-notice", partial_notice::draw as Drawer),
            ("select", select::draw as Drawer),
            ("split", split::draw as Drawer),
            ("item", list::draw_item_node as Drawer),
            ("list", list::draw_list_node as Drawer),
            (MENU_BAR, menu::draw_bar_node as Drawer),
            (MENU_ENTRY, menu::draw_entry_node as Drawer),
            (STATUS_LINE, status_line::draw as Drawer),
            ("table", table::draw as Drawer),
            ("text", text::draw as Drawer),
            ("tile", tile::draw_tile_node as Drawer),
            ("tile-grid", tile::draw_grid_node as Drawer),
            ("workbench", workbench::draw as Drawer),
        ] {
            all.by_block.insert(name.to_owned(), drawer);
        }
        all
    }

    /// The names of the blocks that can be drawn.
    ///
    /// # Panics
    /// Never: every registered name is a block name (a test reads them).
    pub fn blocks(&self) -> Vec<BlockName> {
        self.by_block
            .keys()
            .map(|n| BlockName::parse(n).expect("a registered name is a block name"))
            .collect()
    }

    /// The element of a node.
    ///
    /// # Errors
    /// `block-unsupported` for a block with no drawer, or the refusal of the drawer.
    pub fn draw(&self, node: &Node) -> Result<Div, SceneRefusal> {
        match self.by_block.get(node.block.as_str()) {
            Some(drawer) => drawer(node),
            None => {
                Err(refuse(SceneCode::BlockUnsupported).with_text("block", node.block.as_str()))
            }
        }
    }
}
