//! The sample window: the compositor over the fakes of its kit with thirty sample people, so the frontend window can be seen before the
//! program host exists. SAMPLE DATA, no host: an example, not the product; the attach client replaces the fakes in the binary.
//!
//! Pattern: Builder – the compositor and its host from a description and records.

use std::sync::Arc;

use fs_core_compositor::compose::{ComposeSettings, SharedTexts};
use fs_core_compositor::description::{KnownBlocks, Name, ReadLimits, read_description};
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
use sample_data::{DESCRIPTION, RECORDS};

type Ports = PortSet<
    FakeDescriptionSource,
    FakeDoor,
    FakeClock,
    Connection<Arc<BlincEngine<WindowRaster>>>,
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

/// What the sample window shows: the description and the records of its (fake) module. The compiled-in people sample is the default;
/// `--description <file>` and `--records <file>` (with `--form <iri>`, `--module <name>`, `--title <text>`) swap in other data without a rebuild.
struct Sample {
    description: String,
    records: String,
    form: String,
    module: String,
    title: String,
}

impl Sample {
    fn read<I: Iterator<Item = String>>(mut arguments: I) -> Result<Self, String> {
        let mut sample = Self {
            description: DESCRIPTION.to_string(),
            records: RECORDS.to_string(),
            form: "urn:fs:form:person".to_string(),
            module: "people".to_string(),
            title: "People (sample data)".to_string(),
        };
        while let Some(flag) = arguments.next() {
            let value = arguments.next().ok_or(format!("{flag} needs a value"))?;
            let file =
                |path: &str| std::fs::read_to_string(path).map_err(|why| format!("{path}: {why}"));
            match flag.as_str() {
                "--description" => sample.description = file(&value)?,
                "--records" => sample.records = file(&value)?,
                "--form" => sample.form = value,
                "--module" => sample.module = value,
                "--title" => sample.title = value,
                other => return Err(format!("unknown argument {other}")),
            }
        }
        Ok(sample)
    }
}

/// The shared pack of the shell texts (the standard menus are worded ONLY there): the English pack of the shell, `key = text` per line.
/// The real host builds it from the shared pack itself; the sample reads the copy beside it.
fn shell_texts() -> SharedTexts {
    let english = Name::parse("en").expect("a language name");
    include_str!("shell_texts_en.mf2")
        .lines()
        .filter_map(|line| line.split_once(" = "))
        .filter_map(|(key, text)| Some((Name::parse(key.trim())?, text)))
        .fold(SharedTexts::new(), |pack, (key, text)| {
            pack.with(key, english.clone(), text)
        })
}

fn compositor(
    engine: &Arc<BlincEngine<WindowRaster>>,
    frontend: &FrontendRef,
    sample: &Sample,
) -> Compositor<Ports> {
    let blocks = engine.capabilities().blocks;
    let known = KnownBlocks::from_names(blocks.iter().map(BlockName::as_str))
        .expect("the blocks of the engine are block names");
    let description = read_description(&sample.description, &known, ReadLimits::default())
        .expect("the description reads");
    let link = Arc::new(FakeModuleLink::new());
    link.admit_everywhere(
        Admitted {
            module: ModuleName::parse(&sample.module).expect("a module name"),
            need: Need::at_least(1),
        },
        1,
        vec![FormData {
            form: reference(&sample.form),
            pages: vec![sample.records.as_bytes().to_vec()],
        }],
    );
    let parts = Parts {
        descriptions: FakeDescriptionSource::new().with(frontend.clone(), description),
        door: FakeDoor::new(),
        clock: FakeClock::new(),
        draw: Connection::new(engine.clone(), ConnectionAudience::Compositor),
        link: SharedLink(link),
        sink: FakeActionSink::new(),
        ids: FakeNonceSource::new(),
        views: FakeViews::new(),
    };
    // the table of this window is the engine's interactive `grid` block
    let settings = ComposeSettings::standard()
        .with_table_blocks(vec![BlockName::parse("grid").expect("a block name")])
        .with_shared_texts(shell_texts())
        // the popup lines are as wide as the widest sample line (the compositor cannot measure text; the engine sizing them is a card)
        .with_menu_panel_width(360)
        .with_menu_height(32);
    Compositor::new(parts, CompositorLimits::standard(), settings)
}

fn run() -> Result<(), String> {
    let sample = Sample::read(std::env::args().skip(1))?;
    let engine = Arc::new(BlincEngine::new(WindowRaster));
    let frontend = FrontendRef(reference("urn:fs:frontend:people:1"));
    let person = PersonRef {
        id: reference("urn:uuid:0190a000-0000-7000-8000-000000000001"),
        kind: PartyKind::Person,
        frozen_copy: None,
    };
    let compositor = compositor(&engine, &frontend, &sample);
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
        title: sample.title.clone(),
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
