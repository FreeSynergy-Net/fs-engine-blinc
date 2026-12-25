//! `fs-engine-blinc`: the 2D engine of the compositor on Blinc. It implements `EngineDraw`: it checks the scene, builds one element
//! per client node with the drawer of its block, draws the trusted layer last with its own built-in drawers and answers the frame.
//! The engine reads no record, calls no module and decides no action: a gesture goes back as a [`SceneEvent`] aimed at a node id.
//!
//! First light: the block `empty-state`; the other blocks of `fs-core-blocks` join one by one. The raster step (element to frame)
//! is a port ([`Raster`]); the Blinc raster is the next head, a fake serves the tests.
//!
//! Pattern: Adapter (scene in, Blinc element out) with a Registry of drawers found by block name.

#![deny(missing_docs)]
#![warn(clippy::pedantic)]
#![allow(clippy::must_use_candidate)]

mod blocks;
mod drawers;
mod engine;
mod raster;

pub use drawers::{Drawer, Drawers};
pub use engine::BlincEngine;
pub use raster::{BlincRaster, Raster, RasterFault};

/// What the tests of the drawers need to see (the drawers themselves are found through [`Drawers`]).
pub mod blocks_parts {
    pub use crate::blocks::empty_state::PARTS_USED as EMPTY_STATE;
    pub use crate::blocks::empty_state::draw_values as draw_empty_state;
}
