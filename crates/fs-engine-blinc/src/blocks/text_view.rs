//! The drawer of the block `text-view`: a document of headings, paragraphs, lists, quotes, code, tables and rules.
//!
//! Pattern: Adapter + Composite – each block of the document is one element holding the elements of its blocks; a run of text is cut by its marks
//! (stand-off ranges) and each piece again by the family that sets it ([`fs_core_component::font_fallback::runs`], the ordered family list is the
//! font list of the person's theme, handed in). A state or a mark is shown by a class AND by something that is not a colour (strike-through is a
//! class and the words stay; a task shows `[x]` or `[ ]`). A link is only drawn as a link (class `link`); nothing here follows it.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_component::font_fallback::{Coverage, runs};
use fs_core_component::text_view::{Document, Inline, MarkKind, TextBlock};
use fs_core_engine_contract::{Node, SceneRefusal};

use super::read::{more_line, text_of};
use super::text_view_read::values;

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 15] = [
    "root",
    "title",
    "heading",
    "paragraph",
    "list",
    "item",
    "tick",
    "quote",
    "code",
    "table",
    "row",
    "cell",
    "rule",
    "link",
    "more",
];

/// The tick before a task that is done.
pub const DONE_MARK: &str = "[x]";
/// The tick before a task that is not done.
pub const OPEN_MARK: &str = "[ ]";

/// The fonts a text is set in: the ordered families and what each can draw. The default has none: every character goes to the main font.
#[derive(Clone, Copy)]
pub struct Fonts<'a> {
    /// The ordered family list (the main family first, then the fallbacks).
    pub families: &'a [String],
    /// What each family can draw.
    pub coverage: &'a dyn Coverage,
}

/// A language word of a code block may become a class only when it is 1 to 32 of `a-z`, `0-9` and `-` (the text of a document never reaches a class name
/// otherwise: no spaces, quotes or brackets); any other word gives no language class.
pub fn language_class_ok(lang: &str) -> bool {
    (1..=32).contains(&lang.len())
        && lang
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn mark_class(kind: &MarkKind) -> &'static str {
    match kind {
        MarkKind::Emphasis => "fs-text-view-emphasis",
        MarkKind::Strong => "fs-text-view-strong",
        MarkKind::Strike => "fs-text-view-strike",
        MarkKind::Code => "fs-text-view-code-span",
        MarkKind::Link { .. } => "fs-text-view-link",
        _ => "fs-text-view-plain",
    }
}

/// The element of one run of text: cut where a mark begins or ends, each piece set in the family that has its characters.
fn run_of(inline: &Inline, fonts: Option<Fonts<'_>>) -> Div {
    let chars: Vec<char> = inline.text.chars().collect();
    let marks: Vec<_> = inline.valid_marks().collect();
    let mut cuts: Vec<usize> = vec![0, chars.len()];
    for m in &marks {
        cuts.extend([m.start, m.end]);
    }
    cuts.sort_unstable();
    cuts.dedup();
    let mut row = div().class("fs-text-view-run").flex_row().flex_wrap();
    for pair in cuts.windows(2) {
        let piece: String = chars[pair[0]..pair[1]].iter().collect();
        let mut part = div();
        for m in marks
            .iter()
            .filter(|m| m.start <= pair[0] && pair[1] <= m.end)
        {
            part = part.class(mark_class(&m.kind));
        }
        let pieces = fonts.map_or_else(
            || vec![(piece.clone(), None)],
            |f| {
                runs(&piece, f.families, f.coverage)
                    .into_iter()
                    .map(|r| (r.text, r.family))
                    .collect()
            },
        );
        for (words, family) in pieces {
            let words_text = text(&words);
            part = part.child(match family {
                Some(f) => words_text.font(f),
                None => words_text,
            });
        }
        row = row.child(part);
    }
    row
}

fn block_element(block: &TextBlock, fonts: Option<Fonts<'_>>) -> Div {
    match block {
        TextBlock::Heading { level, text } => div()
            .class("fs-text-view-heading")
            .class(format!("fs-text-view-heading-{}", (*level).clamp(1, 6)))
            .child(run_of(text, fonts)),
        TextBlock::Paragraph(text) => div()
            .class("fs-text-view-paragraph")
            .child(run_of(text, fonts)),
        TextBlock::Quote(blocks) => blocks.iter().fold(
            div().class("fs-text-view-quote").flex_col().gap(1.0),
            |quote, b| quote.child(block_element(b, fonts)),
        ),
        TextBlock::Code { lang, text: code } => {
            let mut el = div().class("fs-text-view-code");
            if language_class_ok(lang) {
                el = el.class(format!("fs-text-view-code-{lang}"));
            }
            el.child(text(code))
        }
        TextBlock::List {
            ordered,
            start,
            items,
        } => {
            let mut list = div().class("fs-text-view-list").flex_col().gap(1.0);
            for (n, item) in items.iter().enumerate() {
                let tick = match item.task {
                    Some(true) => DONE_MARK.to_owned(),
                    Some(false) => OPEN_MARK.to_owned(),
                    None if *ordered => format!("{}.", start + n as u64),
                    None => "-".to_owned(),
                };
                let body = item.blocks.iter().fold(div().flex_col().gap(1.0), |d, b| {
                    d.child(block_element(b, fonts))
                });
                list = list.child(
                    div()
                        .class("fs-text-view-item")
                        .flex_row()
                        .gap(1.0)
                        .child(div().class("fs-text-view-tick").child(text(tick)))
                        .child(body),
                );
            }
            list
        }
        TextBlock::Table { rows, .. } => rows.iter().fold(
            div().class("fs-text-view-table").flex_col(),
            |table, row| {
                let cells = row.iter().fold(
                    div().class("fs-text-view-row").flex_row().gap(2.0),
                    |r, cell| r.child(div().class("fs-text-view-cell").child(run_of(cell, fonts))),
                );
                table.child(cells)
            },
        ),
        TextBlock::Rule => div().class("fs-text-view-rule"),
        TextBlock::Plain(words) => div().class("fs-text-view-paragraph").child(text(words)),
        _ => div().class("fs-text-view-paragraph"),
    }
}

/// The element of a document: its title, the blocks it draws and the line that says how many it leaves out.
pub fn draw_values(document: &Document, fonts: Option<Fonts<'_>>, more: Option<&str>) -> Div {
    let mut root = div().class("fs-text-view").flex_col().gap(2.0);
    if !document.title.is_empty() {
        root = root.child(
            div()
                .class("fs-text-view-title")
                .child(text(&document.title)),
        );
    }
    let (drawn, left_out) = document.drawn();
    for block in drawn {
        root = root.child(block_element(block, fonts));
    }
    if left_out > 0 {
        root = root.child(
            div()
                .class("fs-text-view-more")
                .child(text(more_line(left_out, more))),
        );
    }
    root
}

/// The drawer of a scene node (no font list: every character goes to the main font until the engine hands in the theme's list).
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw(node: &Node) -> Result<Div, SceneRefusal> {
    Ok(draw_values(
        &values(node),
        None,
        text_of(node, "more").as_deref(),
    ))
}
