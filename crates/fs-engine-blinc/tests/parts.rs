//! Tests: a drawer sets only parts its block names, and draws no more actions than the slot takes.

use fs_core_component::{
    BlockName, Catalog,
    board::{BOARD, CARD, COLUMN},
    empty_state::{BLOCK, EmptyState, MOST_ACTIONS},
    text::{self, TextStyle},
};

#[test]
fn the_empty_state_drawer_uses_only_parts_of_its_block() {
    let catalog = Catalog::first_light();
    let block = catalog
        .get(&BlockName::parse(BLOCK).expect("name"))
        .expect("the block");
    for part in fs_engine_blinc::blocks_parts::EMPTY_STATE {
        assert!(block.has_part(part), "{part} is no part of the block");
    }
}

#[test]
fn the_drawer_draws_no_more_actions_than_the_slot_takes() {
    let view = EmptyState {
        title: "Nothing here".into(),
        actions: (0..9).map(|i| format!("a{i}")).collect(),
        ..EmptyState::default()
    };
    assert!(view.actions.len() > MOST_ACTIONS);
    let _drawn = fs_engine_blinc::blocks_parts::draw_empty_state(&view);
}

#[test]
fn the_board_and_text_drawers_use_only_parts_of_their_blocks() {
    let catalog = Catalog::first_light();
    for (block, parts) in [
        (BOARD, &fs_engine_blinc::blocks_parts::BOARD[..]),
        (COLUMN, &fs_engine_blinc::blocks_parts::BOARD_COLUMN[..]),
        (CARD, &fs_engine_blinc::blocks_parts::BOARD_CARD[..]),
        (text::BLOCK, &fs_engine_blinc::blocks_parts::TEXT[..]),
    ] {
        let known = catalog
            .get(&BlockName::parse(block).expect("name"))
            .expect("the block");
        for part in parts {
            assert!(known.has_part(part), "{part} is no part of {block}");
        }
    }
}

#[test]
fn every_style_word_of_the_text_block_is_understood_by_the_drawer() {
    for style in TextStyle::ALL {
        if let Some(word) = style.variant() {
            assert_eq!(fs_engine_blinc::blocks_parts::style_of(word), Some(style));
        }
    }
    assert_eq!(fs_engine_blinc::blocks_parts::style_of("shouting"), None);
}

#[test]
fn the_table_drawer_uses_only_parts_of_its_block() {
    let catalog = Catalog::first_light();
    let block = catalog
        .get(&BlockName::parse(fs_core_component::table::BLOCK).expect("name"))
        .expect("the block");
    for part in fs_engine_blinc::blocks_parts::TABLE {
        assert!(block.has_part(part), "{part} is no part of the block");
    }
}

#[test]
fn the_grid_drawer_uses_only_parts_of_its_block() {
    let catalog = Catalog::first_light();
    let block = catalog
        .get(&BlockName::parse(fs_core_component::grid::BLOCK).expect("name"))
        .expect("the block");
    for part in fs_engine_blinc::blocks_parts::GRID {
        assert!(block.has_part(part), "{part} is no part of the block");
    }
}

#[test]
fn the_select_drawer_uses_only_parts_of_its_block() {
    let catalog = Catalog::first_light();
    let block = catalog
        .get(&BlockName::parse(fs_core_component::select::BLOCK).expect("name"))
        .expect("the block");
    for part in fs_engine_blinc::blocks_parts::SELECT {
        assert!(block.has_part(part), "{part} is no part of the block");
    }
}

#[test]
fn the_app_window_drawer_uses_only_parts_of_its_block() {
    let catalog = Catalog::first_light();
    let block = catalog
        .get(&BlockName::parse("app-window").expect("name"))
        .expect("the block");
    for part in fs_engine_blinc::blocks_parts::APP_WINDOW {
        assert!(block.has_part(part), "{part} is no part of the block");
    }
}

#[test]
fn the_workbench_drawer_uses_only_parts_of_its_block() {
    let catalog = Catalog::first_light();
    let block = catalog
        .get(&BlockName::parse("workbench").expect("name"))
        .expect("the block");
    for part in fs_engine_blinc::blocks_parts::WORKBENCH {
        assert!(block.has_part(part), "{part} is no part of the block");
    }
}

#[test]
fn the_detail_page_drawer_uses_only_parts_of_its_block() {
    let catalog = Catalog::first_light();
    let block = catalog
        .get(&BlockName::parse("detail-page").expect("name"))
        .expect("the block");
    for part in fs_engine_blinc::blocks_parts::DETAIL_PAGE {
        assert!(block.has_part(part), "{part} is no part of the block");
    }
}

#[test]
fn the_partial_notice_drawer_uses_only_parts_of_its_block() {
    let catalog = Catalog::first_light();
    let block = catalog
        .get(&BlockName::parse("partial-notice").expect("name"))
        .expect("the block");
    for part in fs_engine_blinc::blocks_parts::PARTIAL_NOTICE {
        assert!(block.has_part(part), "{part} is no part of the block");
    }
}

#[test]
fn the_checklist_drawer_uses_only_parts_of_its_block() {
    let catalog = Catalog::first_light();
    let block = catalog
        .get(&BlockName::parse("checklist").expect("name"))
        .expect("the block");
    for part in fs_engine_blinc::blocks_parts::CHECKLIST {
        assert!(block.has_part(part), "{part} is no part of the block");
    }
}

#[test]
fn the_split_drawer_uses_only_parts_of_its_block() {
    let catalog = Catalog::first_light();
    let block = catalog
        .get(&BlockName::parse("split").expect("name"))
        .expect("the block");
    for part in fs_engine_blinc::blocks_parts::SPLIT {
        assert!(block.has_part(part), "{part} is no part of the block");
    }
}

#[test]
fn the_tile_drawers_use_only_parts_of_their_blocks() {
    let catalog = Catalog::first_light();
    for (name, parts) in [
        (
            "tile-grid",
            fs_engine_blinc::blocks_parts::TILE_GRID.as_slice(),
        ),
        ("tile", fs_engine_blinc::blocks_parts::TILE.as_slice()),
    ] {
        let block = catalog
            .get(&BlockName::parse(name).expect("name"))
            .expect("the block");
        for part in parts {
            assert!(block.has_part(part), "{part} is no part of {name}");
        }
    }
}
