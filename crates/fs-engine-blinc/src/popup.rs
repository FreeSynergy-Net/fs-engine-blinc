//! The popup lines: which classes the box of a menu entry gets when it is a line of a popup (an entry below a menu entry, or an entry
//! placed free in the window such as a context menu at the pointer) and not an entry of the menu bar.
//!
//! Pattern: Value reader – a pure function over a node and its parent.

use fs_core_engine::{MENU_BAR, MENU_ENTRY, Node};

/// The classes of the box of a line of a popup (the look gives it an opaque panel); the last line closes the panel. A line is an entry
/// below a menu entry, or an entry the compositor placed free in the window (a context menu at the pointer): any entry whose parent is not
/// the menu bar.
pub(crate) fn popup_classes(node: &Node, parent: Option<&Node>) -> Vec<&'static str> {
    let Some(parent) = parent else {
        return Vec::new();
    };
    if node.block.as_str() != MENU_ENTRY || parent.block.as_str() == MENU_BAR {
        return Vec::new();
    }
    let last = parent
        .children
        .iter()
        .rev()
        .find(|line| line.block.as_str() == MENU_ENTRY)
        .is_some_and(|line| line.id == node.id);
    if last {
        vec!["fs-popup-line", "fs-popup-last"]
    } else {
        vec!["fs-popup-line"]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fs_core_engine::{BlockName, Geometry, NodeId};

    fn node(id: u64, block: &str) -> Node {
        Node::new(
            NodeId::new(id),
            BlockName::parse(block).expect("a block name"),
            Geometry::new(0, 0, 10, 10).expect("a geometry"),
        )
    }

    fn parent_with(block: &str, lines: u64) -> Node {
        let mut parent = node(1, block);
        parent.children = (0..lines).map(|at| node(10 + at, MENU_ENTRY)).collect();
        parent
    }

    #[test]
    fn a_free_list_of_entries_is_a_popup_and_the_last_one_closes_it() {
        let parent = parent_with("app-window", 2);
        assert_eq!(
            popup_classes(&parent.children[0], Some(&parent)),
            ["fs-popup-line"]
        );
        assert_eq!(
            popup_classes(&parent.children[1], Some(&parent)),
            ["fs-popup-line", "fs-popup-last"]
        );
    }

    #[test]
    fn an_entry_of_the_menu_bar_is_no_popup_line() {
        let parent = parent_with(MENU_BAR, 2);
        assert_eq!(
            popup_classes(&parent.children[0], Some(&parent)),
            Vec::<&str>::new()
        );
    }

    #[test]
    fn an_entry_without_a_parent_or_a_block_that_is_no_entry_is_no_popup_line() {
        let parent = parent_with("app-window", 1);
        assert_eq!(popup_classes(&parent.children[0], None), Vec::<&str>::new());
        assert_eq!(
            popup_classes(&node(5, "text"), Some(&parent)),
            Vec::<&str>::new()
        );
    }
}
