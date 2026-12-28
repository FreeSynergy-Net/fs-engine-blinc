//! The built-in drawers of the trusted layer: the frame with the program identity, the AI mark, the safe zone and the vault or door
//! prompt. They are NOT in the registry of block drawers: no client block name can reach them, and they are drawn last, above the
//! whole client tree.
//!
//! Pattern: Adapter – the layer is plain data of the contract; every surface is placed at the geometry the compositor sent.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_engine_contract::{AiMark, Geometry, PromptKind, TrustedLayer};

fn placed(class: &str, geometry: Geometry) -> Div {
    #[allow(clippy::cast_precision_loss)]
    let (x, y, width, height) = (
        geometry.x() as f32,
        geometry.y() as f32,
        geometry.width() as f32,
        geometry.height() as f32,
    );
    // an overlay root, like the open menu lines of a client: Blinc paints overlay roots after the main batch, in tree order, and the trusted
    // surfaces are the last children of the window, so nothing a client draws (body text or a menu line) can paint above them
    div()
        .class(class)
        .absolute()
        .left(x)
        .top(y)
        .w(width)
        .h(height)
        .overlay_root()
}

/// The surfaces of the layer, in the order they are drawn (the prompt last, above everything).
pub fn surfaces(layer: &TrustedLayer) -> Vec<Div> {
    let mut all = Vec::new();
    if let Some(frame) = layer.frame() {
        let mut bar = placed("fs-trusted-frame", frame.geometry)
            .child(
                div()
                    .class("fs-trusted-frame-icon")
                    .attr("data-icon", frame.icon.as_str()),
            )
            .child(
                div()
                    .class("fs-trusted-frame-program")
                    .child(text(frame.program.as_str())),
            );
        if layer.ai_mark() == Some(AiMark::Present) {
            bar = bar.child(div().class("fs-trusted-ai-mark").child(text("AI")));
        }
        all.push(bar);
    }
    if let Some(zone) = layer.safe_zone() {
        all.push(placed("fs-trusted-safe-zone", zone));
    }
    if let Some(prompt) = layer.prompt() {
        let kind = match prompt.kind {
            PromptKind::Vault => "fs-trusted-prompt-vault",
            PromptKind::Door => "fs-trusted-prompt-door",
        };
        all.push(
            placed("fs-trusted-prompt", prompt.geometry)
                .class(kind)
                .child(
                    div()
                        .class("fs-trusted-prompt-title")
                        .child(text(prompt.title.as_str())),
                ),
        );
    }
    all
}
