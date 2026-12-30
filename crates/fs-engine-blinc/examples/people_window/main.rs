//! First window of a people program in the live Blinc window, all SAMPLE DATA, no host: the list of people on the left (a `grid`;
//! a press on a row selects it) and the detail page of the selected person on the right (`detail-page` with avatar, sections, fields).
//! The rows are hit-tested here against the fixed row height of the default look (`.fs-grid-head` and `.fs-grid-row` are 28 px high,
//! below the 8 px of the trusted band); the engine has no hit-test of its own yet (card in the CHECKLIST).
//! Start it in your own desktop session (the start command of the example is given by whoever built it).

// Stand-in logic (sort, divider drag, row hit-test) that is deleted when this example moves onto the compositor entry point of the compositor (CHECKLIST card): the
// pixel arithmetic casts stay here until then.
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::too_many_lines
)]

use fs_core_engine::{
    CheckedScene, ConnectionAudience, Cursor, DrawTarget, EngineDraw, Gesture, Node, Point,
    RawInput, SlotValue,
};
use fs_engine_blinc::live::{LiveHost, LiveWindow, Presenting, WindowConfig, desktop_size};
use fs_engine_blinc::{BlincEngine, WindowRaster};

mod people;
mod scenes;

use people::{PEOPLE, order};
use scenes::{chooser_boxes, detail_scene, list_scene, node_at, scene_of, slot};

/// How many sample people there are.
const PEOPLE_COUNT: usize = 30;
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

    fn cursor_of(&self, target: DrawTarget) -> Cursor {
        self.engine.cursor_of(target)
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
