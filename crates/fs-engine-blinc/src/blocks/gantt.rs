//! The drawer of the block `gantt`: rows, bars on a time axis, a diamond for a milestone and a line for each dependency.
//!
//! Pattern: Adapter – the node carries `rows` (nodes with the slots `id` and `label`), `bars` (nodes with `id`, `row`, `label`, `start`,
//! `end`, and optionally `progress` and `critical`) and `links` (nodes with `from`, `to`, `kind` and optionally `lag`). Instants are whole
//! milliseconds since the epoch; the scale from time to pixels is this drawer's (the plannings module computes the schedule, never the
//! geometry). A bar of an unknown row and a link of an unknown kind or bar are left out: `Gantt::problems` says them.
//!
//! Written with AI help (Claude Sonnet 5.5).

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_compositor_component::Gantt;
use fs_core_compositor_component::gantt::{FULL, GanttBar, GanttLink, GanttRow, LinkKind};
use fs_core_engine::{Node, SceneRefusal};

use super::gantt_kept::kept;
use super::read::{flag_of, list_of, number_of, text_of};

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 9] = [
    "root",
    "row",
    "row-label",
    "bar",
    "bar-label",
    "bar-progress",
    "milestone",
    "link",
    "notice",
];

/// The mark of a milestone: a shape, so it reads without colour.
pub const MILESTONE_MARK: &str = "◆";

/// The width of the column of row labels.
const LABEL_WIDTH: f32 = 120.0;
/// The height of one row.
const ROW_HEIGHT: f32 = 24.0;
/// The height of a bar.
const BAR_HEIGHT: f32 = 14.0;
/// The narrowest a bar is drawn, so a short task stays visible.
const BAR_LEAST: f32 = 2.0;
/// The thickness of a link line.
const LINE: f32 = 1.0;

/// The values the node carries.
pub fn values(node: &Node) -> Gantt {
    Gantt {
        rows: list_of(node, "rows")
            .iter()
            .map(|n| GanttRow {
                id: text_of(n, "id").unwrap_or_default(),
                label: text_of(n, "label").unwrap_or_default(),
            })
            .collect(),
        bars: list_of(node, "bars").iter().map(bar_of).collect(),
        links: list_of(node, "links").iter().filter_map(link_of).collect(),
    }
}

fn bar_of(n: &Node) -> GanttBar {
    let start = number_of(n, "start").unwrap_or(0);
    GanttBar {
        id: text_of(n, "id").unwrap_or_default(),
        row: text_of(n, "row").unwrap_or_default(),
        label: text_of(n, "label").unwrap_or_default(),
        start,
        end: number_of(n, "end").unwrap_or(start),
        // a number outside 0..=255 reads as 255: above 100, so the check calls the bar faulty (nothing is clamped to look right)
        progress: number_of(n, "progress").map(|p| u8::try_from(p).unwrap_or(u8::MAX)),
        critical: flag_of(n, "critical"),
    }
}

/// A link, or `None` when its kind is not one of the four words (a kind is never guessed).
fn link_of(n: &Node) -> Option<GanttLink> {
    Some(GanttLink {
        from: text_of(n, "from")?,
        to: text_of(n, "to")?,
        kind: LinkKind::read(&text_of(n, "kind")?).ok()?,
        lag_ms: number_of(n, "lag"),
    })
}

/// The scale from instants to pixels along the track.
struct Scale {
    first: i64,
    range: f64,
    track: f32,
}

impl Scale {
    fn of(chart: &Gantt, width: f32) -> Self {
        let first = chart.bars.iter().map(|b| b.start).min().unwrap_or(0);
        let last = chart.bars.iter().map(|b| b.end).max().unwrap_or(first);
        // client instants may be anywhere in i64: the difference is taken in i128, so it cannot overflow
        #[allow(clippy::cast_precision_loss)]
        let range = ((i128::from(last) - i128::from(first)) as f64).max(1.0);
        Self {
            first,
            range,
            track: (width - LABEL_WIDTH).max(0.0),
        }
    }

    /// The pixel of an instant, from the left edge of the chart.
    #[allow(clippy::cast_precision_loss, clippy::cast_possible_truncation)]
    fn at(&self, instant: i64) -> f32 {
        let share = (i128::from(instant) - i128::from(self.first)) as f64 / self.range;
        LABEL_WIDTH + (share * f64::from(self.track)) as f32
    }
}

/// The top of row `index`.
#[allow(clippy::cast_precision_loss)]
fn top_of(index: usize) -> f32 {
    index as f32 * ROW_HEIGHT
}

fn piece(class: &str, x: f32, y: f32, width: f32, height: f32) -> Div {
    div()
        .class(class)
        .absolute()
        .left(x)
        .top(y)
        .w(width)
        .h(height)
}

