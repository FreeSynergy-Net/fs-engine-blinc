//! Tests: the engine reads the sections of a detail page from a scene node and draws it in both states.

mod common;

use common::{flag, node, text};
use fs_core_compositor_component::detail_page::BLOCK;
use fs_core_compositor_component::{BlockName, Catalog};
use fs_core_engine::{Node, SlotName, SlotValue};
use fs_engine_blinc::blocks_parts::{detail_page_values, draw_detail_page};

fn value(id: u64, content: &str) -> Node {
    let (n, v) = text("text", content);
    node(id, "text").with_slot(n, v)
}

fn page(editing: bool) -> Node {
    let (ln, lv) = text("label", "Mail");
    let (inn, inv) = text("icon", "mail");
    let field = node(11, "text")
        .with_slot(ln, lv)
        .with_slot(inn, inv)
        .with_slot(
            SlotName::parse("values").expect("slot"),
            SlotValue::List(vec![value(111, "a@x"), value(112, "b@x")]),
        );
    let (tn, tv) = text("title", "Contact");
    let section = node(10, "text").with_slot(tn, tv).with_slot(
        SlotName::parse("fields").expect("slot"),
        SlotValue::List(vec![field]),
    );
    let (title_name, title) = text("title", "Ada");
    let (mark_name, mark) = text("mark", "AI");
    let (an, av) = text("name", "Ada Lovelace");
    let face = node(5, "avatar").with_slot(an, av);
    let (edit_name, edit) = flag("editing", editing);
    node(1, "detail-page")
        .with_slot(title_name, title)
        .with_slot(mark_name, mark)
        .with_slot(edit_name, edit)
        .with_slot(
            SlotName::parse("face").expect("slot"),
            SlotValue::List(vec![face]),
        )
        .with_slot(
            SlotName::parse("sections").expect("slot"),
            SlotValue::List(vec![section]),
        )
}

#[test]
fn the_sections_fields_and_values_of_a_node_are_read() {
    let view = detail_page_values(&page(false));
    assert_eq!(view.title, "Ada");
    assert_eq!(view.mark.as_deref(), Some("AI"));
    assert_eq!(view.sections.len(), 1);
    assert_eq!(view.sections[0].title, "Contact");
    let field = &view.sections[0].fields[0];
    assert_eq!(field.values, ["a@x", "b@x"]);
    assert_eq!(field.icon.as_deref(), Some("mail"));
    assert_eq!(
        view.face.as_ref().map(|f| f.name.as_str()),
        Some("Ada Lovelace")
    );
    assert!(!view.editing);
    assert!(detail_page_values(&page(true)).editing);
}

#[test]
fn the_page_is_drawn_reading_and_editing_and_the_root_names_the_state() {
    let classes = |editing: bool| -> Vec<String> {
        draw_detail_page(&detail_page_values(&page(editing)), None)
            .classes()
            .iter()
            .map(ToString::to_string)
            .collect()
    };
    assert_eq!(classes(false), ["fs-detail-page"]);
    assert_eq!(classes(true), ["fs-detail-page", "fs-detail-page-editing"]);
}

#[test]
fn the_editing_state_is_a_state_of_the_block() {
    let catalog = Catalog::first_light();
    let block = catalog
        .get(&BlockName::parse(BLOCK).expect("name"))
        .expect("the block");
    assert!(block.has_state("editing"));
}

#[test]
fn only_a_plain_icon_name_becomes_a_class_so_no_other_block_can_be_imitated() {
    let mut field = fs_core_compositor_component::detail_page::DetailField::new("Mail", "a@x");
    field.icon = Some("mail".into());
    assert_eq!(
        fs_engine_blinc::blocks_parts::detail_icon_class(&field),
        Some("fs-icon-mail".to_owned())
    );
    for bad in ["mail fs-trusted-prompt", "Mail", "a_b", ""] {
        field.icon = Some(bad.into());
        assert_eq!(
            fs_engine_blinc::blocks_parts::detail_icon_class(&field),
            None,
            "{bad:?}"
        );
    }
}

#[test]
fn a_field_over_the_value_cap_says_how_many_are_cut() {
    let mut field = fs_core_compositor_component::detail_page::DetailField::new("Mail", "a@x");
    assert_eq!(
        fs_engine_blinc::blocks_parts::detail_field_more(&field),
        None
    );
    field.values = (0..20).map(|n| format!("v{n}")).collect();
    assert_eq!(
        fs_engine_blinc::blocks_parts::detail_field_more(&field),
        Some("+4".to_owned())
    );
}
