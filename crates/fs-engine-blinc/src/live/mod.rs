//! The live window: the same element the offscreen raster paints is shown in a real window of the desktop (Blinc `WindowedApp`).
//!
//! A live raster ([`WindowRaster`]) does not return pixels: it presents. `render` keeps the element in a slot of its window (one slot
//! per `DrawTarget`, so several windows work) on the thread of the event loop, and answers a [`Frame`](fs_core_engine::Frame)
//! with EMPTY bytes; the live host never uses the bytes of a render. [`LiveWindow::run`] builds the next element of the Blinc window from
//! the slots, translates the input of the window into [`RawInput`](fs_core_engine::RawInput) ([`keys`]) and hands it to the host.
//!
//! Pattern: Adapter (Blinc window and input in, the raster port and the input words of the contract out) with a Port for the host.

mod clicks;
mod cursor;
pub mod frame_log;
mod keys;
mod router;
mod run;
mod slots;

/// The window settings of Blinc (title, size); the live window sets `resizable` to false itself.
pub use blinc_app::WindowConfig;
pub use cursor::style_of;
pub use keys::{
    HeldKeys, KeyDown, Modifiers, contract_steps, key_input, key_name, scroll_steps, text_input,
};
pub use run::{GAP, LiveHost, LiveWindow, Presenting, compose, desktop_size};
pub use slots::{Presented, WindowRaster};
