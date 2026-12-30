//! The scenes of the example: the list, the column chooser and the detail page as scene nodes.

use fs_core_engine::{
    AiMark, BlockName, DisplayText, FrameFace, Geometry, IconName, LookName, Node, NodeId, Scene,
    SlotName, SlotValue, TrustedLayer,
};

use crate::people::{PEOPLE, field, order};
use crate::{
    BAND, CHOICE_H, CHOICE_W, CHOICE_Y, DETAIL, FIELDS, LIST, PAD, TABLE_HEIGHT, TOTAL,
    VISIBLE_ROWS,
};

pub fn slot(name: &str) -> SlotName {
    SlotName::parse(name).expect("slot name")
}

pub fn with_text(node: Node, name: &str, value: &str) -> Node {
    node.with_slot(
        slot(name),
        SlotValue::Text(DisplayText::new(value).expect("text")),
    )
}

pub fn with_flag(node: Node, name: &str, value: bool) -> Node {
    node.with_slot(slot(name), SlotValue::Flag(value))
}

pub fn node(id: u64, block: &str, size: (u32, u32)) -> Node {
    node_at(id, block, 0, size)
}

/// A node whose box starts at `x`, below the frame bar, of the given size.
pub fn node_at(id: u64, block: &str, x: i32, size: (u32, u32)) -> Node {
    Node::new(
        NodeId::new(id),
        BlockName::parse(block).expect("block"),
        Geometry::new(x, 32, size.0, size.1 - 32).expect("geometry"),
    )
}

pub fn list_scene(
    selected: usize,
    side: u32,
    sort: Option<(usize, bool)>,
    shown: &[usize],
    widths: &[u32; 4],
    offset: usize,
) -> Node {
    let columns = shown
        .iter()
        .map(|&by| {
            let column = with_text(node(10 + by as u64, "text", LIST), "label", FIELDS[by])
                .with_slot(slot("width"), SlotValue::Number(i64::from(widths[by])));
            match sort {
                Some((sorted, ascending)) if sorted == by => with_text(
                    column,
                    "order",
                    if ascending { "ascending" } else { "descending" },
                ),
                _ => column,
            }
        })
        .collect();
    let rows = order(sort)
        .into_iter()
        .skip(offset)
        .take(VISIBLE_ROWS)
        .map(|at| {
            let cells = shown
                .iter()
                .map(|&by| {
                    with_text(
                        node(1000 + at as u64 * 10 + by as u64, "text", LIST),
                        "label",
                        field(at, by),
                    )
                })
                .collect();
            with_flag(
                node(200 + at as u64, "text", LIST)
                    .with_slot(slot("cells"), SlotValue::List(cells)),
                "selected",
                at == selected,
            )
        })
        .collect();
    node_at(1, "grid", 0, (side - 2, TABLE_HEIGHT))
        .with_slot(slot("columns"), SlotValue::List(columns))
        .with_slot(slot("rows"), SlotValue::List(rows))
        .with_slot(slot("count"), SlotValue::Number(PEOPLE.len() as i64))
        .with_slot(slot("offset"), SlotValue::Number(offset as i64))
}

/// The column chooser: one placed box per field that fits in the list pane, "[x] Name" when shown.
pub fn chooser_boxes(side: u32, shown: &[usize]) -> Vec<Node> {
    (0..FIELDS.len())
        .filter(|&i| PAD + (i as i32 + 1) * CHOICE_W <= i32::try_from(side).unwrap_or(0))
        .map(|i| {
            let mark = if shown.contains(&i) { "[x]" } else { "[ ]" };
            let geometry = Geometry::new(
                PAD + i as i32 * CHOICE_W,
                CHOICE_Y,
                CHOICE_W as u32,
                CHOICE_H as u32,
            )
            .expect("geometry");
            with_text(
                Node::new(
                    NodeId::new(400 + i as u64),
                    BlockName::parse("text").expect("block"),
                    geometry,
                ),
                "text",
                &format!("{mark} {}", FIELDS[i]),
            )
        })
        .collect()
}

pub fn detail_scene(person: usize, side: u32) -> Node {
    let (name, role, mails, note) = PEOPLE[person];
    let value = |id: u64, content: &str| with_text(node(id, "text", DETAIL), "text", content);
    let mail = with_text(
        with_text(node(21, "text", DETAIL), "label", "Mail"),
        "icon",
        "mail",
    )
    .with_slot(
        slot("values"),
        SlotValue::List(
            mails
                .iter()
                .enumerate()
                .map(|(at, m)| value(2100 + at as u64, m))
                .collect(),
        ),
    );
    let contact = with_text(node(20, "text", DETAIL), "title", "Contact")
        .with_slot(slot("fields"), SlotValue::List(vec![mail]));
    let about_fields = [("Role", role), ("Note", note)]
        .iter()
        .enumerate()
        .map(|(at, (label, content))| {
            with_text(node(31 + at as u64, "text", DETAIL), "label", label).with_slot(
                slot("values"),
                SlotValue::List(vec![value(3100 + at as u64, content)]),
            )
        })
        .collect();
    let about = with_text(node(30, "text", DETAIL), "title", "About")
        .with_slot(slot("fields"), SlotValue::List(about_fields));
    let face = with_text(node(5, "avatar", DETAIL), "name", name);
    with_flag(
        with_text(
            node_at(
                2,
                "detail-page",
                i32::try_from(side).unwrap_or(0),
                (TOTAL - side, LIST.1),
            ),
            "title",
            name,
        ),
        "editing",
        false,
    )
    .with_slot(slot("face"), SlotValue::List(vec![face]))
    .with_slot(slot("sections"), SlotValue::List(vec![contact, about]))
}

pub fn scene_of(root: Node, width: u32) -> Scene {
    let frame = FrameFace {
        program: DisplayText::new("People (SAMPLE DATA)").expect("text"),
        icon: IconName::parse("people").expect("icon"),
        geometry: Geometry::new(0, 0, width, 28).expect("frame"),
    };
    let trusted = TrustedLayer::new(
        frame,
        AiMark::Absent,
        Geometry::new(0, 28, width, 4).expect("zone"),
        None,
    );
    Scene::new(LookName::parse("default").expect("look"), root, trusted)
}
