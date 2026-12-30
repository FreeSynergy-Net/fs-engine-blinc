//! What the host told the engine about a window besides the scene: the cursor it asked for and the texts it set. The live window (the
//! engine's own event loop) reads them: it applies the cursor to the real window and hands each set text to the editor of its node.
//!
//! Pattern: Value holder (a state per target behind one lock); the engine only keeps it, the window reads it.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

use fs_core_engine::{Cursor, DrawTarget, Node, NodeId, SetText, SlotValue};

/// The cursor and the pending texts of every target.
#[derive(Debug, Default)]
pub(crate) struct LiveState {
    /// The node ids of the last scene drawn per target: a text or cursor for anything else is ignored (no growth without a bound).
    known: Mutex<HashMap<DrawTarget, HashSet<NodeId>>>,
    cursors: Mutex<HashMap<DrawTarget, Cursor>>,
    texts: Mutex<HashMap<(DrawTarget, NodeId), SetText>>,
}

impl LiveState {
    /// Remembers the nodes of the scene just drawn for `target` (replaces the earlier set; texts of nodes that left the scene are dropped).
    pub(crate) fn drawn(&self, target: DrawTarget, root: &Node) {
        let mut ids = HashSet::new();
        collect(root, &mut ids);
        lock(&self.texts).retain(|(owner, node), _| *owner != target || ids.contains(node));
        lock(&self.known).insert(target, ids);
    }

    fn is_drawn(&self, target: DrawTarget) -> bool {
        lock(&self.known).contains_key(&target)
    }

    pub(crate) fn set_cursor(&self, target: DrawTarget, cursor: Cursor) {
        // a target that was never drawn is not ours: nothing is kept (the answer is the same as for a known one)
        if self.is_drawn(target) {
            lock(&self.cursors).insert(target, cursor);
        }
    }

    pub(crate) fn cursor_of(&self, target: DrawTarget) -> Cursor {
        lock(&self.cursors)
            .get(&target)
            .copied()
            .unwrap_or_default()
    }

    /// Keeps only the latest text of a node: a newer set replaces an older one that was not taken yet.
    pub(crate) fn set_text(&self, target: DrawTarget, node: NodeId, text: SetText) {
        let known = lock(&self.known)
            .get(&target)
            .is_some_and(|ids| ids.contains(&node));
        if known {
            lock(&self.texts).insert((target, node), text);
        }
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
        lock(&self.known).remove(&target);
        lock(&self.cursors).remove(&target);
        lock(&self.texts).retain(|(owner, _), _| *owner != target);
    }
}

fn collect(node: &Node, ids: &mut HashSet<NodeId>) {
    ids.insert(node.id);
    for child in &node.children {
        collect(child, ids);
    }
    for slot in &node.slots {
        if let SlotValue::List(items) = &slot.value {
            for item in items {
                collect(item, ids);
            }
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
