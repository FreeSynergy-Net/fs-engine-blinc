//! The drawer of the block `avatar`: the round mark of a person or thing, and a group of them (the variant `group`).
//!
//! Pattern: Adapter – the parts are the ones the block names (`root`, `picture`, `initials`, `presence`, `count`). The node carries the
//! displayed text slots `name`, `picture` (a picture BY NAME: the engine resolves it, nothing is loaded here) and `presence` (one of the
//! words online, away, busy, offline), and its key is the id of the node. A group node has the flag `group`, the list `people` (each a node
//! with the same slots) and the number `max`. The marks that tell a state are text, not colour: the presence word and the `+N` count.
//! The picture part holds the initials as its fallback, so a picture that cannot be shown still leaves letters.

use blinc_layout::div::{Div, div};
use blinc_layout::text;
use fs_core_component::avatar::{Avatar, AvatarGroup, DEFAULT_SHOWN, Presence};
use fs_core_engine_contract::{Node, SceneRefusal};

use super::read::{flag_of, list_of, number_of, text_of};

/// The parts this drawer sets as classes (every one must be a part of the block).
pub const PARTS_USED: [&str; 5] = ["root", "picture", "initials", "presence", "count"];

/// The presence of a word, when it is one of the four.
pub fn presence_of(word: &str) -> Option<Presence> {
    [
        Presence::Online,
        Presence::Away,
        Presence::Busy,
        Presence::Offline,
    ]
    .into_iter()
    .find(|presence| presence.word() == word)
}

/// The longest picture name.
pub const MOST_PICTURE_NAME: usize = 64;

/// A picture is found BY NAME only, and a name is lower-case ASCII words (letters and digits) joined by single hyphens, at most
/// [`MOST_PICTURE_NAME`] bytes: anything else (a path, an address, a colon, a space, a control character, a dot) is no picture name and is dropped.
pub fn picture_name_ok(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= MOST_PICTURE_NAME
        && name.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// The values one node carries (a mark of one person or thing).
pub fn values(node: &Node) -> Avatar {
    Avatar {
        key: node.id.value().to_string(),
        name: text_of(node, "name").unwrap_or_default(),
        picture: text_of(node, "picture").filter(|name| picture_name_ok(name)),
        presence: text_of(node, "presence").as_deref().and_then(presence_of),
    }
}

/// The values a group node carries: the people and how many marks are drawn at most.
pub fn group_values(node: &Node) -> AvatarGroup {
    AvatarGroup {
        people: list_of(node, "people").iter().map(values).collect(),
        max: number_of(node, "max")
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(DEFAULT_SHOWN),
    }
}

/// The word that tells the presence (text, not colour), when the presence is known.
pub fn presence_text(view: &Avatar) -> Option<&'static str> {
    view.presence.map(Presence::word)
}

/// The element of one mark.
pub fn draw_values(view: &Avatar) -> Div {
    let mut root = div().class("fs-avatar").flex_row().gap(1.0);
    let mut face = div().class("fs-avatar-picture");
    if let Some(picture) = &view.picture {
        face = face.attr("data-icon", picture);
    }
    root = root.child(
        face.child(
            div()
                .class("fs-avatar-initials")
                .child(text(view.initials())),
        ),
    );
    if let Some(word) = presence_text(view) {
        root = root
            .class(format!("fs-avatar-{word}"))
            .child(div().class("fs-avatar-presence").child(text(word)));
    }
    root
}

/// The element of a group: the marks drawn, then the count of the rest.
pub fn draw_group_values(group: &AvatarGroup) -> Div {
    let mut root = div().class("fs-avatar-group").flex_row().gap(1.0);
    for person in group.shown() {
        root = root.child(draw_values(person));
    }
    if let Some(count) = group.count_text() {
        root = root.child(div().class("fs-avatar-count").child(text(count)));
    }
    root
}

/// The drawer of a scene node: a group when the node has the flag `group`, else one mark.
///
/// # Errors
/// Never today; the type is the one of every drawer.
pub fn draw(node: &Node) -> Result<Div, SceneRefusal> {
    Ok(if flag_of(node, "group") {
        draw_group_values(&group_values(node))
    } else {
        draw_values(&values(node))
    })
}
