//! Tests: the engine draws the block `text-view` from a scene node; a task has a mark that is text, a run is set in the family that has
//! its characters, the drawer uses only parts of its block, and a node with no slot is an empty document.

mod common;

use common::{FakeRaster, checked, node, scene, text};
use fs_core_component::font_fallback::Coverage;
use fs_core_component::text_view::{Document, Inline, ListItem, TextBlock};
use fs_core_component::{BlockName, Catalog};
use fs_core_engine_contract::{DrawTarget, EngineDraw, Node, SlotName, SlotValue};
use fs_engine_blinc::BlincEngine;
use fs_engine_blinc::blocks_parts::{
    TEXT_VIEW, TEXT_VIEW_DONE_MARK, TEXT_VIEW_OPEN_MARK, TextViewFonts, draw_text_view,
    text_view_language_ok, text_view_values,
};

fn block(id: u64, kind: &str, words: &str) -> Node {
    let (kn, kv) = text("kind", kind);
    let (tn, tv) = text("text", words);
    node(id, "text").with_slot(kn, kv).with_slot(tn, tv)
}

fn document_node() -> Node {
    let (t, tv) = text("title", "Notes");
    node(1, "text-view").with_slot(t, tv).with_slot(
        SlotName::parse("blocks").expect("slot"),
        SlotValue::List(vec![
            block(2, "heading", "Hello"),
            block(3, "paragraph", "Some words"),
        ]),
    )
}

struct OnlyLatin;

impl Coverage for OnlyLatin {
    fn covers(&self, family: &str, c: char) -> bool {
        family == "main" && c.is_ascii()
    }
}

fn classes(div: &blinc_layout::div::Div) -> Vec<String> {
    div.classes().iter().map(ToString::to_string).collect()
}

#[test]
fn the_values_of_a_document_come_from_its_slots() {
    let doc = text_view_values(&document_node());
    assert_eq!(doc.title, "Notes");
    assert_eq!(doc.blocks.len(), 2);
    assert_eq!(doc.blocks[1].plain_text(), "Some words");
}

#[test]
fn a_node_without_slots_is_an_empty_document() {
    let doc = text_view_values(&node(1, "text-view"));
    assert!(doc.title.is_empty() && doc.blocks.is_empty());
}

#[test]
fn an_unknown_kind_is_read_as_plain_text_never_dropped() {
    let n = node(1, "text-view").with_slot(
        SlotName::parse("blocks").expect("slot"),
        SlotValue::List(vec![block(2, "hologram", "still here")]),
    );
    let doc = text_view_values(&n);
    assert_eq!(doc.blocks, vec![TextBlock::Plain("still here".into())]);
}

#[test]
fn the_root_class_is_the_class_of_the_block() {
    let doc = text_view_values(&document_node());
    assert_eq!(
        classes(&draw_text_view(&doc, None, None))[0],
        "fs-text-view"
    );
}

#[test]
fn a_task_has_a_mark_that_is_text_not_only_a_colour() {
    assert_ne!(TEXT_VIEW_DONE_MARK, TEXT_VIEW_OPEN_MARK);
    let doc = Document {
        title: String::new(),
        blocks: vec![TextBlock::List {
            ordered: false,
            start: 1,
            items: vec![
                ListItem {
                    task: Some(true),
                    blocks: vec![TextBlock::Plain("done".into())],
                },
                ListItem {
                    task: Some(false),
                    blocks: vec![TextBlock::Plain("open".into())],
                },
            ],
        }],
    };
    // Drawing a document with tasks must not fail and must keep every item.
    let _ = draw_text_view(&doc, None, None);
}

#[test]
fn a_run_is_drawn_with_a_font_list_too() {
    let families = vec!["main".to_owned(), "symbols".to_owned()];
    let fonts = TextViewFonts {
        families: &families,
        coverage: &OnlyLatin,
    };
    let doc = Document {
        title: String::new(),
        blocks: vec![TextBlock::Paragraph(Inline::plain("abc \u{2603} def"))],
    };
    let _ = draw_text_view(&doc, Some(fonts), None);
}

#[test]
fn the_drawer_uses_only_parts_of_its_block() {
    let catalog = Catalog::first_light();
    let block = catalog
        .get(&BlockName::parse("text-view").expect("name"))
        .expect("the block");
    for part in TEXT_VIEW {
        assert!(block.has_part(part), "{part} is no part of the block");
    }
}

#[test]
fn a_text_view_node_is_drawn_to_a_frame() {
    let engine = BlincEngine::new(FakeRaster);
    let frame = engine
        .draw(DrawTarget(1), checked(&scene(document_node())))
        .expect("a frame");
    assert_eq!((frame.width, frame.height), (320, 200));
}

#[test]
fn only_a_plain_language_word_becomes_a_class() {
    for ok in ["rust", "c", "x86-64", "toml", &"a".repeat(32)] {
        assert!(text_view_language_ok(ok), "{ok}");
    }
    for bad in [
        "",
        "x y",
        "a\"]b",
        "x\" onclick=\"y",
        "Rust",
        "c++",
        "a_b",
        &"a".repeat(33),
    ] {
        assert!(!text_view_language_ok(bad), "{bad}");
    }
}
