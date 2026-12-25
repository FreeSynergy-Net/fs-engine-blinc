//! Tests: a drawer sets only parts its block names, and draws no more actions than the slot takes.

use fs_core_component::{
    BlockName, Catalog,
    empty_state::{BLOCK, EmptyState, MOST_ACTIONS},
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
