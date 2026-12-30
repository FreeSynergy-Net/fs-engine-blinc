//! First window of a people program in the live Blinc window, all SAMPLE DATA, no host: the list of people on the left (a `grid`;
//! a press on a row selects it) and the detail page of the selected person on the right (`detail-page` with avatar, sections, fields).
//! The rows are hit-tested here against the fixed row height of the default look (`.fs-grid-head` and `.fs-grid-row` are 28 px high,
//! below the 8 px of the trusted band); the engine has no hit-test of its own yet (card in the CHECKLIST).
//! Start it in your own desktop session: `bash /srv/FreeSynergy/.scratch/c14/start-people-window.sh`.

use fs_core_engine_contract::{
    AiMark, BlockName, CheckedScene, ConnectionAudience, DisplayText, DrawTarget, EngineDraw,
    FrameFace, Geometry, Gesture, IconName, LookName, Node, NodeId, RawInput, Scene, SlotName,
    SlotValue, TrustedLayer,
};
use fs_engine_blinc::live::{LiveHost, LiveWindow, Presenting, WindowConfig, desktop_size};
use fs_engine_blinc::{BlincEngine, WindowRaster};

const LIST: (u32, u32) = (340, 420);
const DETAIL: (u32, u32) = (440, 420);
const BAND: i32 = 32;
const LINE: i32 = 28;
/// The inner padding of the grid in the default look (`--fs-space-large`).
const PAD: i32 = 12;

/// Sample people: name, role, mail addresses, note.
const PEOPLE: [(&str, &str, &[&str], &str); 6] = [
    (
        "Ada Lovelace",
        "Mathematician",
        &["ada@example.org", "countess@example.org"],
        "wrote the first program",
    ),
    (
        "Grace Hopper",
        "Admiral",
        &["grace@example.org"],
        "found the first bug",
    ),
    (
        "Alan Turing",
        "Logician",
        &["alan@example.org"],
        "asked if machines think",
    ),
    (
        "Margaret Hamilton",
        "Engineer",
        &["margaret@example.org"],
        "led the flight software",
    ),
    (
        "Edsger Dijkstra",
        "Scientist",
        &["edsger@example.org"],
        "shortest paths",
    ),
    (
        "Katherine Johnson",
        "Mathematician",
        &["katherine@example.org"],
        "computed the orbits",
    ),
];

fn slot(name: &str) -> SlotName {
    SlotName::parse(name).expect("slot name")
}

fn with_text(node: Node, name: &str, value: &str) -> Node {
    node.with_slot(
        slot(name),
        SlotValue::Text(DisplayText::new(value).expect("text")),
    )
}

fn with_flag(node: Node, name: &str, value: bool) -> Node {
    node.with_slot(slot(name), SlotValue::Flag(value))
}

fn node(id: u64, block: &str, size: (u32, u32)) -> Node {
    node_at(id, block, 0, size)
}

/// A node whose box starts at `x`, below the frame bar, of the given size.
fn node_at(id: u64, block: &str, x: i32, size: (u32, u32)) -> Node {
    Node::new(
        NodeId::new(id),
        BlockName::parse(block).expect("block"),
        Geometry::new(x, 32, size.0, size.1 - 32).expect("geometry"),
    )
}

fn list_scene(selected: usize) -> Node {
    let columns = ["Name", "Role"]
        .iter()
        .enumerate()
        .map(|(at, label)| with_text(node(10 + at as u64, "text", LIST), "label", label))
        .collect();
    let rows = PEOPLE
        .iter()
        .enumerate()
        .map(|(at, person)| {
            let cells = [person.0, person.1]
                .iter()
                .enumerate()
                .map(|(c, label)| {
                    with_text(
                        node(1000 + at as u64 * 10 + c as u64, "text", LIST),
                        "label",
                        label,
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
    node_at(1, "grid", 0, LIST)
        .with_slot(slot("columns"), SlotValue::List(columns))
        .with_slot(slot("rows"), SlotValue::List(rows))
}

fn detail_scene(person: usize) -> Node {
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
            node_at(2, "detail-page", i32::try_from(LIST.0).unwrap_or(0), DETAIL),
            "title",
            name,
        ),
        "editing",
        false,
    )
    .with_slot(slot("face"), SlotValue::List(vec![face]))
    .with_slot(slot("sections"), SlotValue::List(vec![contact, about]))
}

fn scene_of(root: Node, width: u32) -> Scene {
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

struct People {
    engine: BlincEngine<WindowRaster>,
    selected: usize,
    list: Option<DrawTarget>,
}

impl People {
    fn draw(&self, target: DrawTarget, root: Node, width: u32) -> Result<(), String> {
        let scene = scene_of(root, width);
        let checked: CheckedScene<'_> = scene
            .check_for(ConnectionAudience::Compositor)
            .map_err(|why| format!("the scene is refused: {why:?}"))?;
        self.engine
            .draw(target, checked)
            .map(|_| ())
            .map_err(|why| format!("a scene was not drawn: {why:?}"))
    }

    fn draw_all(&self) -> Result<(), String> {
        let root = node_at(3, "workbench", 0, (LIST.0 + DETAIL.0, LIST.1))
            .with_slot(slot("side-width"), SlotValue::Number(i64::from(LIST.0)))
            .with_child(list_scene(self.selected))
            .with_child(detail_scene(self.selected));
        self.draw(DrawTarget(1), root, LIST.0 + DETAIL.0)
    }
}

impl LiveHost for People {
    fn open(&mut self) -> Result<(), String> {
        self.list = Some(DrawTarget(1));
        self.draw_all()
    }

    fn redraw(&mut self) -> Result<Presenting, String> {
        self.draw_all().map(|()| Presenting::Keep)
    }

    fn input(&mut self, target: DrawTarget, raw: RawInput) -> bool {
        if Some(target) != self.list {
            return false;
        }
        let Gesture::Press(point) = raw.gesture else {
            return false;
        };
        if point.x >= i32::try_from(LIST.0).unwrap_or(0) {
            return false;
        }
        let below_head = point.y - BAND - PAD - LINE;
        if below_head < 0 {
            return false;
        }
        let row = usize::try_from(below_head / LINE).unwrap_or(usize::MAX);
        if row >= PEOPLE.len() || row == self.selected {
            return false;
        }
        self.selected = row;
        true
    }
}

fn main() {
    let (width, height) = desktop_size(&[(LIST.0 + DETAIL.0, LIST.1)]);
    let config = WindowConfig {
        title: "FreeSynergy".to_owned(),
        width,
        height,
        ..WindowConfig::default()
    };
    let host = People {
        engine: BlincEngine::new(WindowRaster),
        selected: 0,
        list: None,
    };
    if let Err(why) = LiveWindow::run(config, host) {
        eprintln!("people window: {why}");
        std::process::exit(1);
    }
}
