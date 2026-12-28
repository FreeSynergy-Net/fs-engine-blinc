//! Tests of the inner pane edges of the split: relative to the frame's own area, never to the window.
//!
//! Pattern: Table of cases – each test builds the panes of one split and reads the edges.

use super::edges;
use fs_core_engine_contract::{BlockName, Geometry, Node, NodeId};

fn node(id: u64, x: i32, y: i32, width: u32, height: u32) -> Node {
    Node::new(
        NodeId::new(id),
        BlockName::parse("split").expect("block"),
        Geometry::new(x, y, width, height).expect("geometry"),
    )
}

#[test]
fn three_panes_side_by_side_have_two_edges() {
    let mut root = node(1, 0, 0, 320, 200);
    root.children = vec![
        node(2, 0, 0, 128, 200),
        node(3, 128, 0, 110, 200),
        node(4, 238, 0, 82, 200),
    ];
    assert_eq!(edges(&root), [(true, 128.0), (true, 238.0)]);
}

#[test]
fn the_edges_are_relative_to_the_frame_not_to_the_window() {
    let mut root = node(1, 40, 10, 280, 200);
    root.children = vec![node(2, 40, 10, 100, 200), node(3, 140, 10, 180, 200)];
    assert_eq!(edges(&root), [(true, 100.0)]);
}

#[test]
fn stacked_panes_have_horizontal_edges() {
    let mut root = node(1, 0, 20, 320, 180);
    root.children = vec![node(2, 0, 20, 320, 60), node(3, 0, 80, 320, 120)];
    assert_eq!(edges(&root), [(false, 60.0)]);
}

#[test]
fn no_pane_or_one_pane_has_no_edge() {
    let mut root = node(1, 0, 0, 320, 200);
    assert_eq!(edges(&root).len(), 0);
    root.children = vec![node(2, 0, 0, 320, 200)];
    assert_eq!(edges(&root).len(), 0);
}