/// The element of one bar (or the diamond of a milestone) on row `index`.
fn draw_bar(bar: &GanttBar, scale: &Scale, index: usize) -> Div {
    let (x, y) = (
        scale.at(bar.start),
        top_of(index) + (ROW_HEIGHT - BAR_HEIGHT) / 2.0,
    );
    if bar.is_milestone() {
        return piece(
            "fs-gantt-milestone",
            x - BAR_HEIGHT / 2.0,
            y,
            BAR_HEIGHT,
            BAR_HEIGHT,
        )
        .child(text(MILESTONE_MARK));
    }
    let width = (scale.at(bar.end) - x).max(BAR_LEAST);
    let mut shape = piece("fs-gantt-bar", x, y, width, BAR_HEIGHT);
    if bar.critical {
        shape = shape.class("fs-gantt-bar-critical");
    }
    if let Some(done) = bar.progress {
        let fill = width * f32::from(done) / f32::from(FULL);
        shape = shape.child(div().class("fs-gantt-bar-progress").w(fill).h(BAR_HEIGHT));
    }
    shape.child(div().class("fs-gantt-bar-label").child(text(&bar.label)))
}

/// The two lines of a dependency: along the row of the first bar to the column of the second, then down or up to its row.
fn draw_link(link: &GanttLink, chart: &Gantt, scale: &Scale) -> Option<Vec<Div>> {
    let at = |id: &str| chart.bars.iter().find(|b| b.id == id);
    let row_of = |bar: &GanttBar| chart.rows.iter().position(|r| r.id == bar.row);
    let (from, to) = (at(&link.from)?, at(&link.to)?);
    let (from_row, to_row) = (row_of(from)?, row_of(to)?);
    let leaves_at_end = matches!(
        link.kind,
        LinkKind::FinishToStart | LinkKind::FinishToFinish
    );
    let reaches_end = matches!(
        link.kind,
        LinkKind::FinishToFinish | LinkKind::StartToFinish
    );
    let x1 = scale.at(if leaves_at_end { from.end } else { from.start });
    let x2 = scale.at(if reaches_end { to.end } else { to.start });
    let (y1, y2) = (
        top_of(from_row) + ROW_HEIGHT / 2.0,
        top_of(to_row) + ROW_HEIGHT / 2.0,
    );
    Some(vec![
        piece(
            "fs-gantt-link",
            x1.min(x2),
            y1,
            (x2 - x1).abs().max(LINE),
            LINE,
        ),
        piece(
            "fs-gantt-link",
            x2,
            y1.min(y2),
            LINE,
            (y2 - y1).abs().max(LINE),
        ),
    ])
}

/// The element of the chart in `width`. The faulty bars and links are left out and counted; with no bar left the chart holds only the notice
/// the node carries (it says why), and a notice with the count of what was left out stands at the foot of a chart that has bars.
pub fn draw_values(chart: &Gantt, width: f32, notice: Option<&str>, unread: usize) -> Div {
    let (chart, faulty) = kept(chart);
    let chart = &chart;
    let left_out = faulty + unread;
    let mut root = div().class("fs-gantt");
    if chart.bars.is_empty() {
        let why = notice.unwrap_or_default();
        return root
            .class("fs-gantt-empty")
            .child(text(noticed(why, left_out)));
    }
    let scale = Scale::of(chart, width);
    for (index, row) in chart.rows.iter().enumerate() {
        root = root.child(
            piece("fs-gantt-row", 0.0, top_of(index), width, ROW_HEIGHT).child(
                div()
                    .class("fs-gantt-row-label")
                    .w(LABEL_WIDTH)
                    .child(text(&row.label)),
            ),
        );
    }
    for bar in &chart.bars {
        if let Some(index) = chart.rows.iter().position(|r| r.id == bar.row) {
            root = root.child(draw_bar(bar, &scale, index));
        }
    }
    for link in &chart.links {
        for line in draw_link(link, chart, &scale).into_iter().flatten() {
            root = root.child(line);
        }
    }
    if left_out > 0 {
        let foot = top_of(chart.rows.len());
        root = root.child(
            piece("fs-gantt-notice", 0.0, foot, width, ROW_HEIGHT)
                .child(text(noticed(notice.unwrap_or_default(), left_out))),
        );
    }
    root
}

/// The words of the node, then the number of what was left out (the number is the drawer's; the words are the page's).
fn noticed(words: &str, left_out: usize) -> String {
    if left_out == 0 {
        words.to_owned()
    } else {
        format!("{words} {left_out}").trim().to_owned()
    }
}

/// The drawer of a scene node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
#[allow(clippy::cast_precision_loss)]
pub fn draw(node: &Node) -> Result<Div, SceneRefusal> {
    let width = node.geometry.width() as f32;
    let unread = list_of(node, "links").len() - values(node).links.len();
    Ok(draw_values(
        &values(node),
        width,
        text_of(node, "notice").as_deref(),
        unread,
    ))
}
