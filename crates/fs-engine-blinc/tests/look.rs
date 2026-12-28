//! Tests: the default look. With the real raster the pixels prove that the menu bar and the status line are bars (not the page), that a
//! selected, a disabled and a problem variant differ from the normal one, that the lines of an open menu are an opaque panel above the
//! content, and that the same scene gives the same bytes.

mod common;

use common::{checked, flag, node, scene, text};
use fs_core_engine_contract::{
    BlockName, DrawTarget, EngineDraw, Geometry, Node, NodeId, NodeState, StateFlag,
};
use fs_engine_blinc::{BlincEngine, BlincRaster};

fn placed(id: u64, block: &str, (x, y, width, height): (i32, i32, u32, u32)) -> Node {
    Node::new(
        NodeId::new(id),
        BlockName::parse(block).expect("block"),
        Geometry::new(x, y, width, height).expect("geometry"),
    )
}

fn with_label(node: Node, words: &str) -> Node {
    let (name, value) = text("label", words);
    node.with_slot(name, value)
}

fn with_state(node: Node, flag: StateFlag) -> Node {
    node.with_state(NodeState::default().with(flag))
}

/// The PNG bytes of the scene with these children below an `app-window` root of 320 x 200, or `None` without an adapter.
fn bytes(children: Vec<Node>) -> Option<Vec<u8>> {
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
    Some(
        engine
            .draw(DrawTarget(1), checked(&scene(root)))
            .expect("a frame")
            .bytes,
    )
}

fn pixels(children: Vec<Node>) -> Option<image::RgbaImage> {
    bytes(children).map(|png| image::load_from_memory(&png).expect("a PNG").to_rgba8())
}

fn at(picture: &image::RgbaImage, x: u32, y: u32) -> [u8; 4] {
    picture.get_pixel(x, y).0
}

#[test]
fn the_menu_bar_is_a_strip_that_differs_from_the_page() {
    let bar = placed(2, "menu-bar", (0, 10, 320, 24))
        .with_child(with_label(placed(3, "menu-entry", (0, 10, 60, 24)), "File"));
    let Some(picture) = pixels(vec![bar]) else {
        return;
    };
    let page = at(&picture, 300, 150);
    assert_ne!(
        at(&picture, 300, 18),
        page,
        "the bar has its own background"
    );
    assert_ne!(
        at(&picture, 300, 33),
        at(&picture, 300, 18),
        "the bar has a bottom border"
    );
}

#[test]
fn selected_and_disabled_items_differ_from_a_normal_item() {
    let item = |id: u64, y: i32, flag: Option<StateFlag>| {
        let node = with_label(placed(id, "item", (0, y, 320, 30)), "Task");
        flag.map_or(node.clone(), |flag| with_state(node, flag))
    };
    let list = placed(2, "list", (0, 10, 320, 120))
        .with_child(item(3, 10, None))
        .with_child(item(4, 40, Some(StateFlag::Selected)))
        .with_child(item(5, 70, Some(StateFlag::Disabled)));
    let Some(picture) = pixels(vec![list]) else {
        return;
    };
    let normal = at(&picture, 300, 25);
    assert_ne!(at(&picture, 300, 55), normal, "selected has a highlight");
    assert_ne!(at(&picture, 300, 85), normal, "disabled is dimmed");
    assert_ne!(at(&picture, 300, 55), at(&picture, 300, 85));
}

#[test]
fn a_problem_status_line_has_its_own_background() {
    let line = |id: u64, y: i32, problem: bool| {
        let (name, value) = text("text", "Saved");
        let (flag_name, flag_value) = flag("problem", problem);
        placed(id, "status-line", (0, y, 320, 30))
            .with_slot(name, value)
            .with_slot(flag_name, flag_value)
    };
    let Some(picture) = pixels(vec![line(2, 20, false), line(3, 100, true)]) else {
        return;
    };
    let (info, problem) = (at(&picture, 300, 40), at(&picture, 300, 120));
    assert_ne!(info, problem);
    assert_ne!(
        info,
        at(&picture, 300, 180),
        "the info line is a bar, not the page"
    );
}

fn menu_scene(open: bool) -> Vec<Node> {
    let (name, value) = text("text", "WWWWWWWWWWWWWWWW");
    let content = placed(2, "text", (0, 50, 320, 40)).with_slot(name, value);
    let mut file = with_label(placed(4, "menu-entry", (0, 10, 60, 24)), "File");
    if open {
        file = file.with_child(placed(5, "menu-entry", (0, 34, 160, 24)));
        file = file.with_child(placed(6, "menu-entry", (0, 58, 160, 24)));
    }
    vec![
        content,
        placed(3, "menu-bar", (0, 10, 320, 24)).with_child(file),
    ]
}

#[test]
fn the_lines_of_an_open_menu_are_an_opaque_panel_above_the_content() {
    let (Some(closed), Some(open)) = (pixels(menu_scene(false)), pixels(menu_scene(true))) else {
        return;
    };
    let dark = |picture: &image::RgbaImage| {
        (4..156)
            .flat_map(|x| (62..80).map(move |y| (x, y)))
            .filter(|&(x, y)| at(picture, x, y)[0] < 128)
            .count()
    };
    assert!(
        dark(&closed) > 20,
        "the content has ink there without the menu"
    );
    assert_eq!(
        dark(&open),
        0,
        "no ink of the content shows through the panel"
    );
}

#[test]
fn the_same_scene_gives_the_same_bytes() {
    let (Some(a), Some(b)) = (bytes(menu_scene(true)), bytes(menu_scene(true))) else {
        return;
    };
    assert_eq!(a, b);
}
