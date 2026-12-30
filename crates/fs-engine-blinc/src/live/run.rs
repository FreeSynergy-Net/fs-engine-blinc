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
use blinc_layout::event_handler::EventContext;
use fs_core_engine::{DrawTarget, Gesture, Point, RawInput};

use super::keys::{HeldKeys, KeyDown, Modifiers, key_input, scroll_steps, text_input};
use super::slots::{Presented, WindowRaster};

/// Where the window's close function is kept once the loop has made it.
type CloseSlot = Rc<RefCell<Option<Arc<dyn Fn() + Send + Sync>>>>;

/// How long after the first press a second press still makes a double click, and how far it may be from it (card: read the settings of the system).
const DOUBLE_CLICK_TIME: std::time::Duration = std::time::Duration::from_millis(400);
const DOUBLE_CLICK_DISTANCE: i32 = 4;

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
}

/// The size of the live window for windows of these sizes standing in a row.
pub fn desktop_size(sizes: &[(u32, u32)]) -> (u32, u32) {
    let gaps = u32::try_from(sizes.len().saturating_sub(1)).unwrap_or(0) * GAP;
    let width = sizes.iter().map(|size| size.0).sum::<u32>() + gaps;
    (width, sizes.iter().map(|size| size.1).max().unwrap_or(0))
}

/// One window in the row: its target and its box in the live window.
#[derive(Clone, Copy)]
struct Placed {
    target: DrawTarget,
    x: u32,
    width: u32,
    height: u32,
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

/// The routing state of the live window (one thread).
struct Router {
    host: RefCell<Box<dyn LiveHost>>,
    placed: RefCell<Vec<Placed>>,
    focus: Cell<Option<DrawTarget>>,
    held: RefCell<HeldKeys>,
    /// The time and the window position of the last left press that has not made a double click yet.
    last_press: Cell<Option<(std::time::Instant, Point)>>,
    /// True while the press that is down made the second press of a double click.
    second_press: Cell<bool>,
}

fn modifiers(ctx: &EventContext) -> Modifiers {
    Modifiers {
        shift: ctx.shift,
        ctrl: ctx.ctrl,
        alt: ctx.alt,
        meta: ctx.meta,
    }
}

impl Router {
    /// Hands the input to the host; any change wakes the window.
    fn send(&self, target: DrawTarget, raw: RawInput) {
        let changed = self.host.borrow_mut().input(target, raw);
        if changed {
            LiveWindow::wake();
        }
    }

    /// A pointer event: the window under the pointer gets it, with the position inside that window.
    fn pointer(&self, ctx: &EventContext, gesture: impl Fn(Point) -> Gesture) {
        #[allow(clippy::cast_possible_truncation)]
        let (x, y) = (ctx.mouse_x.floor() as i32, ctx.mouse_y.floor() as i32);
        let hit = self.placed.borrow().iter().copied().find(|p| {
            let left = i32::try_from(p.x).unwrap_or(i32::MAX);
            let right = left.saturating_add(i32::try_from(p.width).unwrap_or(0));
            x >= left && x < right && y >= 0 && y < i32::try_from(p.height).unwrap_or(0)
        });
        let Some(window) = hit else { return };
        self.focus.set(Some(window.target));
        let local = Point {
            x: x - i32::try_from(window.x).unwrap_or(0),
            y,
        };
        self.send(
            window.target,
            RawInput {
                position: Some(local),
                gesture: gesture(local),
            },
        );
    }

    /// Remembers a left press and decides whether it is the second press of a double click (within `DOUBLE_CLICK_TIME` and
    /// `DOUBLE_CLICK_DISTANCE` of the first).
    fn note_press(&self, ctx: &EventContext) {
        #[allow(clippy::cast_possible_truncation)]
        let at = Point {
            x: ctx.mouse_x.floor() as i32,
            y: ctx.mouse_y.floor() as i32,
        };
        let now = std::time::Instant::now();
        let second = self.last_press.get().is_some_and(|(then, was)| {
            now.duration_since(then) <= DOUBLE_CLICK_TIME
                && (at.x - was.x).abs() <= DOUBLE_CLICK_DISTANCE
                && (at.y - was.y).abs() <= DOUBLE_CLICK_DISTANCE
        });
        self.second_press.set(second);
        self.last_press
            .set(if second { None } else { Some((now, at)) });
    }

    /// The window the keys go to: the last one pressed, the first one before any press.
    fn key_target(&self) -> Option<DrawTarget> {
        self.focus
            .get()
            .or_else(|| self.placed.borrow().first().map(|p| p.target))
    }

    fn key_down(&self, ctx: &EventContext) {
        let down = KeyDown {
            code: ctx.key_code,
            mods: modifiers(ctx),
        };
        let raw = key_input(&mut self.held.borrow_mut(), down);
        if let (Some(raw), Some(target)) = (raw, self.key_target()) {
            self.send(target, raw);
        }
    }

    fn text(&self, ctx: &EventContext) {
        let raw = ctx.key_char.and_then(|ch| text_input(ch, modifiers(ctx)));
        if let (Some(raw), Some(target)) = (raw, self.key_target()) {
            self.send(target, raw);
        }
    }

    fn attach(self: &Rc<Self>, root: Div) -> Div {
        let (down, up, moved, wheel) = (self.clone(), self.clone(), self.clone(), self.clone());
        let (keys, released, typed, blur) =
            (self.clone(), self.clone(), self.clone(), self.clone());
        root.on_mouse_down(move |ctx| match ctx.mouse_button {
            0 => {
                down.note_press(ctx);
                down.pointer(ctx, Gesture::Press);
            }
            1 => down.pointer(ctx, Gesture::ContextRequest),
            _ => {}
        })
        .on_mouse_up(move |ctx| {
            if ctx.mouse_button == 0 {
                up.pointer(ctx, Gesture::Release);
                // the double click comes AFTER the press and the release of its second press
                if up.second_press.replace(false) {
                    up.pointer(ctx, Gesture::DoubleClick);
                }
            }
        })
        .on_mouse_move(move |ctx| moved.pointer(ctx, Gesture::Move))
        .on_scroll(move |ctx| {
            let (horizontal, vertical) = (
                scroll_steps(ctx.scroll_delta_x),
                scroll_steps(ctx.scroll_delta_y),
            );
            wheel.pointer(ctx, |_| Gesture::Scroll {
                horizontal,
                vertical,
            });
        })
        .on_key_down(move |ctx| keys.key_down(ctx))
        .on_key_up(move |ctx| released.held.borrow_mut().release(ctx.key_code))
        .on_text_input(move |ctx| typed.text(ctx))
        .on_blur(move |_| blur.held.borrow_mut().clear())
    }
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
        config.resizable = false;
        let router = Rc::new(Router {
            host: RefCell::new(Box::new(host)),
            placed: RefCell::new(Vec::new()),
            focus: Cell::new(None),
            held: RefCell::new(HeldKeys::default()),
            last_press: Cell::new(None),
            second_press: Cell::new(false),
        });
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
            match router.host.borrow_mut().redraw() {
                Ok(Presenting::Close) => {
                    if let Some(close) = close.borrow().as_ref() {
                        close();
                    }
                }
                Ok(Presenting::Keep) => {}
                Err(why) => eprintln!("live window: redraw failed: {why}"),
            }
            let (root, placed) = row(WindowRaster::take_all());
            *router.placed.borrow_mut() = placed;
            router.attach(root)
        })
        .map_err(|why| why.to_string())
    }
}
