//! What the host told the engine about a window besides the scene: the cursor it asked for and the texts it set. The live window (the
//! engine's own event loop) reads them: it applies the cursor to the real window and hands each set text to the editor of its node.
//!
//! Pattern: Value holder (a state per target behind one lock); the engine only keeps it, the window reads it.

use std::collections::HashMap;
use std::sync::Mutex;

use fs_core_engine::{Cursor, DrawTarget, NodeId, SetText};

/// The cursor and the pending texts of every target.
#[derive(Debug, Default)]
pub(crate) struct LiveState {
    cursors: Mutex<HashMap<DrawTarget, Cursor>>,
    texts: Mutex<HashMap<(DrawTarget, NodeId), SetText>>,
}

impl LiveState {
    pub(crate) fn set_cursor(&self, target: DrawTarget, cursor: Cursor) {
        lock(&self.cursors).insert(target, cursor);
    }

    pub(crate) fn cursor_of(&self, target: DrawTarget) -> Cursor {
        lock(&self.cursors)
            .get(&target)
            .copied()
            .unwrap_or_default()
    }

    /// Keeps only the latest text of a node: a newer set replaces an older one that was not taken yet.
    pub(crate) fn set_text(&self, target: DrawTarget, node: NodeId, text: SetText) {
        lock(&self.texts).insert((target, node), text);
    }

    /// The pending texts of ONE target, in the order of the node ids; each is handed over once.
    pub(crate) fn take_texts(&self, target: DrawTarget) -> Vec<(NodeId, SetText)> {
        let mut texts = lock(&self.texts);
        let mut nodes: Vec<NodeId> = texts
            .keys()
            .filter(|(owner, _)| *owner == target)
            .map(|(_, node)| *node)
            .collect();
        nodes.sort_unstable();
        nodes
            .into_iter()
            .filter_map(|node| texts.remove(&(target, node)).map(|text| (node, text)))
            .collect()
    }

    pub(crate) fn forget(&self, target: DrawTarget) {
        lock(&self.cursors).remove(&target);
        lock(&self.texts).retain(|(owner, _), _| *owner != target);
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
