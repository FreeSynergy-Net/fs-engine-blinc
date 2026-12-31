//! The drawer of the block `detail-page`: the page of one object, a head with the title, the summary, the state and a mark line, then the
//! sections of fields.
//!
//! Pattern: Adapter – the parts are the ones the block names. The node carries `title`, `summary`, `state` and `mark` (displayed text), the
//! flag `editing`, `face` (a list with one node of the block `avatar`) and `sections` (a list of nodes, each with the text `title` and a list `fields`; a field node has the text `label`, the text
//! `icon` (the name of an icon, set as a class `fs-icon-<name>` so the look places it) and a list `values` of nodes with the text `text`).
//! A field with no value is drawn with one empty value. In the state `editing` every field is drawn as a row of the block `form-field`.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_compositor_component::detail_page::{DetailField, DetailPage, DetailSection};
use fs_core_compositor_component::form_field::FieldVariant;
use fs_core_engine::{Node, SceneRefusal};

use super::avatar;
use super::form_field;
use super::read::{flag_of, list_of, more_line, text_of};

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 12] = [
    "root", "head", "title", "face", "summary", "state", "body", "section", "bar", "field",
    "label", "more",
];

/// The values the node carries.
pub fn values(node: &Node) -> DetailPage {
    DetailPage {
        title: text_of(node, "title").unwrap_or_default(),
        summary: text_of(node, "summary"),
        state: text_of(node, "state"),
        mark: text_of(node, "mark"),
        face: list_of(node, "face").first().map(avatar::values),
        sections: list_of(node, "sections")
            .iter()
            .map(|section| DetailSection {
                title: text_of(section, "title").unwrap_or_default(),
                fields: list_of(section, "fields")
                    .iter()
                    .map(|field| DetailField {
                        label: text_of(field, "label").unwrap_or_default(),
                        values: list_of(field, "values")
                            .iter()
                            .filter_map(|v| text_of(v, "text"))
                            .collect(),
                        icon: text_of(field, "icon"),
                    })
                    .collect(),
            })
            .collect(),
        editing: flag_of(node, "editing"),
    }
}

/// The class of the icon of a field: only a plain icon name becomes a class, so a name from a scene can never attach the classes of
/// another block (the trusted layer has its own look).
pub fn icon_class(field: &DetailField) -> Option<String> {
    field.icon_name().map(|name| format!("fs-icon-{name}"))
}

/// The line that says how many values of a field are not drawn, when some are cut.
pub fn field_more(field: &DetailField) -> Option<String> {
    match field.hidden_values() {
        0 => None,
        hidden => Some(more_line(hidden, None)),
    }
}

/// The element of a field in the reading state: the label over one value per shown value.
fn read_field(field: &DetailField) -> Div {
    let mut element = div()
        .class("fs-detail-page-field")
        .flex_col()
        .gap(0.5)
        .child(
            div()
                .class("fs-detail-page-label")
                .child(text(&field.label)),
        );
    if let Some(class) = icon_class(field) {
        element = element.class(class);
    }
    for value in field.shown_values() {
        element = element.child(div().class("fs-detail-page-value").child(text(value)));
    }
    if let Some(line) = field_more(field) {
        element = element.child(div().class("fs-detail-page-more").child(text(line)));
    }
    element
}

/// The element of one section: its heading, when it has one, and its fields.
fn section(shown: &DetailSection, editing: bool) -> Div {
    let mut element = div().class("fs-detail-page-section").flex_col().gap(2.0);
    if !shown.title.is_empty() {
        element = element.child(div().class("fs-detail-page-bar").child(text(&shown.title)));
    }
    for field in &shown.fields {
        if editing {
            // one row per value: a save drops none of them
            for row in field.form_rows(FieldVariant::Input) {
                element = element.child(form_field::draw_values(&row, None));
            }
            if let Some(line) = field_more(field) {
                element = element.child(div().class("fs-detail-page-more").child(text(line)));
            }
        } else {
            element = element.child(read_field(field));
        }
    }
    element
}

/// The element of the page.
pub fn draw_values(page: &DetailPage, more: Option<&str>) -> Div {
    let mut title = div()
        .class("fs-detail-page-title")
        .flex_row()
        .gap(2.0)
        .child(text(&page.title));
    if let Some(face) = &page.face {
        title = title.child(
            div()
                .class("fs-detail-page-face")
                .child(avatar::draw_values(face)),
        );
    }
    let mut head = div()
        .class("fs-detail-page-head")
        .flex_col()
        .gap(1.0)
        .pb(2.0)
        .child(title);
    if let Some(summary) = &page.summary {
        head = head.child(div().class("fs-detail-page-summary").child(text(summary)));
    }
    if let Some(state) = &page.state {
        head = head.child(div().class("fs-detail-page-state").child(text(state)));
    }
    if let Some(mark) = &page.mark {
        head = head.child(div().class("fs-detail-page-mark").child(text(mark)));
    }
    let mut body = div().class("fs-detail-page-body").flex_col().gap(3.0);
    for shown in page.shown_sections() {
        body = body.child(section(&shown, page.editing));
    }
    if page.hidden() > 0 {
        body = body.child(
            div()
                .class("fs-detail-page-more")
                .child(text(more_line(page.hidden(), more))),
        );
    }
    let mut root = div().class("fs-detail-page");
    for state in page.states() {
        root = root.class(format!("fs-detail-page-{state}"));
    }
    root.flex_col().p(3.0).gap(3.0).child(head).child(body)
}

/// The drawer of a scene node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw(node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_values(&values(node), text_of(node, "more").as_deref()))
}
