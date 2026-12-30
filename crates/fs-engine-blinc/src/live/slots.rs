//! The slots of the live raster: the element of each window waits here until the Blinc window builds its next tree.
//!
//! A Blinc element is not `Send`, so the slots live in the thread of the event loop (thread-local state). The thread enters the loop
//! once ([`WindowRaster::enter_loop`]); a `render` from any other thread is refused, so an element can never be lost on a thread that
//! never presents it.
//!
//! Pattern: Adapter – the raster port ([`Raster`]) over one slot per window target.

use std::cell::{Cell, RefCell};

use blinc_layout::div::{Div, div};
use fs_core_engine::{Cursor, DrawTarget, Frame, FrameFormat};

use crate::{Raster, RasterFault};

/// What a window target keeps between two builds.
struct Slot {
    target: DrawTarget,
    width: u32,
    height: u32,
    root: Option<Div>,
}

#[derive(Default)]
struct State {
    slots: Vec<Slot>,
    latest: Option<DrawTarget>,
}

thread_local! {
    static ON_LOOP: Cell<bool> = const { Cell::new(false) };
    static STATE: RefCell<State> = RefCell::new(State::default());
}

/// A window the live window shows: its target, its size and the element of the last draw.
pub struct Presented {
    /// The window target of the compositor.
    pub target: DrawTarget,
    /// The width of the scene in pixels.
    pub width: u32,
    /// The height of the scene in pixels.
    pub height: u32,
    /// The element (an empty one if the window was not drawn since the last take).
    pub root: Div,
    /// The cursor the host asked for this window (the live window fills it from the host after each draw; `Default` from `take_all`).
    pub cursor: Cursor,
}

/// The live raster: presents the element of a window instead of painting pixels. It is an empty struct (so `Send + Sync`, as the
/// drawer port needs); the state is in the thread of the event loop.
#[derive(Clone, Copy, Debug, Default)]
pub struct WindowRaster;

impl WindowRaster {
    /// Marks the calling thread as the thread of the event loop: only here `render` presents.
    pub fn enter_loop() {
        ON_LOOP.with(|flag| flag.set(true));
    }

    /// Leaves the loop: the thread presents no more and its slots are dropped.
    pub fn leave_loop() {
        ON_LOOP.with(|flag| flag.set(false));
        STATE.with(|state| *state.borrow_mut() = State::default());
    }

    /// The window target drawn most recently (a host reads it right after opening a window to learn the target of that window).
    pub fn latest() -> Option<DrawTarget> {
        STATE.with(|state| state.borrow().latest)
    }

    /// The window targets presented, in the order of their first draw.
    pub fn targets() -> Vec<DrawTarget> {
        STATE.with(|state| {
            state
                .borrow()
                .slots
                .iter()
                .map(|slot| slot.target)
                .collect()
        })
    }

    /// Takes the element of every window (first drawn first). A window that was not drawn since the last take comes with an empty
    /// element, so its place in the layout stays.
    pub fn take_all() -> Vec<Presented> {
        STATE.with(|state| {
            state
                .borrow_mut()
                .slots
                .iter_mut()
                .map(|slot| Presented {
                    target: slot.target,
                    width: slot.width,
                    height: slot.height,
                    root: slot.root.take().unwrap_or_else(div),
                    cursor: Cursor::Default,
                })
                .collect()
        })
    }
}

impl Raster for WindowRaster {
    /// Keeps `root` in the slot of `target` and answers a frame with EMPTY bytes (a live raster presents, it does not return pixels).
    fn render(
        &self,
        target: DrawTarget,
        root: Div,
        width: u32,
        height: u32,
        format: FrameFormat,
    ) -> Result<Frame, RasterFault> {
        if format != FrameFormat::Png {
            return Err(RasterFault::Format);
        }
        if width == 0 || height == 0 {
            return Err(RasterFault::Size);
        }
        if !ON_LOOP.with(Cell::get) {
            return Err(RasterFault::Unavailable);
        }
        STATE.with(|state| {
            let mut state = state.borrow_mut();
            state.latest = Some(target);
            if let Some(slot) = state.slots.iter_mut().find(|slot| slot.target == target) {
                slot.width = width;
                slot.height = height;
                slot.root = Some(root);
            } else {
                state.slots.push(Slot {
                    target,
                    width,
                    height,
                    root: Some(root),
                });
            }
        });
        Ok(Frame {
            format: FrameFormat::Png,
            width,
            height,
            bytes: Vec::new(),
        })
    }

    fn forget(&self, target: DrawTarget) {
        STATE.with(|state| {
            let mut state = state.borrow_mut();
            state.slots.retain(|slot| slot.target != target);
            if state.latest == Some(target) {
                state.latest = None;
            }
        });
    }
}
