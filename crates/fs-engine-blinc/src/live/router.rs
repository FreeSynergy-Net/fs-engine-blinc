//! The routing of the live window: the input of the Blinc window goes to the window under the pointer, with the position inside that window.
//!
//! Pattern: Mediator – one router between the Blinc event handlers of the window and the host.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use blinc_layout::div::Div;
use blinc_layout::event_handler::EventContext;
use fs_core_engine::{DrawTarget, Gesture, Point, RawInput};

use super::clicks::Clicks;
use super::keys::{HeldKeys, KeyDown, Modifiers, contract_steps, key_input, text_input};
use super::run::{LiveHost, LiveWindow};

/// One window in the row: its target and its box in the live window.
#[derive(Clone, Copy)]
pub(super) struct Placed {
    pub(super) target: DrawTarget,
    pub(super) x: u32,
    pub(super) width: u32,
    pub(super) height: u32,
}

/// The routing state of the live window (one thread).
pub(super) struct Router {
    pub(super) host: RefCell<Box<dyn LiveHost>>,
    pub(super) placed: RefCell<Vec<Placed>>,
    pub(super) focus: Cell<Option<DrawTarget>>,
    pub(super) held: RefCell<HeldKeys>,
    /// The memory of the last left press (for the double click).
    pub(super) clicks: Clicks,
}

/// The position of the pointer in the window, in whole logical pixels.
#[allow(clippy::cast_possible_truncation)]
fn window_point(ctx: &EventContext) -> Point {
    Point {
        x: ctx.mouse_x.floor() as i32,
        y: ctx.mouse_y.floor() as i32,
    }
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

    pub(super) fn attach(self: &Rc<Self>, root: Div) -> Div {
        let (down, up, moved, wheel) = (self.clone(), self.clone(), self.clone(), self.clone());
        let (keys, released, typed, blur) =
            (self.clone(), self.clone(), self.clone(), self.clone());
        root.on_mouse_down(move |ctx| match ctx.mouse_button {
            0 => {
                down.clicks.press(window_point(ctx));
                down.pointer(ctx, Gesture::Press);
            }
            // Blinc numbers the buttons 0 left, 1 middle, 2 right (event_router.rs)
            2 => down.pointer(ctx, Gesture::ContextRequest),
            _ => {}
        })
        .on_mouse_up(move |ctx| {
            if ctx.mouse_button == 0 {
                up.pointer(ctx, Gesture::Release);
                // the double click comes AFTER the press and the release of its second press
                if up.clicks.take_second() {
                    up.pointer(ctx, Gesture::DoubleClick);
                }
            }
        })
        .on_mouse_move(move |ctx| moved.pointer(ctx, Gesture::Move))
        .on_scroll(move |ctx| {
            super::frame_log::wheel_event();
            let (horizontal, vertical) = (
                contract_steps(ctx.scroll_delta_x),
                contract_steps(ctx.scroll_delta_y),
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
