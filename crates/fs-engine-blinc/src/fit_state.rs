//! The grid nodes of the last scene drawn per target, kept so the engine can answer the best fit of a column later.
//!
//! Pattern: Value holder (a state per target behind one lock); a copy of each grid node is the only thing kept, replaced at every draw
//! and dropped with the target, so it cannot grow.

use std::collections::HashMap;
use std::sync::Mutex;

use fs_core_engine::{DrawTarget, Node, NodeId, SlotValue};

use crate::blocks::grid_fit::best_fit_width;

/// The grid nodes of the last scene of every target.
#[derive(Debug, Default)]
pub(crate) struct FitState {
    grids: Mutex<HashMap<DrawTarget, HashMap<NodeId, Node>>>,
}

impl FitState {
    /// Remembers the grid nodes of the scene just drawn for `target` (replaces the earlier ones).
    pub(crate) fn drawn(&self, target: DrawTarget, root: &Node) {
        let mut found = HashMap::new();
        collect(root, &mut found);
        lock(&self.grids).insert(target, found);
    }

    /// The best fit width of column `column` of the grid node `node` in the last scene of `target`; None when any of the three is unknown.
    /// It sees the rows the scene SENT (the window of rows the compositor gives), not the whole list. The text is measured after the lock is
    /// released: only the copy of the one node is taken under it.
    pub(crate) fn width(&self, target: DrawTarget, node: NodeId, column: u32) -> Option<u32> {
        // a node of the trusted layer never answers: a width is a length signal of text the person typed there
        if node.in_trusted_range() {
            return None;
        }
        let grid = lock(&self.grids).get(&target)?.get(&node)?.clone();
        best_fit_width(&grid, usize::try_from(column).ok()?)
    }

    pub(crate) fn forget(&self, target: DrawTarget) {
        lock(&self.grids).remove(&target);
    }
}

fn collect(node: &Node, found: &mut HashMap<NodeId, Node>) {
    // a node of the trusted layer is never kept: it never answers
    if node.id.in_trusted_range() {
        return;
    }
    if node.block.as_str() == "grid" {
        found.insert(node.id, node.clone());
    }
    for child in &node.children {
        collect(child, found);
    }
    for slot in &node.slots {
        if let SlotValue::List(items) = &slot.value {
            for item in items {
                collect(item, found);
            }
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
