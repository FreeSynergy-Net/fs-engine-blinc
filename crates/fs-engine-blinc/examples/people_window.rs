//! First window of a people program in the live Blinc window, all SAMPLE DATA, no host: the list of people on the left (a `grid`;
//! a press on a row selects it) and the detail page of the selected person on the right (`detail-page` with avatar, sections, fields).
//! The rows are hit-tested here against the fixed row height of the default look (`.fs-grid-head` and `.fs-grid-row` are 28 px high,
//! below the 8 px of the trusted band); the engine has no hit-test of its own yet (card in the CHECKLIST).
//! Start it in your own desktop session: `bash /srv/FreeSynergy/.scratch/c14/start-people-window.sh`.

use fs_core_engine::{
    AiMark, BlockName, CheckedScene, ConnectionAudience, DisplayText, DrawTarget, EngineDraw,
    FrameFace, Geometry, Gesture, IconName, LookName, Node, NodeId, Point, RawInput, Scene,
    SlotName, SlotValue, TrustedLayer,
};
use fs_engine_blinc::live::{LiveHost, LiveWindow, Presenting, WindowConfig, desktop_size};
use fs_engine_blinc::{BlincEngine, WindowRaster};

const LIST: (u32, u32) = (400, 420);
const DETAIL: (u32, u32) = (380, 420);
/// The width of both panes together (the window is not resizable).
const TOTAL: u32 = LIST.0 + DETAIL.0;
/// The smallest widths of the list and of the detail pane while the divider is dragged.
const MIN_LIST: u32 = 160;
const MIN_DETAIL: u32 = 240;
/// The half width of the band around the divider that takes a drag.
const GRAB: i32 = 4;
const BAND: i32 = 32;
const LINE: i32 = 28;
/// The inner padding of the grid in the default look (`--fs-space-large`).
const PAD: i32 = 12;
/// The width of one cell of the grid in the default look.
const CELL: u32 = 150;
/// The padding at the left of the head and of every row (`--fs-space`) before the first cell.
const ROW_PAD: i32 = 8;
/// The narrowest and the widest a column can be dragged.
const MIN_CELL: u32 = 40;
const MAX_CELL: u32 = 600;
/// The fields of a person the list can show as columns (stand-in for the fields of the record kind of the object).
const FIELDS: [&str; 4] = ["Name", "Role", "Mail", "Note"];
/// The column chooser under the list: one box per field, `CHOICE_W` wide, `CHOICE_H` high, at `CHOICE_Y` in the window.
const CHOICE_W: i32 = 96;
const CHOICE_H: i32 = 24;
const CHOICE_Y: i32 = 388;
/// How many rows fit in the list pane (the rows are windowed: the compositor gives `count` and `offset`).
const VISIBLE_ROWS: usize = 10;
/// The height of the table frame: the padding, the head row and the visible rows (the chooser stands below it).
const TABLE_HEIGHT: u32 = 32 + 12 + 28 + VISIBLE_ROWS as u32 * 28 + 12;

