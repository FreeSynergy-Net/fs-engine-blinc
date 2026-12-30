//! The sample window: the compositor over the fakes of its kit with thirty sample people, so the frontend window can be seen before the
//! program host exists. SAMPLE DATA, no host: an example, not the product; the attach client replaces the fakes in the binary.
//!
//! Pattern: Builder – the compositor and its host from a description and records.

use std::sync::Arc;

use fs_core_compositor::compose::ComposeSettings;
use fs_core_compositor::description::{KnownBlocks, ReadLimits, read_description};
use fs_core_compositor::windows::{Compositor, CompositorLimits, Connection, Parts};
use fs_core_compositor_contract::FrontendRef;
use fs_core_compositor_kit::{
    FakeActionSink, FakeClock, FakeDescriptionSource, FakeDoor, FakeModuleLink, FakeNonceSource,
    FakeViews, SharedLink,
};
use fs_core_compositor_sources::{Admitted, FormData, ModuleName, Need};
use fs_core_engine::{BlockName, ConnectionAudience, EngineDraw};
use fs_core_value::{PartyKind, PersonRef, Reference};
use fs_engine_blinc::live::{LiveWindow, WindowConfig, desktop_size};
use fs_engine_blinc::{BlincEngine, WindowRaster};

mod sample_data;

use fs_core_compositor::windows::PortSet;
use fs_engine_blinc_window::host::WindowHost;
use fs_engine_blinc_window::shared::Shared;
use sample_data::{DESCRIPTION, RECORDS};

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

/// The size of the sample window in logical pixels.
const SIZE: (u32, u32) = (800, 600);

fn reference(text: &str) -> Reference {
    Reference::parse(text).expect("a valid reference")
}

fn compositor(
    engine: &Arc<BlincEngine<WindowRaster>>,
    frontend: &FrontendRef,
) -> Compositor<Ports> {
    let blocks = engine.capabilities().blocks;
    let known = KnownBlocks::from_names(blocks.iter().map(BlockName::as_str))
        .expect("the blocks of the engine are block names");
    let description = read_description(DESCRIPTION, &known, ReadLimits::default())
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
            pages: vec![RECORDS.as_bytes().to_vec()],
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

fn run() -> Result<(), String> {
    let engine = Arc::new(BlincEngine::new(WindowRaster));
    let frontend = FrontendRef(reference("urn:fs:frontend:people:1"));
    let person = PersonRef {
        id: reference("urn:uuid:0190a000-0000-7000-8000-000000000001"),
        kind: PartyKind::Person,
        frozen_copy: None,
    };
    let compositor = compositor(&engine, &frontend);
    let view = compositor.as_subject(person.clone());
    let host = WindowHost {
        engine,
        view,
        person,
        frontend,
        window: None,
    };
    let (width, height) = desktop_size(&[SIZE]);
    let config = WindowConfig {
        title: "People (sample data)".into(),
        width,
        height,
        ..WindowConfig::default()
    };
    LiveWindow::run(config, host)
}

fn main() {
    if let Err(why) = run() {
        eprintln!("people sample window: {why}");
        std::process::exit(1);
    }
}
