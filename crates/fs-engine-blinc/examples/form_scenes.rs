//! Look check of the `form-field` and `detail-page` drawers in the live window: one window per scene, side by side, all SAMPLE DATA.
//! No input is routed to the scenes (they only show the drawn look). Start it in your own desktop session:
//! `cargo run -p fs-engine-blinc --example form_scenes`. The first run builds Blinc (10 to 20 minutes).

use fs_core_engine_contract::{
    AiMark, BlockName, CheckedScene, ConnectionAudience, DisplayText, DrawTarget, EngineDraw,
    FrameFace, Geometry, IconName, LookName, Node, NodeId, NodeState, Scene, SlotName, SlotValue,
    StateFlag, TrustedLayer,
};
use fs_engine_blinc::live::{LiveHost, LiveWindow, Presenting, WindowConfig, desktop_size};
use fs_engine_blinc::{BlincEngine, WindowRaster};

const WIDTH: u32 = 260;
const HEIGHT: u32 = 420;

fn slot(name: &str) -> SlotName {
    SlotName::parse(name).expect("slot name")
}

fn text(name: &str, value: &str) -> (SlotName, SlotValue) {
    (
        slot(name),
        SlotValue::Text(DisplayText::new(value).expect("text")),
    )
}

fn flag(name: &str, value: bool) -> (SlotName, SlotValue) {
    (slot(name), SlotValue::Flag(value))
}

fn node(id: u64, block: &str) -> Node {
    Node::new(
        NodeId::new(id),
        BlockName::parse(block).expect("block"),
        Geometry::new(0, 32, WIDTH, HEIGHT - 32).expect("geometry"),
    )
}

fn with_text(node: Node, name: &str, value: &str) -> Node {
    let (n, v) = text(name, value);
    node.with_slot(n, v)
}

fn with_flag(node: Node, name: &str, value: bool) -> Node {
    let (n, v) = flag(name, value);
    node.with_slot(n, v)
}

fn choice(id: u64, label: &str, checked: bool) -> Node {
    with_flag(
        with_text(node(id, "text"), "label", label),
        "checked",
        checked,
    )
}

fn field(label: &str, value: &str) -> Node {
    with_text(
        with_text(node(1, "form-field"), "label", label),
        "value",
        value,
    )
}

/// One scene per window: the states of a form row, then the detail page.
fn scenes() -> Vec<Node> {
    let required_invalid = with_text(
        with_flag(field("Name", "A"), "required", true),
        "problem",
        "needs at least two letters",
    );
    let mut disabled_focus = with_text(
        field("Mail", "ada@example.org"),
        "hint",
        "locked by the owner",
    );
    disabled_focus.state = NodeState::default()
        .with(StateFlag::Disabled)
        .with(StateFlag::Focused);
    let placeholder = with_text(
        with_text(field("Nickname", ""), "placeholder", "type a name"),
        "hint",
        "shown to others",
    );
    let many_choices = {
        let choices: Vec<Node> = (0..60)
            .map(|n| choice(100 + n, &format!("Choice {n}"), n % 7 == 0))
            .collect();
        node(1, "form-field")
            .with_slot(slot("choices"), SlotValue::List(choices))
            .with_slot(text("label", "Colours").0, text("label", "Colours").1)
    };
    let display = with_flag(field("Name", "Ada Lovelace"), "display", true);
    let value = |id: u64, content: &str| with_text(node(id, "text"), "text", content);
    let mail = with_text(with_text(node(11, "text"), "label", "Mail"), "icon", "mail").with_slot(
        slot("values"),
        SlotValue::List(vec![
            value(111, "a@example.org"),
            value(112, "b@example.org"),
        ]),
    );
    let section = with_text(node(10, "text"), "title", "Contact")
        .with_slot(slot("fields"), SlotValue::List(vec![mail]));
    let more = with_text(node(20, "text"), "title", "About").with_slot(
        slot("fields"),
        SlotValue::List(vec![
            with_text(with_text(node(21, "text"), "label", "Note"), "icon", "note").with_slot(
                slot("values"),
                SlotValue::List(vec![value(211, "first programmer")]),
            ),
        ]),
    );
    let face = with_text(node(5, "avatar"), "name", "Ada Lovelace");
    let detail = with_flag(
        with_text(
            with_text(node(1, "detail-page"), "title", "Ada"),
            "mark",
            "AI",
        ),
        "editing",
        true,
    )
    .with_slot(slot("face"), SlotValue::List(vec![face]))
    .with_slot(slot("sections"), SlotValue::List(vec![section, more]));
    vec![
        required_invalid,
        disabled_focus,
        placeholder,
        many_choices,
        display,
        detail,
    ]
}

fn scene_of(root: Node) -> Scene {
    let frame = FrameFace {
        program: DisplayText::new("Look check (SAMPLE DATA)").expect("text"),
        icon: IconName::parse("tasks").expect("icon"),
        geometry: Geometry::new(0, 0, WIDTH, 28).expect("frame"),
    };
    let trusted = TrustedLayer::new(
        frame,
        AiMark::Absent,
        Geometry::new(0, 28, WIDTH, 4).expect("zone"),
        None,
    );
    Scene::new(LookName::parse("default").expect("look"), root, trusted)
}

struct Scenes {
    engine: BlincEngine<WindowRaster>,
}

impl Scenes {
    fn draw_all(&self) -> Result<(), String> {
        for (at, root) in scenes().into_iter().enumerate() {
            let scene = scene_of(root);
            let checked: CheckedScene<'_> = scene
                .check_for(ConnectionAudience::Compositor)
                .map_err(|why| format!("the scene is refused: {why:?}"))?;
            self.engine
                .draw(DrawTarget(at as u64 + 1), checked)
                .map_err(|why| format!("a scene was not drawn: {why:?}"))?;
        }
        Ok(())
    }
}

impl LiveHost for Scenes {
    fn open(&mut self) -> Result<(), String> {
        self.draw_all()
    }

    fn redraw(&mut self) -> Result<Presenting, String> {
        self.draw_all().map(|()| Presenting::Keep)
    }

    fn input(&mut self, _target: DrawTarget, _raw: fs_core_engine_contract::RawInput) -> bool {
        false
    }
}

fn main() {
    let sizes = vec![(WIDTH, HEIGHT); scenes().len()];
    let (width, height) = desktop_size(&sizes);
    let config = WindowConfig {
        title: "form-field and detail-page look check (SAMPLE DATA)".to_owned(),
        width,
        height,
        ..WindowConfig::default()
    };
    let host = Scenes {
        engine: BlincEngine::new(WindowRaster),
    };
    if let Err(why) = LiveWindow::run(config, host) {
        eprintln!("form scenes: {why}");
        std::process::exit(1);
    }
}