/// Sample people: name, role, mail addresses, note.
const PEOPLE: [(&str, &str, &[&str], &str); 30] = [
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
    (
        "Ada Lovelace 2",
        "Mathematician",
        &["ada2@example.org"],
        "wrote the first program",
    ),
    (
        "Grace Hopper 2",
        "Admiral",
        &["grace2@example.org"],
        "found the first bug",
    ),
    (
        "Alan Turing 2",
        "Logician",
        &["alan2@example.org"],
        "asked if machines think",
    ),
    (
        "Margaret Hamilton 2",
        "Engineer",
        &["margaret2@example.org"],
        "led the flight software",
    ),
    (
        "Edsger Dijkstra 2",
        "Scientist",
        &["edsger2@example.org"],
        "shortest paths",
    ),
    (
        "Katherine Johnson 2",
        "Mathematician",
        &["katherine2@example.org"],
        "computed the orbits",
    ),
    (
        "Ada Lovelace 3",
        "Mathematician",
        &["ada3@example.org"],
        "wrote the first program",
    ),
    (
        "Grace Hopper 3",
        "Admiral",
        &["grace3@example.org"],
        "found the first bug",
    ),
    (
        "Alan Turing 3",
        "Logician",
        &["alan3@example.org"],
        "asked if machines think",
    ),
    (
        "Margaret Hamilton 3",
        "Engineer",
        &["margaret3@example.org"],
        "led the flight software",
    ),
    (
        "Edsger Dijkstra 3",
        "Scientist",
        &["edsger3@example.org"],
        "shortest paths",
    ),
    (
        "Katherine Johnson 3",
        "Mathematician",
        &["katherine3@example.org"],
        "computed the orbits",
    ),
    (
        "Ada Lovelace 4",
        "Mathematician",
        &["ada4@example.org"],
        "wrote the first program",
    ),
    (
        "Grace Hopper 4",
        "Admiral",
        &["grace4@example.org"],
        "found the first bug",
    ),
    (
        "Alan Turing 4",
        "Logician",
        &["alan4@example.org"],
        "asked if machines think",
    ),
    (
        "Margaret Hamilton 4",
        "Engineer",
        &["margaret4@example.org"],
        "led the flight software",
    ),
    (
        "Edsger Dijkstra 4",
        "Scientist",
        &["edsger4@example.org"],
        "shortest paths",
    ),
    (
        "Katherine Johnson 4",
        "Mathematician",
        &["katherine4@example.org"],
        "computed the orbits",
    ),
    (
        "Ada Lovelace 5",
        "Mathematician",
        &["ada5@example.org"],
        "wrote the first program",
    ),
    (
        "Grace Hopper 5",
        "Admiral",
        &["grace5@example.org"],
        "found the first bug",
    ),
    (
        "Alan Turing 5",
        "Logician",
        &["alan5@example.org"],
        "asked if machines think",
    ),
    (
        "Margaret Hamilton 5",
        "Engineer",
        &["margaret5@example.org"],
        "led the flight software",
    ),
    (
        "Edsger Dijkstra 5",
        "Scientist",
        &["edsger5@example.org"],
        "shortest paths",
    ),
    (
        "Katherine Johnson 5",
        "Mathematician",
        &["katherine5@example.org"],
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

/// The text of one field of one person (the first mail address for the field Mail).
fn field(person: usize, field: usize) -> &'static str {
    let (name, role, mails, note) = PEOPLE[person];
    match field {
        0 => name,
        1 => role,
        2 => mails.first().copied().unwrap_or(""),
        _ => note,
    }
}

/// The people in the order of the sort: the first press on a head sorts that field ascending, the next press reverses it.
fn order(sort: Option<(usize, bool)>) -> Vec<usize> {
    let mut people: Vec<usize> = (0..PEOPLE.len()).collect();
    if let Some((by, ascending)) = sort {
        people.sort_by(|a, b| field(*a, by).cmp(field(*b, by)));
        if !ascending {
            people.reverse();
        }
    }
    people
}

fn list_scene(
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
fn chooser_boxes(side: u32, shown: &[usize]) -> Vec<Node> {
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

fn detail_scene(person: usize, side: u32) -> Node {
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
    /// Where the list ends (the divider), changed by dragging it.
    side: u32,
    dragging: bool,
    /// The column the rows are sorted by and whether ascending.
    sort: Option<(usize, bool)>,
    /// The fields shown as columns, in order (the chooser changes them).
    shown: Vec<usize>,
    /// The width of each field's column and the shown column whose right border is dragged.
    widths: [u32; 4],
    resizing: Option<usize>,
    /// The first row shown (the wheel scrolls it).
    offset: usize,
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
        let root = node_at(3, "workbench", 0, (TOTAL, LIST.1))
            .with_slot(slot("side-width"), SlotValue::Number(i64::from(self.side)))
            .with_child(list_scene(
                self.selected,
                self.side,
                self.sort,
                &self.shown,
                &self.widths,
                self.offset,
            ))
            .with_child(detail_scene(self.selected, self.side));
        let root = chooser_boxes(self.side, &self.shown)
            .into_iter()
            .fold(root, Node::with_child);
        self.draw(DrawTarget(1), root, TOTAL)
    }
}

impl People {
    /// The x of the left edge of the shown column `index`.
    fn cell_left(&self, index: usize) -> i32 {
        let before: u32 = self.shown.iter().take(index).map(|&f| self.widths[f]).sum();
        PAD + ROW_PAD + i32::try_from(before).unwrap_or(0)
    }

    /// The shown column whose right border is under the point in the head row.
    fn border_at(&self, point: Point) -> Option<usize> {
        if !(BAND + PAD..BAND + PAD + LINE).contains(&point.y) {
            return None;
        }
        (0..self.shown.len()).find(|&i| {
            let right = self.cell_left(i) + i32::try_from(self.widths[self.shown[i]]).unwrap_or(0);
            (point.x - right).abs() <= GRAB
        })
    }

    /// The shown column under the x of the point.
    fn column_at(&self, x: i32) -> Option<usize> {
        (0..self.shown.len()).find(|&i| {
            let left = self.cell_left(i);
            x >= left && x < left + i32::try_from(self.widths[self.shown[i]]).unwrap_or(0)
        })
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
        if let Gesture::Scroll { vertical, .. } = raw.gesture {
            let last = PEOPLE.len() - VISIBLE_ROWS;
            let moved = (self.offset as i64 - i64::from(vertical)).clamp(0, last as i64) as usize;
            let changed = moved != self.offset;
            self.offset = moved;
            return changed;
        }
        let side = i32::try_from(self.side).unwrap_or(0);
        match raw.gesture {
            Gesture::Press(point) if (point.x - side).abs() <= GRAB => {
                self.dragging = true;
                return false;
            }
            Gesture::Move(point) if self.dragging => {
                let widest = i32::try_from(TOTAL - MIN_DETAIL).unwrap_or(0);
                let at = point.x.clamp(i32::try_from(MIN_LIST).unwrap_or(0), widest);
                let at = u32::try_from(at).unwrap_or(self.side);
                let changed = at != self.side;
                self.side = at;
                return changed;
            }
            Gesture::Release(_) if self.dragging => {
                self.dragging = false;
                return false;
            }
            Gesture::Press(point) if self.border_at(point).is_some() => {
                self.resizing = self.border_at(point);
                return false;
            }
            Gesture::Move(point) if self.resizing.is_some() => {
                let Some(column) = self.resizing else {
                    return false;
                };
                let field = self.shown[column];
                let wide =
                    (point.x - self.cell_left(column)).clamp(MIN_CELL as i32, MAX_CELL as i32);
                let wide = u32::try_from(wide).unwrap_or(CELL);
                let changed = wide != self.widths[field];
                self.widths[field] = wide;
                return changed;
            }
            Gesture::Release(_) if self.resizing.is_some() => {
                self.resizing = None;
                return false;
            }
            _ => {}
        }
        let Gesture::Press(point) = raw.gesture else {
            return false;
        };
        if point.x >= side - GRAB {
            return false;
        }
        if (CHOICE_Y..CHOICE_Y + CHOICE_H).contains(&point.y) {
            let box_at = (point.x - PAD).div_euclid(CHOICE_W);
            let Ok(field) = usize::try_from(box_at) else {
                return false;
            };
            if point.x < PAD || field >= FIELDS.len() || PAD + (box_at + 1) * CHOICE_W > side {
                return false;
            }
            if let Some(at) = self.shown.iter().position(|&f| f == field) {
                if self.shown.len() > 1 {
                    self.shown.remove(at);
                }
            } else {
                self.shown.push(field);
                self.shown.sort_unstable();
            }
            if self.sort.is_some_and(|(by, _)| !self.shown.contains(&by)) {
                self.sort = None;
            }
            return true;
        }
        let below_head = point.y - BAND - PAD - LINE;
        if below_head < 0 {
            let on_head = point.y >= BAND + PAD;
            let Some(by) = self.column_at(point.x).map(|c| self.shown[c]) else {
                return false;
            };
            if !on_head || point.x < PAD {
                return false;
            }
            self.sort = match self.sort {
                Some((sorted, true)) if sorted == by => Some((by, false)),
                _ => Some((by, true)),
            };
            return true;
        }
        let row = usize::try_from(below_head / LINE).unwrap_or(usize::MAX);
        let Some(person) = order(self.sort).get(self.offset + row).copied() else {
            return false;
        };
        if person == self.selected {
            return false;
        }
        self.selected = person;
        true
    }
}

fn main() {
    let (width, height) = desktop_size(&[(TOTAL, LIST.1)]);
    let config = WindowConfig {
        title: "FreeSynergy".to_owned(),
        width,
        height,
        ..WindowConfig::default()
    };
    let host = People {
        engine: BlincEngine::new(WindowRaster),
        selected: 0,
        side: LIST.0,
        dragging: false,
        sort: None,
        shown: vec![0, 1],
        widths: [CELL; 4],
        resizing: None,
        offset: 0,
        list: None,
    };
    if let Err(why) = LiveWindow::run(config, host) {
        eprintln!("people window: {why}");
        std::process::exit(1);
    }
}
