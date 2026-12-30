//! The drawer of the block `code-editor`: a text coloured by its language, line numbers, the cursor, the selection and the marks of problems.
//!
//! Pattern: Adapter + keyed live state – the element is Blinc's own code editor widget (no code of the fork). A node carries the displayed
//! text slots `text`, `language` and `hint`, the numbers `cursor-line`, `cursor-column`, `selection-line`, `selection-column`, the flag
//! `line-numbers`, the state flags `Disabled` and `Focused`, and `marks` (a list of nodes, each with the numbers `line`, `start`, `end`, the
//! text `severity` and the text `words`). The widget keeps a live state (scroll, undo, blink), so the engine keeps ONE state per
//! (draw target, node id) in [`Editors`]; the model pushes the text in only when it differs from the editor's own, and the marks go in as
//! diagnostics. A mark is also written as words under the editor with a glyph (`!` error, `?` warning, `i` info, `-` hint), never by colour only.

use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, PoisonError};

use blinc_layout::div::{Div, div};
use blinc_layout::prelude::{
    CodeDiagnostic, DiagnosticSeverity, JsonHighlighter, PlainHighlighter, RustHighlighter,
    SharedCodeEditorState, SyntaxConfig, TextPosition, code_editor, code_editor_state,
    set_code_diagnostics,
};
use blinc_layout::text;
use fs_core_component::code_editor::{CodeEditor, Mark, Position, Severity};
use fs_core_engine_contract::{DrawTarget, Node, SceneRefusal, StateFlag};

use super::read::{flag_of, list_of, more_line, number_of, text_of};

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 3] = ["root", "code", "hint"];

/// The glyph before the words of a mark.
pub const fn glyph(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "!",
        Severity::Warning => "?",
        Severity::Info => "i",
        Severity::Hint | _ => "-",
    }
}

fn severity_of(word: &str) -> Severity {
    Severity::ALL
        .into_iter()
        .find(|s| s.word() == word)
        // a word the engine does not know is shown as the most serious, never as the mildest: a problem is not played down
        .unwrap_or(Severity::Error)
}

fn count(node: &Node, slot: &str) -> usize {
    number_of(node, slot).map_or(0, |n| usize::try_from(n).unwrap_or(0))
}

/// The values the node carries.
pub fn values(node: &Node) -> CodeEditor {
    let selection = number_of(node, "selection-line").map(|_| Position {
        line: count(node, "selection-line"),
        column: count(node, "selection-column"),
    });
    CodeEditor {
        text: text_of(node, "text").unwrap_or_default(),
        language: text_of(node, "language").unwrap_or_default(),
        cursor: Position {
            line: count(node, "cursor-line"),
            column: count(node, "cursor-column"),
        },
        selection_from: selection,
        marks: list_of(node, "marks")
            .iter()
            .map(|item| Mark {
                line: count(item, "line"),
                start: count(item, "start"),
                end: count(item, "end"),
                severity: severity_of(&text_of(item, "severity").unwrap_or_default()),
                words: text_of(item, "words").unwrap_or_default(),
            })
            .collect(),
        line_numbers: flag_of(node, "line-numbers"),
        disabled: node.state.has(StateFlag::Disabled),
        focused: node.state.has(StateFlag::Focused),
    }
}

/// The lines of the words under the editor: one per drawn mark, with its place (from 1, as a person counts) and its glyph; then, when marks
/// are not drawn, how many.
pub fn mark_lines(view: &CodeEditor, more: Option<&str>) -> Vec<String> {
    let mut lines: Vec<String> = view
        .shown_marks()
        .iter()
        .map(|m| {
            format!(
                "{} {}:{} {}",
                glyph(m.severity),
                m.line + 1,
                m.start + 1,
                m.words
            )
        })
        .collect();
    if view.hidden_marks() > 0 {
        lines.push(more_line(view.hidden_marks(), more));
    }
    if view.hidden_text_bytes() > 0 {
        lines.push(format!("+{} bytes", view.hidden_text_bytes()));
    }
    lines
}

fn highlighter(language: &str) -> SyntaxConfig {
    match language {
        "rust" => SyntaxConfig::new(RustHighlighter::new()),
        "json" => SyntaxConfig::new(JsonHighlighter::new()),
        _ => SyntaxConfig::new(PlainHighlighter::new()),
    }
}

