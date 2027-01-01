//! The live host of the window: the compositor's view of one person, the window it opened and the target of its picture.
//!
//! Pattern: Adapter – the live host (`LiveHost`) over one `StampedView` of the compositor.

use std::sync::Arc;

use fs_core_compositor::windows::{Ports, StampedView};
use fs_core_compositor_contract::{
    ActorRef, Engine, FrontendRef, OpenWindow, RENDER_SIZE_CODE_CEILING, Size, SizeCeiling,
    WindowRef,
};
use fs_core_engine::{Cursor, DrawTarget, RawInput};
use fs_core_value::PersonRef;
use fs_engine_blinc::live::{LiveHost, Presenting};
use fs_engine_blinc::{BlincEngine, WindowRaster};

/// The window of the host: the compositor's view of one person, the window it opened and the target of its picture.
pub struct WindowHost<P: Ports> {
    pub engine: Arc<BlincEngine<WindowRaster>>,
    pub view: StampedView<P>,
    pub person: PersonRef,
    pub frontend: FrontendRef,
    pub window: Option<(WindowRef, DrawTarget)>,
}

impl<P: Ports> LiveHost for WindowHost<P> {
    fn open(&mut self) -> Result<(), String> {
        let request = OpenWindow::new(self.frontend.clone(), ActorRef(self.person.clone()));
        let window = self.view.open(request).map_err(|why| format!("{why:?}"))?;
        let target = WindowRaster::latest().ok_or("the window was not drawn")?;
        self.window = Some((window, target));
        Ok(())
    }

    fn redraw(&mut self) -> Result<Presenting, String> {
        self.view
            .redraw_all()
            .map_err(|why| format!("{why:?}"))
            .map(|_| Presenting::Keep)
    }

    fn input(&mut self, target: DrawTarget, raw: RawInput) -> bool {
        match self.window {
            Some((window, mine)) if mine == target => self.view.input(window, raw).is_ok(),
            _ => false,
        }
    }

    fn resizable(&self) -> bool {
        true
    }

    fn resize(&mut self, width: u32, height: u32) -> Result<(), String> {
        match self.window {
            Some((window, _)) => {
                // the compositor checks its own ceiling again; this one is the code ceiling every table keeps at most
                let ceiling =
                    SizeCeiling::new(RENDER_SIZE_CODE_CEILING).map_err(|why| format!("{why:?}"))?;
                let size = Size::new(width, height, ceiling).map_err(|why| format!("{why:?}"))?;
                self.view
                    .resize(window, size)
                    .map_err(|why| format!("{why:?}"))
            }
            None => Ok(()),
        }
    }

    fn cursor_of(&self, target: DrawTarget) -> Cursor {
        self.engine.cursor_of(target)
    }
}
