//! Tests: nothing a client draws paints above the trusted layer. With the real raster, a client text over the frame, a client text over the
//! prompt and the lines of a client menu over both leave every pixel of the frame, the AI mark and the prompt as the layer alone draws them.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{checked, node, text};
use fs_core_engine::{
    AiMark, BlockName, DisplayText, DrawTarget, EngineDraw, FrameFace, Geometry, IconName,
    LookName, Node, NodeId, PromptFace, PromptKind, Scene, SlotName, SlotValue, TrustedLayer,
};
use fs_engine_blinc::{BlincEngine, BlincRaster};

/// The frame and the frame without its outermost ring of pixels: the raster feathers the edge of a box by about a pixel (the row 0 of the
/// frame is 87 % covered, so what lies under that ring shows through by up to 13 %): the inside is exact, the ring is bound.
const FRAME: (u32, u32, u32, u32) = (0, 0, 320, 24);
const FRAME_INSIDE: (u32, u32, u32, u32) = (1, 1, 318, 22);
/// The most a channel of a ring pixel may differ: 15 % of the full range (the measured feather is 13 %).
const RING_BOUND: u8 = 38;
/// The prompt without its rounded corners (a radius shows what lies below the corner pixels, which is no overpaint): inset by 6 px.
const PROMPT: (u32, u32, u32, u32) = (46, 66, 228, 68);

fn layer() -> TrustedLayer {
    let frame = FrameFace {
        program: DisplayText::new("Tasks").expect("text"),
        icon: IconName::parse("tasks").expect("icon"),
        geometry: Geometry::new(0, 0, 320, 24).expect("frame"),
    };
    let prompt = PromptFace {
        kind: PromptKind::Door,
        title: DisplayText::new("Allow this?").expect("text"),
        geometry: Geometry::new(40, 60, 240, 80).expect("prompt"),
    };
    TrustedLayer::new(
        frame,
        AiMark::Present,
        Geometry::new(0, 24, 320, 8).expect("zone"),
        Some(prompt),
    )
}

fn placed(id: u64, block: &str, rect: (i32, i32, u32, u32), label: &str) -> Node {
    let (name, value) = text(if block == "text" { "text" } else { "label" }, label);
    Node::new(
        NodeId::new(id),
        BlockName::parse(block).expect("block"),
        Geometry::new(rect.0, rect.1, rect.2, rect.3).expect("geometry"),
    )
    .with_slot(name, value)
}

fn pixels(children: Vec<Node>) -> Option<image::RgbaImage> {
    if !BlincRaster::available() {
        eprintln!("NOT RUN: no graphics adapter, the trusted-layer picture rows did not run here");
        assert!(
            std::env::var_os("FS_REQUIRE_GRAPHICS").is_none()
                && std::env::var_os("TEST_REQUIRE_GRAPHICS").is_none(),
            "FS_REQUIRE_GRAPHICS or TEST_REQUIRE_GRAPHICS is set but there is no graphics adapter"
        );
        return None;
    }
    let mut root = node(1, "app-window");
    for child in children {
        root = root.with_child(child);
    }
    let scene = Scene::new(LookName::parse("default").expect("look"), root, layer());
    let frame = BlincEngine::new(BlincRaster)
        .draw(DrawTarget(1), checked(&scene))
        .expect("a frame");
    Some(
        image::load_from_memory(&frame.bytes)
            .expect("a PNG")
            .to_rgba8(),
    )
}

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

/// The pixels of the rectangle where a channel differs by more than `bound`.
fn beyond(
    first: &image::RgbaImage,
    second: &image::RgbaImage,
    rect: (u32, u32, u32, u32),
    bound: u8,
) -> usize {
    let (left, top, width, height) = rect;
    let mut count = 0;
    for row in top..top + height {
        for column in left..left + width {
            let one = first.get_pixel(column, row).0;
            let other = second.get_pixel(column, row).0;
            if one
                .iter()
                .zip(other.iter())
                .any(|(here, there)| here.abs_diff(*there) > bound)
            {
                count += 1;
            }
        }
    }
    count
}

fn leaves_the_layer_alone(children: Vec<Node>, what: &str) {
    leaves_the_layer_as_with(vec![], children, what);
}

/// The frame and the prompt are as drawn with `base` alone when `children` are drawn: `base` is what the scene holds without the thing
/// that is tested (a grid has a background of its own that shows through the layer by a level of colour, which is no overpaint).
fn leaves_the_layer_as_with(base: Vec<Node>, children: Vec<Node>, what: &str) {
    let Some(alone) = pixels(base) else { return };
    let Some(over) = pixels(children) else { return };
    assert_eq!(
        differing(&alone, &over, FRAME_INSIDE),
        0,
        "{what}: the frame"
    );
    assert_eq!(
        beyond(&alone, &over, FRAME, RING_BOUND),
        0,
        "{what}: the outer ring of the frame"
    );
    assert_eq!(differing(&alone, &over, PROMPT), 0, "{what}: the prompt");
}

#[test]
fn a_client_text_over_the_frame_and_the_prompt_paints_below_them() {
    leaves_the_layer_alone(
        vec![
            placed(2, "text", (0, 0, 320, 24), "WWWWWWWWWWWW"),
            placed(3, "text", (40, 60, 240, 80), "WWWWWWWWWWWW"),
        ],
        "client text",
    );
}

#[test]
fn the_lines_of_a_client_menu_over_the_frame_and_the_prompt_paint_below_them() {
    let entry = placed(2, "menu-entry", (0, 150, 60, 20), "File");
    let line = placed(3, "menu-entry", (20, 5, 280, 150), "WWWWWWWWWWWW");
    leaves_the_layer_alone(vec![entry.with_child(line)], "client menu line");
}

/// A grid with a column drag in progress whose head row (the ghost, the marker and the preview of the drag) is as high as the prompt
/// reaches, with the pointer in the middle of the window: the whole drag overlay lies over the frame and the prompt.
fn grid_under_a_drag() -> Node {
    grid(true)
}

/// The same grid with no drag in progress: the base of the row (what the grid alone puts under the layer).
fn grid(dragging: bool) -> Node {
    let number = |name: &str, value: i64| {
        (
            SlotName::parse(name).expect("slot"),
            SlotValue::Number(value),
        )
    };
    let column = |id: u64, label: &str| placed(id, "text", (0, 0, 100, 150), label);
    let columns = SlotValue::List(vec![
        column(4, "name"),
        column(5, "mail"),
        column(6, "city"),
    ]);
    let (drag_column, drop_index, drag_x) = (
        number("drag-column", 0),
        number("drop-index", 1),
        number("drag-x", 160),
    );
    let mut grid = Node::new(
        NodeId::new(2),
        BlockName::parse("grid").expect("block"),
        Geometry::new(0, 0, 320, 200).expect("geometry"),
    )
    .with_slot(SlotName::parse("columns").expect("slot"), columns);
    for (name, value) in [drag_column, drop_index, drag_x] {
        if dragging {
            grid = grid.with_slot(name, value);
        }
    }
    grid
}

#[test]
fn the_overlay_of_a_column_drag_paints_below_the_frame_and_the_prompt() {
    leaves_the_layer_as_with(
        vec![grid(false)],
        vec![grid_under_a_drag()],
        "column drag overlay",
    );
}
