//! The raster port: an element becomes a frame.
//!
//! Pattern: Port – the Blinc raster (a window or an offscreen target) sits behind it; the tests use a fake.

use blinc_layout::div::Div;
use fs_core_engine_contract::{DrawTarget, Frame, FrameFormat};
use image::ImageEncoder;

/// Why a raster fails.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RasterFault {
    /// The raster cannot draw at this size.
    Size,
    /// The raster cannot answer this format.
    Format,
    /// There is no graphics adapter to draw on, or the drawing failed.
    Unavailable,
}

/// Turns the element of a window into a frame.
pub trait Raster {
    /// Draws `root` (the element of the window `target`) at `width` x `height` pixels. The target names the window, so one raster
    /// serves several windows (a live raster keeps one slot per target). An offscreen raster answers the pixels in the frame; a live
    /// raster presents the element on screen and answers a frame with EMPTY bytes.
    ///
    /// # Errors
    /// A [`RasterFault`].
    fn render(
        &self,
        target: DrawTarget,
        root: Div,
        width: u32,
        height: u32,
        format: FrameFormat,
    ) -> Result<Frame, RasterFault>;

    /// The window `target` is gone: the raster drops what it keeps for it. An offscreen raster keeps nothing.
    fn forget(&self, _target: DrawTarget) {}
}

/// The Blinc raster: the element is built and painted offscreen (`blinc_recorder::Headless`, needs a graphics adapter) and the pixels
/// are encoded as a PNG.
///
/// Pattern: Adapter – Blinc's offscreen UI behind the [`Raster`] port.
#[derive(Clone, Copy, Debug, Default)]
pub struct BlincRaster;

impl BlincRaster {
    /// Starts the theme state Blinc needs before any element is built (once; the look of a scene is applied by the engine later).
    pub fn prepare() {
        if blinc_theme::ThemeState::try_get().is_none() {
            blinc_theme::ThemeState::init_default();
        }
    }

    /// Is there a graphics adapter to draw on? On a Windows runner of GitHub Actions the only adapter is a software one whose texture readback
    /// is invalid (wgpu `Buffer::map_async` validation error), so a hosted Windows run counts as having none: the pixel rows say `NOT RUN` there.
    pub fn available() -> bool {
        if cfg!(windows) && std::env::var_os("GITHUB_ACTIONS").is_some() {
            return false;
        }
        blinc_recorder::testing::Headless::available()
    }
}

impl Raster for BlincRaster {
    fn render(
        &self,
        _target: DrawTarget,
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
        Self::prepare();
        if !Self::available() {
            return Err(RasterFault::Unavailable);
        }
        // The window builds its element again whenever a state it reads changes; a scene is static, so the element is handed over once.
        let once = std::rc::Rc::new(std::cell::RefCell::new(Some(root)));
        let mut ui = blinc_recorder::testing::Headless::new(width, height)
            .map_err(|_| RasterFault::Unavailable)?;
        let take = std::rc::Rc::clone(&once);
        ui.css(crate::look::default_sheet());
        ui.mount(move |_context| {
            take.borrow_mut()
                .take()
                .unwrap_or_else(blinc_layout::div::div)
        });
        let shot = ui.snapshot().map_err(|_| RasterFault::Unavailable)?;
        let mut bytes = Vec::new();
        image::codecs::png::PngEncoder::new(&mut bytes)
            .write_image(
                &shot.data,
                shot.width,
                shot.height,
                image::ExtendedColorType::Rgba8,
            )
            .map_err(|_| RasterFault::Unavailable)?;
        Ok(Frame {
            format: FrameFormat::Png,
            width: shot.width,
            height: shot.height,
            bytes,
        })
    }
}
