//! The double click of the live window: the second left press near the first, soon after it.
//!
//! Pattern: Value object with its own small state (the time and place of the last press).

use std::cell::Cell;
use std::time::{Duration, Instant};

use fs_core_engine::Point;

/// How long after the first press a second press still makes a double click (card: read the settings of the system).
const DOUBLE_CLICK_TIME: Duration = Duration::from_millis(400);
/// How far, in pixels at each axis, the second press may be from the first.
const DOUBLE_CLICK_DISTANCE: i32 = 4;

/// The memory of the last left press.
#[derive(Default)]
pub struct Clicks {
    last: Cell<Option<(Instant, Point)>>,
    second: Cell<bool>,
}

impl Clicks {
    /// A left press at `at`: remembers it, and notes that it is the second press of a double click when it is soon after, and near,
    /// the first.
    pub fn press(&self, at: Point) {
        let now = Instant::now();
        let second = self.last.get().is_some_and(|(then, was)| {
            now.duration_since(then) <= DOUBLE_CLICK_TIME
                && (at.x - was.x).abs() <= DOUBLE_CLICK_DISTANCE
                && (at.y - was.y).abs() <= DOUBLE_CLICK_DISTANCE
        });
        self.second.set(second);
        self.last.set(if second { None } else { Some((now, at)) });
    }

    /// True once after the release of a press that was the second of a double click: the double click comes AFTER that release.
    pub fn take_second(&self) -> bool {
        self.second.replace(false)
    }
}
