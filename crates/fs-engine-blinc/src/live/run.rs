//! The live window: one Blinc window that shows every presented window side by side, and the routing of its input.
//!
//! One process has one Blinc window, so the windows of the compositor (each a draw target) stand in a row inside it, left to right in
//! the order of their first draw, [`GAP`] pixels apart. The window is not resizable; its size is the one of [`desktop_size`]. A press
//! goes to the window under the pointer (and it becomes the window of the keys); the host gets the position inside that window.
//! The host opens its windows inside the FIRST build (the text measurer of Blinc exists only then) and draws every window again on
//! every build, because a Blinc element is built once: an element that was shown cannot be shown again.
//!
//! Pattern: Adapter (Blinc `WindowedApp` behind [`LiveHost`]) – the host is a Port, called only on the thread of the event loop.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use blinc_app::WindowConfig;
use blinc_app::windowed::WindowedApp;
use blinc_layout::div::{Div, div};
use fs_core_engine::{Cursor, DrawTarget, RawInput};

use super::clicks::Clicks;
use super::cursor::style_of;
use super::keys::HeldKeys;
use super::router::{Placed, Router};
use super::slots::{Presented, WindowRaster};

/// Where the window's close function is kept once the loop has made it.
type CloseSlot = Rc<RefCell<Option<Arc<dyn Fn() + Send + Sync>>>>;

/// The space between two windows in pixels.
pub const GAP: u32 = 1;

/// What the host wants after a draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Presenting {
    /// Keep the window.
    Keep,
    /// End the loop: the window closes.
    Close,
}

/// The host of a live window: the compositor and what it needs, called on the thread of the event loop only.
pub trait LiveHost: 'static {
    /// Opens the windows of the host (first build; draws each window once, so its target is known through [`WindowRaster::latest`]).
    ///
    /// # Errors
    /// The words of the failure; the window then shows nothing and the failure is written to standard error.
    fn open(&mut self) -> Result<(), String>;

    /// Draws every window again (each build needs a new element) and says whether the window stays.
    ///
    /// # Errors
    /// The words of the failure; the windows keep what they showed.
    fn redraw(&mut self) -> Result<Presenting, String>;

    /// One input for the window of `target` (positions are inside that window). True when the picture may have changed.
    fn input(&mut self, target: DrawTarget, raw: RawInput) -> bool;

    /// The cursor the window of `target` shows (the host asked for it through the engine; `Default` when it asks for none). Read after
    /// each draw; a host that changes it on a pointer move returns true from [`LiveHost::input`] so the window builds again.
    fn cursor_of(&self, _target: DrawTarget) -> Cursor {
        Cursor::Default
    }

    /// True when the person may drag the edge of the window (the host then takes the new size through [`LiveHost::resize`]).
    fn resizable(&self) -> bool {
        false
    }

    /// The window has the size `width` x `height` (logical pixels) after the person dragged its edge; the host composes its windows
    /// again at that size. Called once per changed size, before the next [`LiveHost::redraw`].
    ///
    /// # Errors
    /// The words of the refusal; the windows keep their size.
    fn resize(&mut self, _width: u32, _height: u32) -> Result<(), String> {
        Ok(())
    }
}

/// A length of Blinc (logical pixels, never negative, far below `u32::MAX`) as whole pixels.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn whole_pixels(length: f32) -> u32 {
    length.max(0.0).round() as u32
}

/// The size of the live window for windows of these sizes standing in a row.
pub fn desktop_size(sizes: &[(u32, u32)]) -> (u32, u32) {
    let gaps = u32::try_from(sizes.len().saturating_sub(1)).unwrap_or(0) * GAP;
    let width = sizes.iter().map(|size| size.0).sum::<u32>() + gaps;
    (width, sizes.iter().map(|size| size.1).max().unwrap_or(0))
}

/// The windows in a row as one element (no handlers) and where each stands.
fn row(presented: Vec<Presented>) -> (Div, Vec<Placed>) {
    let sizes: Vec<_> = presented.iter().map(|p| (p.width, p.height)).collect();
    let (total, high) = desktop_size(&sizes);
    #[allow(clippy::cast_precision_loss)]
    let mut root = div()
        .class("fs-live-desktop")
        .w(total as f32)
        .h(high as f32)
        .overflow_clip();
    let mut placed = Vec::new();
    let mut x = 0;
    for window in presented {
        #[allow(clippy::cast_precision_loss)]
        let shell = div()
            .absolute()
            .left(x as f32)
            .top(0.0)
            .w(window.width as f32)
            .h(window.height as f32)
            .overflow_clip()
            .cursor(style_of(window.cursor))
            .child(window.root);
        root = root.child(shell);
        placed.push(Placed {
            target: window.target,
            x,
            width: window.width,
            height: window.height,
        });
        x += window.width + GAP;
    }
    (root, placed)
}

/// The element of the live window: the presented windows in a row, with no input handler (the headless smoke test shows this).
pub fn compose(presented: Vec<Presented>) -> Div {
    row(presented).0
}

/// The live window.
///
/// Pattern: Facade over `WindowedApp::run`.
pub struct LiveWindow;

impl LiveWindow {
    /// Wakes the window so it builds again: callable from any thread (a clock, a workflow host). It draws nothing itself.
    pub fn wake() {
        blinc_layout::widgets::request_rebuild();
        if let Some(scheduler) = blinc_animation::try_get_scheduler() {
            scheduler.request_redraw();
        }
    }

    /// Opens the window and blocks until it closes (the thread must be the main thread). The caller sets `config` (title and the size
    /// of [`desktop_size`]; this function makes the window not resizable).
    ///
    /// # Errors
    /// The words of the failure of Blinc (no display, no graphics adapter).
    pub fn run<H: LiveHost>(mut config: WindowConfig, host: H) -> Result<(), String> {
        config.resizable = host.resizable();
        let router = Rc::new(Router {
            host: RefCell::new(Box::new(host)),
            placed: RefCell::new(Vec::new()),
            focus: Cell::new(None),
            held: RefCell::new(HeldKeys::default()),
            clicks: Clicks::default(),
        });
        let last_size: Cell<Option<(u32, u32)>> = Cell::new(None);
        let close: CloseSlot = Rc::new(RefCell::new(None));
        WindowedApp::run(config, move |ctx| {
            WindowRaster::enter_loop();
            if ctx.rebuild_count == 0 {
                // the one look of the engine: the headless raster loads the same sheet
                ctx.add_css(crate::look::DEFAULT_LOOK);
                *close.borrow_mut() = Some(ctx.close_callback());
                if let Err(why) = router.host.borrow_mut().open() {
                    eprintln!("live window: opening failed: {why}");
                }
            }
            let size = (whole_pixels(ctx.width), whole_pixels(ctx.height));
            if last_size
                .replace(Some(size))
                .is_some_and(|before| before != size)
                && let Err(why) = router.host.borrow_mut().resize(size.0, size.1)
            {
                eprintln!("live window: resize refused: {why}");
            }
            match router.host.borrow_mut().redraw() {
                Ok(Presenting::Close) => {
                    if let Some(close) = close.borrow().as_ref() {
                        close();
                    }
                }
                Ok(Presenting::Keep) => {}
                Err(why) => eprintln!("live window: redraw failed: {why}"),
            }
            let mut presented = WindowRaster::take_all();
            for window in &mut presented {
                window.cursor = router.host.borrow().cursor_of(window.target);
            }
            let (root, placed) = row(presented);
            *router.placed.borrow_mut() = placed;
            let root = router.attach(root);
            super::frame_log::frame_built();
            root
        })
        .map_err(|why| why.to_string())
    }
}
