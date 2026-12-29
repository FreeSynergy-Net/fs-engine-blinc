//! Tests: the engine draws a scene of the first light, refuses a block it has no drawer for and a scene that fails the check, and
//! hands the raster the size of the root node.

mod common;

use common::{FakeRaster, checked, node, scene, text};
use fs_core_engine_contract::{ConnectionAudience, DrawTarget, EngineDraw, SceneCode};
use fs_engine_blinc::BlincEngine;

#[test]
fn an_empty_state_scene_is_drawn_at_the_size_of_its_root() {
    let engine = BlincEngine::new(FakeRaster);
    let (title_name, title) = text("title", "Nothing here");
    let root = node(1, "empty-state").with_slot(title_name, title);
    let frame = engine
        .draw(DrawTarget(1), checked(&scene(root)))
        .expect("a frame");
    assert_eq!((frame.width, frame.height), (320, 200));
}

#[test]
fn a_block_without_a_drawer_is_refused_with_its_name() {
    let engine = BlincEngine::new(FakeRaster);
    let refused = engine
        .draw(DrawTarget(1), checked(&scene(node(1, "kanban"))))
        .unwrap_err();
    assert_eq!(refused.code(), SceneCode::BlockUnsupported);
}

#[test]
fn a_trusted_block_in_the_client_tree_is_refused_before_anything_is_drawn() {
    let refused = scene(node(1, "trusted-frame"))
        .check_for(ConnectionAudience::Compositor)
        .unwrap_err();
    assert_eq!(refused.code(), SceneCode::TrustedNodeInClientTree);
}

#[test]
fn the_capabilities_name_exactly_the_registered_blocks() {
    let engine = BlincEngine::new(FakeRaster);
    let blocks: Vec<String> = engine
        .capabilities()
        .blocks
        .iter()
        .map(|b| b.as_str().to_owned())
        .collect();
    assert_eq!(
        blocks,
        [
            "app-window",
            "board",
            "board-card",
            "board-column",
            "checklist",
            "detail-page",
            "empty-state",
            "gantt",
            "grid",
            "item",
            "list",
            "menu-bar",
            "menu-entry",
            "partial-notice",
            "select",
            "split",
            "status-line",
            "table",
            "text",
            "tile",
            "tile-grid",
            "workbench"
        ]
    );
    assert_eq!(engine.deliver_client(DrawTarget(1)).len(), 0);
}

#[test]
fn two_windows_have_queues_of_their_own_and_a_forgotten_one_delivers_nothing() {
    let engine = BlincEngine::new(FakeRaster);
    let one = scene(node(1, "empty-state"));
    let two = scene(node(1, "empty-state"));
    engine.draw(DrawTarget(1), checked(&one)).expect("a frame");
    engine.draw(DrawTarget(2), checked(&two)).expect("a frame");
    assert_eq!(engine.deliver_client(DrawTarget(1)).len(), 0);
    engine.forget(DrawTarget(1));
    assert_eq!(engine.deliver_client(DrawTarget(1)).len(), 0);
    assert!(
        engine.deliver_client(DrawTarget(99)).is_empty(),
        "an unknown target is empty, not an error"
    );
    engine.forget(DrawTarget(99));
}

#[test]
fn the_trusted_events_are_answered_only_to_the_compositor() {
    let engine = BlincEngine::new(FakeRaster);
    assert!(
        engine
            .deliver_trusted(DrawTarget(1), ConnectionAudience::Compositor)
            .is_ok()
    );
    let refused = engine
        .deliver_trusted(DrawTarget(1), ConnectionAudience::Other)
        .unwrap_err();
    assert_eq!(
        refused.code(),
        SceneCode::TrustedEventsNeedCompositorAudience
    );
}

#[test]
fn a_workbench_scene_is_drawn_with_and_without_a_divider() {
    use fs_core_engine_contract::{SlotName, SlotValue};
    let engine = BlincEngine::new(FakeRaster);
    let plain = node(1, "workbench");
    let with_divider = node(1, "workbench").with_slot(
        SlotName::parse("side-width").expect("a slot name"),
        SlotValue::Number(280),
    );
    for root in [plain, with_divider] {
        let frame = engine
            .draw(DrawTarget(1), checked(&scene(root)))
            .expect("a frame");
        assert_eq!((frame.width, frame.height), (320, 200));
    }
}

#[test]
fn a_split_scene_of_three_panes_is_drawn_with_two_dividers() {
    use fs_core_engine_contract::{BlockName, Geometry, Node, NodeId};
    let engine = BlincEngine::new(FakeRaster);
    let pane = |id: u64, x: i32, width: u32| {
        Node::new(
            NodeId::new(id),
            BlockName::parse("empty-state").expect("block"),
            Geometry::new(x, 0, width, 200).expect("geometry"),
        )
    };
    let mut root = node(1, "split");
    root.children = vec![pane(2, 0, 128), pane(3, 128, 110), pane(4, 238, 82)];
    let frame = engine
        .draw(DrawTarget(1), checked(&scene(root)))
        .expect("a frame");
    assert_eq!((frame.width, frame.height), (320, 200));
}

