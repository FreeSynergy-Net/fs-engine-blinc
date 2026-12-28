//! Tests: geometry wins. With the real raster the pixels prove that every node sits at its own rect (window-relative), that two far
//! apart nodes do not overlap, that a node at (100, 50) draws nothing at (0, 0) and that text cannot leave its rect.

mod common;

use common::{checked, node, scene, text};
use fs_core_engine_contract::{BlockName, DrawTarget, EngineDraw, Geometry, Node, NodeId};
use fs_engine_blinc::{BlincEngine, BlincRaster};

fn text_node(id: u64, words: &str, x: i32, y: i32, width: u32, height: u32) -> Node {
    let (name, value) = text("text", words);
    Node::new(
        NodeId::new(id),
        BlockName::parse("text").expect("block"),
        Geometry::new(x, y, width, height).expect("geometry"),
    )
    .with_slot(name, value)
}

/// The decoded pixels (RGBA) of the scene with these children below an `app-window` root of 320 x 200, or `None` without an adapter.
fn pixels(children: Vec<Node>) -> Option<image::RgbaImage> {
    if !BlincRaster::available() {
        assert!(
            std::env::var_os("FS_REQUIRE_GRAPHICS").is_none()
                && std::env::var_os("TEST_REQUIRE_GRAPHICS").is_none(),
            "no graphics adapter"
        );
        println!("NOT RUN: no graphics adapter");
        return None;
    }
    let mut root = node(1, "app-window");
    for child in children {
        root = root.with_child(child);
    }
    let engine = BlincEngine::new(BlincRaster);
    let frame = engine
        .draw(DrawTarget(1), checked(&scene(root)))
        .expect("a frame");
    Some(
        image::load_from_memory(&frame.bytes)
            .expect("a PNG")
            .to_rgba8(),
    )
}

/// How many pixels of the rect differ between the two pictures.
fn differing(a: &image::RgbaImage, b: &image::RgbaImage, rect: (u32, u32, u32, u32)) -> usize {
    let (x, y, width, height) = rect;
    let mut count = 0;
    for py in y..y + height {
        for px in x..x + width {
            if a.get_pixel(px, py) != b.get_pixel(px, py) {
                count += 1;
            }
        }
    }
    count
}

#[test]
fn a_node_draws_inside_its_rect_and_nothing_at_the_corner() {
    let Some(empty) = pixels(vec![]) else { return };
    let Some(one) = pixels(vec![text_node(2, "WWWW", 100, 50, 120, 24)]) else {
        return;
    };
    assert!(
        differing(&empty, &one, (100, 50, 120, 24)) > 20,
        "ink inside its rect"
    );
    assert_eq!(
        differing(&empty, &one, (0, 40, 100, 160)),
        0,
        "left of the rect"
    );
    assert_eq!(
        differing(&empty, &one, (0, 0, 320, 50)),
        0,
        "above the rect"
    );
    assert_eq!(
        differing(&empty, &one, (0, 0, 40, 40)),
        0,
        "nothing at (0, 0)"
    );
}

#[test]
fn two_far_apart_nodes_each_draw_in_their_own_rect_and_not_in_between() {
    let Some(empty) = pixels(vec![]) else { return };
    let Some(both) = pixels(vec![
        text_node(2, "AAAA", 10, 40, 80, 20),
        text_node(3, "BBBB", 200, 150, 80, 20),
    ]) else {
        return;
    };
    assert!(differing(&empty, &both, (10, 40, 80, 20)) > 20, "rect A");
    assert!(differing(&empty, &both, (200, 150, 80, 20)) > 20, "rect B");
    assert_eq!(
        differing(&empty, &both, (100, 70, 90, 70)),
        0,
        "the space between is untouched"
    );
    assert_eq!(differing(&empty, &both, (0, 0, 320, 40)), 0, "above A");
}

#[test]
fn text_longer_than_its_rect_is_clipped_at_the_rect() {
    let Some(empty) = pixels(vec![]) else { return };
    let Some(clipped) = pixels(vec![text_node(
        2,
        "WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW",
        20,
        60,
        40,
        20,
    )]) else {
        return;
    };
    assert!(differing(&empty, &clipped, (20, 60, 40, 20)) > 10);
    assert_eq!(
        differing(&empty, &clipped, (61, 60, 259, 20)),
        0,
        "right of the rect"
    );
}

#[test]
fn a_child_sits_at_its_own_rect_and_not_inside_the_flow_of_its_parent() {
    let Some(empty) = pixels(vec![]) else { return };
    // the child of a child: its rect is window-relative too
    let inner = text_node(3, "WWWW", 200, 120, 80, 20);
    let outer = text_node(2, "", 10, 10, 60, 20).with_child(inner);
    let Some(nested) = pixels(vec![outer]) else {
        return;
    };
    assert!(differing(&empty, &nested, (200, 120, 80, 20)) > 20);
    assert_eq!(differing(&empty, &nested, (0, 0, 190, 110)), 0);
}

#[test]
fn the_canvas_reaches_to_the_far_edge_of_a_root_that_sits_below_the_frame_bar() {
    if !BlincRaster::available() {
        assert!(
            std::env::var_os("FS_REQUIRE_GRAPHICS").is_none()
                && std::env::var_os("TEST_REQUIRE_GRAPHICS").is_none(),
            "no graphics adapter"
        );
        println!("NOT RUN: no graphics adapter");
        return;
    }
    // a root of 320 x 100 at y = 24 (the frame bar above it): the window is 320 x 124, not 320 x 100
    let root = Node::new(
        NodeId::new(1),
        BlockName::parse("app-window").expect("block"),
        Geometry::new(0, 24, 320, 100).expect("geometry"),
    );
    let engine = BlincEngine::new(BlincRaster);
    let frame = engine
        .draw(DrawTarget(1), checked(&scene(root)))
        .expect("a frame");
    let picture = image::load_from_memory(&frame.bytes)
        .expect("a PNG")
        .to_rgba8();
    assert_eq!((picture.width(), picture.height()), (320, 124));
}
