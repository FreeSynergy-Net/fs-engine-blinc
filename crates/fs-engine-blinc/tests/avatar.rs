//! Tests: the engine draws the block `avatar` from a scene node; the marks are text (the presence word, the count), the drawer uses only
//! parts of its block, a group counts the rest, and a node with no slot is a mark with a question mark.

mod common;

use common::{FakeRaster, checked, flag, node, scene, text};
use fs_core_component::avatar::{DEFAULT_SHOWN, Presence};
use fs_core_component::{BlockName, Catalog};
use fs_core_engine_contract::{DrawTarget, EngineDraw, Node, SlotName, SlotValue};
use fs_engine_blinc::BlincEngine;
use fs_engine_blinc::blocks_parts::{
    avatar_group_values, avatar_picture_name_ok, avatar_presence_of, avatar_presence_text,
    avatar_values, draw_avatar, draw_avatar_group,
};

fn person(id: u64, name: &str) -> Node {
    let (n, v) = text("name", name);
    node(id, "avatar").with_slot(n, v)
}

fn group(people: Vec<Node>, max: Option<i64>) -> Node {
    let (g, gv) = flag("group", true);
    let mut n = node(1, "avatar").with_slot(g, gv).with_slot(
        SlotName::parse("people").expect("slot"),
        SlotValue::List(people),
    );
    if let Some(max) = max {
        n = n.with_slot(
            SlotName::parse("max").expect("slot"),
            SlotValue::Number(max),
        );
    }
    n
}

#[test]
fn the_values_of_a_mark_come_from_its_slots() {
    let (p, pv) = text("picture", "ada-portrait");
    let (s, sv) = text("presence", "away");
    let view = avatar_values(&person(7, "Ada Lovelace").with_slot(p, pv).with_slot(s, sv));
    assert_eq!(view.key, "7");
    assert_eq!(view.name, "Ada Lovelace");
    assert_eq!(view.picture.as_deref(), Some("ada-portrait"));
    assert_eq!(view.presence, Some(Presence::Away));
    assert_eq!(avatar_presence_text(&view), Some("away"));
    assert_eq!(view.initials(), "AL");
}

#[test]
fn a_node_with_no_slot_is_an_empty_mark_and_an_unknown_presence_is_none() {
    let view = avatar_values(&node(1, "avatar"));
    assert_eq!(view.name, "");
    assert_eq!(view.picture, None);
    assert_eq!(view.initials(), "?");
    assert_eq!(avatar_presence_of("online"), Some(Presence::Online));
    assert_eq!(avatar_presence_of("sleeping"), None);
    let (s, sv) = text("presence", "sleeping");
    assert_eq!(
        avatar_values(&person(1, "A").with_slot(s, sv)).presence,
        None
    );
    let (p, pv) = text("picture", "");
    assert_eq!(
        avatar_values(&person(1, "A").with_slot(p, pv)).picture,
        None
    );
}

#[test]
fn a_picture_is_a_name_never_an_address_or_a_path() {
    let long = "a".repeat(65);
    for bad in [
        "https://example.org/a.png",
        "../a",
        "..",
        "dir/a",
        "a\\b",
        "file:///a",
        "file:x",
        "C:evil",
        "a b",
        " a",
        "a\n",
        "a\u{7}",
        "Ada",
        "a_b",
        "a.b",
        "-a",
        "a-",
        "a--b",
        "\u{e4}",
        "",
        long.as_str(),
    ] {
        let (p, pv) = text("picture", bad);
        assert_eq!(
            avatar_values(&person(1, "A").with_slot(p, pv)).picture,
            None,
            "{bad:?}"
        );
    }
    for good in ["ada-portrait", "a", "p2", "a-1-b"] {
        assert!(avatar_picture_name_ok(good), "{good}");
    }
    assert!(avatar_picture_name_ok(&"a".repeat(64)));
}

#[test]
fn a_group_takes_its_people_and_its_bound_from_the_node() {
    let people: Vec<Node> = (0..8).map(|n| person(10 + n, &format!("P{n}"))).collect();
    let all = avatar_group_values(&group(people.clone(), Some(3)));
    assert_eq!(all.people.len(), 8);
    assert_eq!(all.shown().len(), 3);
    assert_eq!(all.count_text().as_deref(), Some("+5"));
    let default = avatar_group_values(&group(people, None));
    assert_eq!(default.max, DEFAULT_SHOWN);
    let negative = avatar_group_values(&group(vec![person(2, "A")], Some(-4)));
    assert_eq!(negative.max, DEFAULT_SHOWN);
}

#[test]
fn a_mark_and_a_group_are_drawn() {
    let _one = draw_avatar(&avatar_values(&person(1, "Ada")));
    let _many = draw_avatar_group(&avatar_group_values(&group(vec![person(2, "A")], None)));
}

#[test]
fn the_drawer_uses_only_parts_of_its_block() {
    let catalog = Catalog::first_light();
    let block = catalog
        .get(&BlockName::parse("avatar").expect("name"))
        .expect("the block");
    for part in fs_engine_blinc::blocks_parts::AVATAR {
        assert!(block.has_part(part), "{part} is no part of the block");
    }
}

#[test]
fn an_avatar_node_and_a_group_node_are_drawn_to_a_frame() {
    let engine = BlincEngine::new(FakeRaster);
    for root in [
        person(1, "Ada"),
        group(vec![person(2, "Ada"), person(3, "Bo")], Some(1)),
    ] {
        let frame = engine
            .draw(DrawTarget(1), checked(&scene(root)))
            .expect("a frame");
        assert_eq!((frame.width, frame.height), (320, 200));
    }
}
