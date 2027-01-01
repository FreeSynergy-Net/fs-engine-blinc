//! The drawer of the block `form-field`: one row of a form, a label with a value or an input, choices, a hint and the states.
//!
//! Pattern: Adapter – the parts are the ones the block names (`root`, `label`, `value`, `input`, `choices`, `hint`). The node carries the
//! displayed text slots `label`, `value`, `placeholder`, `hint` and `problem`, the flags `required` and `display`, and
//! `choices` (a list of nodes, each with the text slot `label` and the flag `checked`; the key is the id of its node).
//! The states `disabled` and `focus` are the state flags of the node (`Disabled`, `Focused`), as in the menu blocks. A state is shown by
//! a class AND by a mark that is not a colour: `*` after the label of a required row, `!` before the problem, a `|` in the input that has
//! the focus, `[x]` and `[ ]` before the choices. A secret value arrives masked in the node and is drawn as it is.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_compositor_component::form_field::{FieldChoice, FieldVariant, FormField};
use fs_core_engine::{Node, SceneRefusal, StateFlag};

use super::read::{flag_of, list_of, more_line, text_of};

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 6] = ["root", "label", "value", "input", "choices", "hint"];

/// The mark after the label of a required row.
pub const REQUIRED_MARK: &str = "*";
/// The mark before the words of a problem.
pub const PROBLEM_MARK: &str = "!";
/// The caret in the input that has the focus.
pub const FOCUS_MARK: &str = "|";
/// The mark after the label of a disabled row.
pub const DISABLED_MARK: &str = "(off)";
/// The mark before the text of an empty input that shows its placeholder (so it is never read as a value).
pub const PLACEHOLDER_MARK: &str = "~";
/// The tick of a chosen choice.
pub const CHECKED_MARK: &str = "[x]";
/// The tick of a choice that is not chosen.
pub const UNCHECKED_MARK: &str = "[ ]";

/// The values the node carries.
pub fn values(node: &Node) -> FormField {
    FormField {
        // the compositor gives the words of a form row as the `title` of its place (the description names it with `title = "label-*"`)
        label: text_of(node, "label")
            .or_else(|| text_of(node, "title"))
            .unwrap_or_default(),
        value: text_of(node, "value").unwrap_or_default(),
        placeholder: text_of(node, "placeholder"),
        choices: list_of(node, "choices")
            .iter()
            .map(|c| FieldChoice {
                key: c.id.value().to_string(),
                label: text_of(c, "label").unwrap_or_default(),
                checked: flag_of(c, "checked"),
            })
            .collect(),
        hint: text_of(node, "hint"),
        problem: text_of(node, "problem"),
        required: flag_of(node, "required"),
        disabled: node.state.has(StateFlag::Disabled),
        focused: node.state.has(StateFlag::Focused),
        variant: if flag_of(node, "display") {
            FieldVariant::Display
        } else {
            FieldVariant::Input
        },
    }
}

/// The label with the mark of a required row.
pub fn label_text(view: &FormField) -> String {
    let mut label = view.label.clone();
    if view.required {
        label = format!("{label} {REQUIRED_MARK}");
    }
    if view.disabled {
        label = format!("{label} {DISABLED_MARK}");
    }
    label
}

/// The text of the input: the value as it is, or the placeholder with its mark.
pub fn input_words(view: &FormField) -> Option<String> {
    if view.value.is_empty() {
        view.placeholder
            .as_deref()
            .map(|p| format!("{PLACEHOLDER_MARK} {p}"))
    } else {
        Some(view.value.clone())
    }
}

/// The line under a cut set of choices: how many are not drawn and how many of them are ticked.
pub fn more_choices_text(view: &FormField, more: Option<&str>) -> String {
    let line = more_line(view.hidden_choices(), more);
    match view.hidden_checked() {
        0 => line,
        ticked => format!("{line} ({ticked} {CHECKED_MARK})"),
    }
}

/// The tick before a choice.
pub const fn tick_of(choice: &FieldChoice) -> &'static str {
    if choice.checked {
        CHECKED_MARK
    } else {
        UNCHECKED_MARK
    }
}

/// The words under the row: the problem with its mark, else the hint (none for a display row).
pub fn note_text(view: &FormField) -> Option<String> {
    let note = view.note()?;
    Some(if view.problem.is_some() {
        format!("{PROBLEM_MARK} {note}")
    } else {
        note.to_owned()
    })
}

/// The input: the choices when there are some, else the typed text or the placeholder, with the caret while it has the focus.
fn input(view: &FormField, more: Option<&str>) -> Div {
    if !view.choices.is_empty() {
        let mut list = div().class("fs-form-field-choices").flex_col().gap(1.0);
        for choice in view.shown_choices() {
            let mark = tick_of(choice);
            let mut item = div().class("fs-form-field-choice").flex_row().gap(1.0);
            if choice.checked {
                item = item.class("fs-form-field-choice-checked");
            }
            list = list.child(item.child(text(mark)).child(text(&choice.label)));
        }
        if view.hidden_choices() > 0 {
            list = list.child(text(more_choices_text(view, more)));
        }
        return list;
    }
    let mut box_ = div().class("fs-form-field-input").flex_row().gap(1.0);
    if view.value.is_empty() {
        box_ = box_.class("fs-form-field-placeholder");
    }
    if let Some(shown) = input_words(view) {
        box_ = box_.child(text(shown));
    }
    if view.focused {
        box_ = box_
            .class("fs-form-field-focus")
            .child(div().class("fs-form-field-caret").child(text(FOCUS_MARK)));
    }
    box_
}

/// The element of the row.
pub fn draw_values(view: &FormField, more: Option<&str>) -> Div {
    let mut root = div().class("fs-form-field");
    for state in view.states() {
        root = root.class(format!("fs-form-field-{state}"));
    }
    let label = div()
        .class("fs-form-field-label")
        .child(text(label_text(view)));
    if view.variant == FieldVariant::Display {
        // a key and value row: the label is the key
        return root
            .class("fs-form-field-display")
            .flex_row()
            .gap(2.0)
            .child(label)
            .child(
                div()
                    .class("fs-form-field-value")
                    .child(text(view.display_value())),
            );
    }
    root = root
        .flex_col()
        .gap(1.0)
        .child(label)
        .child(input(view, more));
    if let Some(words) = note_text(view) {
        let mut line = div().class("fs-form-field-hint");
        if view.problem.is_some() {
            line = line.class("fs-form-field-problem");
        }
        root = root.child(line.child(text(words)));
    }
    root
}

/// The drawer of a scene node.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw(node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_values(&values(node), text_of(node, "more").as_deref()))
}
