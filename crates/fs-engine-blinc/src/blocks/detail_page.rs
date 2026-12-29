//! The drawer of the block `detail-page`: the page of one object, a head with the title, the summary and the state, then the fields.
//!
//! Pattern: Adapter – the parts are the ones the block names. The node carries `title`, `summary` and `state` (displayed text) and `fields`
//! (a list of nodes, each with the displayed text slots `label` and `value`). A field with no value is drawn with an empty value.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_component::detail_page::{DetailField, DetailPage};
use fs_core_engine_contract::{Node, SceneRefusal, SlotValue};

use super::read::{list_of, more_line, text_of};

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 11] = [
    "root", "head", "face", "title", "summary", "state", "body", "section", "field", "label",
    "more",
];

/// The picture NAME of the slot `slot`, when it carries one (a text of the same name is no picture).
fn picture_of(node: &Node, slot: &str) -> Option<String> {
    node.slots
        .iter()
        .find(|s| s.name.as_str() == slot)
        .and_then(|s| match &s.value {
            SlotValue::Picture(p) => Some(p.as_str().to_owned()),
            _ => None,
        })
}

/// The values the node carries.
pub fn values(node: &Node) -> DetailPage {
    DetailPage {
        face: picture_of(node, "face"),
        title: text_of(node, "title").unwrap_or_default(),
        summary: text_of(node, "summary"),
        state: text_of(node, "state"),
        fields: list_of(node, "fields")
            .iter()
            .map(|f| DetailField {
                label: text_of(f, "label").unwrap_or_default(),
                value: text_of(f, "value").unwrap_or_default(),
            })
            .collect(),
    }
}

/// The element of the page.
pub fn draw_values(page: &DetailPage, more: Option<&str>) -> Div {
    let mut head = div()
        .class("fs-detail-page-head")
        .flex_col()
        .gap(1.0)
        .pb(2.0);
    if let Some(name) = &page.face {
        // a picture NAME: the look and the host resolve it; nothing is drawn that looks like an image when they cannot
        head = head.child(
            div()
                .class("fs-detail-page-face")
                .attr("data-picture", name),
        );
    }
    head = head.child(div().class("fs-detail-page-title").child(text(&page.title)));
    if let Some(summary) = &page.summary {
        head = head.child(div().class("fs-detail-page-summary").child(text(summary)));
    }
    if let Some(state) = &page.state {
        head = head.child(div().class("fs-detail-page-state").child(text(state)));
    }
    let mut section = div().class("fs-detail-page-section").flex_col().gap(2.0);
    for field in page.shown_fields() {
        section = section.child(
            div()
                .class("fs-detail-page-field")
                .flex_col()
                .gap(0.5)
                .child(
                    div()
                        .class("fs-detail-page-label")
                        .child(text(&field.label)),
                )
                .child(
                    div()
                        .class("fs-detail-page-value")
                        .child(text(&field.value)),
                ),
        );
    }
    let mut body = div()
        .class("fs-detail-page-body")
        .flex_col()
        .gap(2.0)
        .child(section);
    if page.hidden() > 0 {
        body = body.child(
            div()
                .class("fs-detail-page-more")
                .child(text(more_line(page.hidden(), more))),
        );
    }
    div()
        .class("fs-detail-page")
        .flex_col()
        .p(3.0)
        .gap(3.0)
        .child(head)
        .child(body)
}

/// The drawer of a scene node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw(node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_values(&values(node), text_of(node, "more").as_deref()))
}
