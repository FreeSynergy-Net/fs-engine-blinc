//! The frame log of the live window: when the variable `FS_FRAME_LOG` names a file, one line is appended per wheel event, the milliseconds
//! from that wheel event to the next frame the window built (a plain number, for example `12.4`, nothing else on the line). No variable,
//! no logging. It settles questions about slow scrolling by numbers.
//!
//! Pattern: Observer – the router reports a wheel event, the frame callback reports a frame, the log pairs them.

use std::io::Write;
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

/// The environment variable that names the log file.
pub const VARIABLE: &str = "FS_FRAME_LOG";

static WHEELS: Mutex<Vec<Instant>> = Mutex::new(Vec::new());
static FILE: OnceLock<Option<String>> = OnceLock::new();

fn file() -> Option<&'static str> {
    FILE.get_or_init(|| std::env::var(VARIABLE).ok().filter(|path| !path.is_empty()))
        .as_deref()
}

/// One line of the log: the milliseconds with one decimal.
#[must_use]
pub fn line_of(milliseconds: f64) -> String {
    format!("{milliseconds:.1}\n")
}

/// A wheel event arrived (the router calls this; it does nothing without the variable).
pub fn wheel_event() {
    if file().is_some()
        && let Ok(mut wheels) = WHEELS.lock()
    {
        wheels.push(Instant::now());
    }
}

/// A frame was built (the window callback calls this): every wheel event waiting gets its line.
pub fn frame_built() {
    let Some(path) = file() else { return };
    let waiting = match WHEELS.lock() {
        Ok(mut wheels) => std::mem::take(&mut *wheels),
        Err(_) => return,
    };
    if waiting.is_empty() {
        return;
    }
    let now = Instant::now();
    let text: String = waiting
        .iter()
        .map(|at| line_of(now.duration_since(*at).as_secs_f64() * 1000.0))
        .collect();
    if let Ok(mut out) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = out.write_all(text.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::line_of;

    #[test]
    fn a_line_is_one_plain_number_with_one_decimal() {
        assert_eq!(line_of(12.44), "12.4\n");
        assert_eq!(line_of(0.0), "0.0\n");
    }
}
