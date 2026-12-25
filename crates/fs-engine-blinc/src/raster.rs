//! The raster port: an element becomes a frame.
//!
//! Pattern: Port – the Blinc raster (a window or an offscreen target) sits behind it; the tests use a fake.

use blinc_layout::div::Div;
use fs_core_compositor_scene::{Frame, FrameFormat};

/// Why a raster fails.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RasterFault {
    /// The raster cannot draw at this size.
    Size,
    /// The raster cannot answer this format.
    Format,
}

/// Turns the element of a window into a frame.
pub trait Raster {
    /// Draws `root` at `width` x `height` pixels.
    ///
    /// # Errors
    /// A [`RasterFault`].
    fn render(
        &self,
        root: Div,
        width: u32,
        height: u32,
        format: FrameFormat,
    ) -> Result<Frame, RasterFault>;
}
