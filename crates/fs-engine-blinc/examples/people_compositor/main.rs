//! The first people window through the compositor, all SAMPLE DATA, no host: the compositor (the window table over the fakes of its kit)
//! composes a table of thirty people from a description and records, the engine draws it in the live Blinc window, and every input of the
//! window goes into the compositor (sort by a head, drag a column border, scroll, double click for the best fit), which draws the window
//! again. Nothing of that logic is in this file: it is a record kind, sample rows and the start call.
//!
//! Pattern: Adapter – the live host (`LiveHost`) over one `StampedView` of the compositor.

mod data;

use std::sync::Arc;

use fs_core_compositor::compose::ComposeSettings;
use fs_core_compositor::description::{KnownBlocks, ReadLimits, read_description};
use fs_core_compositor::windows::{
    Compositor, CompositorLimits, Connection, Parts, PortSet, StampedView,
};
use fs_core_compositor_contract::{ActorRef, Engine, FrontendRef, OpenWindow, WindowRef};
use fs_core_compositor_kit::{
    FakeActionSink, FakeClock, FakeDescriptionSource, FakeDoor, FakeModuleLink, FakeNonceSource,
    FakeViews, SharedLink,
};
use fs_core_compositor_sources::{Admitted, FormData, ModuleName, Need};
use fs_core_engine::{
    BlockName, CheckedScene, ConnectionAudience, Cursor, DrawTarget, EngineCapabilities,
    EngineDraw, Frame, NodeId, RawInput, SceneEvent, SceneRefusal, SetText, TrustedEvent,
};
use fs_core_value::{PartyKind, PersonRef, Reference};
use fs_engine_blinc::live::{LiveHost, LiveWindow, Presenting, WindowConfig, desktop_size};
use fs_engine_blinc::{BlincEngine, WindowRaster};

type Blinc = BlincEngine<WindowRaster>;

/// The engine behind the connection of the compositor, shared with the live host (it reads the cursor from it).
struct Shared(Arc<Blinc>);

impl EngineDraw for Shared {
    fn capabilities(&self) -> EngineCapabilities {
        self.0.capabilities()
    }
    fn draw(&self, target: DrawTarget, scene: CheckedScene<'_>) -> Result<Frame, SceneRefusal> {
        self.0.draw(target, scene)
    }
    fn deliver_client(&self, target: DrawTarget) -> Vec<SceneEvent> {
        self.0.deliver_client(target)
    }
    fn deliver_trusted(
        &self,
        target: DrawTarget,
        audience: ConnectionAudience,
    ) -> Result<Vec<TrustedEvent>, SceneRefusal> {
        self.0.deliver_trusted(target, audience)
    }
    fn set_text(
        &self,
        target: DrawTarget,
        node: NodeId,
        text: SetText,
    ) -> Result<(), SceneRefusal> {
        self.0.set_text(target, node, text)
    }
    fn set_cursor(&self, target: DrawTarget, cursor: Cursor) {
        self.0.set_cursor(target, cursor);
    }
    fn forget(&self, target: DrawTarget) {
        self.0.forget(target);
    }
    fn fit_width(&self, target: DrawTarget, node: NodeId, column: u32) -> Option<u32> {
        self.0.fit_width(target, node, column)
    }
}

type Ports = PortSet<
    FakeDescriptionSource,
    FakeDoor,
    FakeClock,
    Connection<Shared>,
    SharedLink,
    FakeActionSink,
    FakeNonceSource,
    FakeViews,
>;

fn reference(text: &str) -> Reference {
    Reference::parse(text).expect("a valid reference")
}

/// The window of the host: the compositor's view of one person, the window it opened and the target of its picture.
struct People {
    engine: Arc<Blinc>,
    view: StampedView<Ports>,
    person: PersonRef,
    frontend: FrontendRef,
    window: Option<(WindowRef, DrawTarget)>,
}

impl LiveHost for People {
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

    fn cursor_of(&self, target: DrawTarget) -> Cursor {
        self.engine.cursor_of(target)
    }
}

fn compositor(engine: &Arc<Blinc>, frontend: &FrontendRef) -> Compositor<Ports> {
    let blocks = engine.capabilities().blocks;
    let known = KnownBlocks::from_names(blocks.iter().map(|block| block.as_str()))
        .expect("the blocks of the engine are block names");
    let description = read_description(data::DESCRIPTION, &known, ReadLimits::default())
        .expect("the description reads");
    let link = Arc::new(FakeModuleLink::new());
    link.admit_everywhere(
        Admitted {
            module: ModuleName::parse("people").expect("a module name"),
            need: Need::at_least(1),
        },
        1,
        vec![FormData {
            form: reference("urn:fs:form:person"),
            pages: vec![data::RECORDS.as_bytes().to_vec()],
        }],
    );
    let parts = Parts {
        descriptions: FakeDescriptionSource::new().with(frontend.clone(), description),
        door: FakeDoor::new(),
        clock: FakeClock::new(),
        draw: Connection::new(Shared(engine.clone()), ConnectionAudience::Compositor),
        link: SharedLink(link),
        sink: FakeActionSink::new(),
        ids: FakeNonceSource::new(),
        views: FakeViews::new(),
    };
    // the table of this window is the engine's interactive `grid` block
    let settings = ComposeSettings::standard()
        .with_table_blocks(vec![BlockName::parse("grid").expect("a block name")]);
    Compositor::new(parts, CompositorLimits::standard(), settings)
}

fn main() {
    let engine = Arc::new(BlincEngine::new(WindowRaster));
    let frontend = FrontendRef(reference("urn:fs:frontend:people:1"));
    let person = PersonRef {
        id: reference("urn:uuid:0190a000-0000-7000-8000-000000000001"),
        kind: PartyKind::Person,
        frozen_copy: None,
    };
    let compositor = compositor(&engine, &frontend);
    let view = compositor.as_subject(person.clone());
    let host = People {
        engine,
        view,
        person,
        frontend,
        window: None,
    };
    let (width, height) = desktop_size(&[(800, 600)]);
    let config = WindowConfig {
        title: "People (sample data)".into(),
        width,
        height,
        ..WindowConfig::default()
    };
    if let Err(why) = LiveWindow::run(config, host) {
        eprintln!("people window: {why}");
        std::process::exit(1);
    }
}