#[test]
fn the_engine_names_its_look_and_refuses_another() {
    use fs_core_engine_contract::LookName;
    let engine = BlincEngine::new(FakeRaster);
    let looks: Vec<String> = engine
        .capabilities()
        .looks
        .iter()
        .map(|l| l.as_str().to_owned())
        .collect();
    assert_eq!(looks, ["default"]);
    let mut other = scene(node(1, "empty-state"));
    other.look = LookName::parse("night").expect("a look name");
    let refused = engine.draw(DrawTarget(1), checked(&other)).unwrap_err();
    assert_eq!(refused.code(), SceneCode::LookUnsupported);
}

#[test]
fn a_detail_page_with_a_picture_face_is_drawn_and_a_text_face_is_no_picture() {
    use fs_core_engine_contract::{PictureName, SlotName, SlotValue};
    let engine = BlincEngine::new(FakeRaster);
    let (title_name, title) = text("title", "Screenshot");
    for face in [
        SlotValue::Picture(PictureName::parse("shot-1").expect("name")),
        title.clone(),
    ] {
        let page = node(1, "detail-page")
            .with_slot(title_name.clone(), title.clone())
            .with_slot(SlotName::parse("face").expect("slot"), face);
        let frame = engine
            .draw(DrawTarget(1), checked(&scene(page)))
            .expect("a frame");
        assert_eq!((frame.width, frame.height), (320, 200));
    }
}

#[test]
fn a_tile_grid_of_two_tiles_is_drawn_with_a_face_by_name() {
    use fs_core_engine_contract::{BlockName, DisplayText, Geometry, Node, NodeId, PictureName};
    use fs_core_engine_contract::{SlotName, SlotValue};
    let engine = BlincEngine::new(FakeRaster);
    let tile = |id: u64, x: i32, face: Option<&str>| {
        let one = Node::new(
            NodeId::new(id),
            BlockName::parse("tile").expect("block"),
            Geometry::new(x, 0, 160, 160).expect("geometry"),
        )
        .with_slot(
            SlotName::parse("title").expect("slot"),
            SlotValue::Text(DisplayText::new("Window").expect("text")),
        );
        face.map_or(one.clone(), |name| {
            one.with_slot(
                SlotName::parse("face").expect("slot"),
                SlotValue::Picture(PictureName::parse(name).expect("name")),
            )
        })
    };
    let mut root = node(1, "tile-grid");
    root.children = vec![tile(2, 0, Some("shot-1")), tile(3, 160, None)];
    let frame = engine
        .draw(DrawTarget(1), checked(&scene(root)))
        .expect("a frame");
    assert_eq!((frame.width, frame.height), (320, 200));
}

#[test]
fn the_detail_page_the_notice_and_the_checklist_are_drawn() {
    use common::flag;
    use fs_core_engine_contract::{SlotName, SlotValue};
    let engine = BlincEngine::new(FakeRaster);
    let (title_name, title) = text("title", "Write the report");
    // a field with no value has no `value` slot at all (a displayed text is never empty): it is drawn with an empty value
    let field = |id: u64, label: &str, value: Option<&str>| {
        let (ln, lv) = text("label", label);
        let item = node(id, "text").with_slot(ln, lv);
        match value {
            Some(v) => {
                let (vn, vv) = text("value", v);
                item.with_slot(vn, vv)
            }
            None => item,
        }
    };
    let page = node(1, "detail-page")
        .with_slot(title_name, title)
        .with_slot(
            SlotName::parse("fields").expect("a slot name"),
            SlotValue::List(vec![
                field(11, "Due", Some("Friday")),
                field(12, "Priority", None),
            ]),
        );
    let (note_name, note) = text("text", "Some tasks are hidden");
    let notice = node(1, "partial-notice").with_slot(note_name, note);
    let item = {
        let (ln, lv) = text("label", "End the task");
        let (rn, rv) = text(
            "reason",
            "Ending a task needs the end word of the task module",
        );
        let (dn, dv) = flag("disabled", true);
        node(12, "text")
            .with_slot(ln, lv)
            .with_slot(rn, rv)
            .with_slot(dn, dv)
    };
    let list = node(1, "checklist").with_slot(
        SlotName::parse("items").expect("a slot name"),
        SlotValue::List(vec![item]),
    );
    for root in [page, notice, list] {
        let frame = engine
            .draw(DrawTarget(1), checked(&scene(root)))
            .expect("a frame");
        assert_eq!((frame.width, frame.height), (320, 200));
    }
}

#[test]
fn the_engine_reports_its_profile_from_its_data_file() {
    use fs_core_engine_contract::{Capability, Shown};
    let engine = BlincEngine::new(FakeRaster);
    let profile = engine.capabilities().profile;
    assert_eq!(profile.shows(), [Capability::RoundedCorner]);
    assert_eq!(profile.required().len(), 15);
    // glass is not shown here: it falls back to the flat look until a capability is read in the engine and set to yes
    assert_eq!(profile.resolve(Capability::BackdropBlur), Shown::Flat);
    assert_eq!(
        profile.resolve(Capability::RoundedCorner),
        Shown::As(Capability::RoundedCorner)
    );
}
