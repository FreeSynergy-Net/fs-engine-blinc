//! Reading the scene node of the block `text-view` into the values of a document.
//!
//! Pattern: Value readers – the node carries `title` (displayed text) and the list `blocks`; a block node has the text slot `kind`
//! (`heading`, `paragraph`, `list`, `quote`, `code`, `table`, `rule`, `plain`) and the slots of its kind: `level` and `text` and the list
//! `marks` (a heading, a paragraph), `lang` and `text` (code), the list `blocks` (a quote), the flag `ordered`, the number `start` and the
//! list `items` (a list; an item has the flag `task`, the flag `done` and the list `blocks`), the text `align` (the words `start`, `center`
//! or `end` joined by commas) and the list `rows` of nodes that each hold the list `cells` (a table). A mark node has `kind`, `start`, `end`
//! and, for a link, `href`. An unknown kind or a mark of a kind the block does not have is read as the plain text of the node, never dropped.

use fs_core_component::text_view::{Align, Document, Inline, ListItem, Mark, MarkKind, TextBlock};
use fs_core_engine_contract::Node;

use super::read::{flag_of, list_of, number_of, text_of};

fn whole(node: &Node, slot: &str) -> usize {
    number_of(node, slot)
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(0)
}

fn mark(node: &Node) -> Option<Mark> {
    let kind = match text_of(node, "kind")?.as_str() {
        "emphasis" => MarkKind::Emphasis,
        "strong" => MarkKind::Strong,
        "strike" => MarkKind::Strike,
        "code" => MarkKind::Code,
        "link" => MarkKind::Link {
            href: text_of(node, "href").unwrap_or_default(),
        },
        _ => return None,
    };
    Some(Mark {
        kind,
        start: whole(node, "start"),
        end: whole(node, "end"),
    })
}

fn inline(node: &Node) -> Inline {
    Inline {
        text: text_of(node, "text").unwrap_or_default(),
        marks: list_of(node, "marks").iter().filter_map(mark).collect(),
    }
}

fn align(word: &str) -> Align {
    match word {
        "center" => Align::Center,
        "end" => Align::End,
        _ => Align::Start,
    }
}

fn block(node: &Node) -> TextBlock {
    match text_of(node, "kind").as_deref() {
        Some("heading") => TextBlock::Heading {
            level: u8::try_from(whole(node, "level")).unwrap_or(1),
            text: inline(node),
        },
        Some("paragraph") => TextBlock::Paragraph(inline(node)),
        Some("quote") => TextBlock::Quote(list_of(node, "blocks").iter().map(block).collect()),
        Some("code") => TextBlock::Code {
            lang: text_of(node, "lang").unwrap_or_default(),
            text: text_of(node, "text").unwrap_or_default(),
        },
        Some("rule") => TextBlock::Rule,
        Some("list") => TextBlock::List {
            ordered: flag_of(node, "ordered"),
            start: u64::try_from(number_of(node, "start").unwrap_or(1)).unwrap_or(1),
            items: list_of(node, "items")
                .iter()
                .map(|item| ListItem {
                    task: flag_of(item, "task").then(|| flag_of(item, "done")),
                    blocks: list_of(item, "blocks").iter().map(block).collect(),
                })
                .collect(),
        },
        Some("table") => TextBlock::Table {
            align: text_of(node, "align")
                .map(|words| words.split(',').map(|w| align(w.trim())).collect())
                .unwrap_or_default(),
            rows: list_of(node, "rows")
                .iter()
                .map(|row| list_of(row, "cells").iter().map(inline).collect())
                .collect(),
        },
        _ => TextBlock::Plain(text_of(node, "text").unwrap_or_default()),
    }
}

/// The values the node carries.
pub fn values(node: &Node) -> Document {
    Document {
        title: text_of(node, "title").unwrap_or_default(),
        blocks: list_of(node, "blocks").iter().map(block).collect(),
    }
}