fn diagnostic(mark: &Mark) -> CodeDiagnostic {
    CodeDiagnostic::new(
        mark.line,
        mark.start,
        mark.end,
        match mark.severity {
            Severity::Error => DiagnosticSeverity::Error,
            Severity::Warning => DiagnosticSeverity::Warning,
            Severity::Info => DiagnosticSeverity::Info,
            Severity::Hint | _ => DiagnosticSeverity::Hint,
        },
        mark.words.clone(),
    )
}

/// Pushes the model into the live state: the text only when it differs, then the cursor and the selection (moved to places the text has).
pub fn push(state: &SharedCodeEditorState, view: &CodeEditor) {
    let cursor = view.cursor_in_text();
    let mut data = state.lock().unwrap_or_else(PoisonError::into_inner);
    let lines: Vec<String> = view.lines().into_iter().map(str::to_owned).collect();
    if data.lines != lines {
        data.lines = lines;
    }
    data.cursor = TextPosition {
        line: cursor.line,
        column: cursor.column,
    };
    data.selection_start = view
        .selection_in_text()
        .filter(|_| view.selected_text().is_some())
        .map(|p| TextPosition {
            line: p.line,
            column: p.column,
        });
}

/// Makes sure Blinc's context state exists before a live editor state is made (the editor reads it: signals, redraw). A live window has made
/// it by the time it draws; an offscreen frame draws the elements BEFORE its headless session starts, so the state is made here the way that
/// session makes it (it then finds it made and leaves it).
fn ensure_context() {
    if blinc_core::BlincContextState::is_initialized() {
        return;
    }
    blinc_core::BlincContextState::init_with_callback(
        blinc_core::reactive::global_graph(),
        std::sync::Arc::new(Mutex::new(blinc_core::context_state::HookState::new())),
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        std::sync::Arc::new(|ids| {
            blinc_layout::check_stateful_deps(ids);
        }),
    );
}

/// The live states of the editors, one per draw target and node.
#[derive(Default)]
pub struct Editors {
    states: Mutex<HashMap<(DrawTarget, u64), SharedCodeEditorState>>,
}

impl Editors {
    /// The element of an editor node, with its live state made at the first draw and kept after.
    ///
    /// # Errors
    /// Never today; the type is the one of every drawer.
    pub fn element(&self, target: DrawTarget, node: &Node) -> Result<Div, SceneRefusal> {
        let view = values(node);
        ensure_context();
        let state = self
            .states
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry((target, node.id.value()))
            .or_insert_with(|| code_editor_state(view.shown_text().to_owned()))
            .clone();
        push(&state, &view);
        set_code_diagnostics(&state, view.shown_marks().iter().map(diagnostic).collect());
        let editor = code_editor(&state)
            .line_numbers(view.line_numbers)
            .syntax(highlighter(&view.language))
            .w_full();
        Ok(frame(
            &view,
            div().class("fs-code-editor-code").child(editor),
            node,
        ))
    }

    /// Drops the states of the nodes of `target` that were not drawn in the frame that just ended (`seen`).
    pub fn keep_only(&self, target: DrawTarget, seen: &HashSet<u64>) {
        self.states
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|(t, id), _| *t != target || seen.contains(id));
    }

    /// Drops every state of a target that is gone.
    pub fn forget(&self, target: DrawTarget) {
        self.states
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|(t, _), _| *t != target);
    }

    /// How many live states there are (for rows).
    pub fn len(&self) -> usize {
        self.states
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }

    /// No live state.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

fn frame(view: &CodeEditor, code: Div, node: &Node) -> Div {
    let mut root = div().class("fs-code-editor");
    for state in view.states() {
        root = root.class(format!("fs-code-editor-{state}"));
    }
    root = root.flex_col().gap(1.0).child(code);
    let more = text_of(node, "more");
    let lines = mark_lines(view, more.as_deref());
    if !lines.is_empty() {
        let mut hint = div().class("fs-code-editor-hint").flex_col();
        for line in lines {
            hint = hint.child(text(line));
        }
        root = root.child(hint);
    }
    root
}

/// The drawer of the registry: the editor WITHOUT a live state (the lines as text, the marks as words), for a caller that holds no
/// [`Editors`] store; the engine draws a live editor through [`Editors::element`].
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw(node: &Node) -> Result<Div, SceneRefusal> {
    let view = values(node);
    let mut lines = div().class("fs-code-editor-code").flex_col();
    for line in view.lines() {
        lines = lines.child(text(line));
    }
    Ok(frame(&view, lines, node))
}
