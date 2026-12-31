//! The input words of a live window: Blinc key codes, modifiers and typed characters become the key names and gestures of the contract.
//!
//! Spelling of a key name: the modifiers `ctrl`, `alt`, `shift`, `meta` in that order, then the key, lower case, joined by `-`
//! (`ctrl-o`, `f5`, `enter`, `arrow-left`). A letter, digit or punctuation key is a Key only with ctrl, alt or meta; plain it is text.
//! Ctrl together with alt on such a key is text only, never a Key (`AltGr` on a German layout sends both). Blinc has no repeat flag, so
//! the repeat of a key is inferred from the set of keys held down.
//!
//! Pattern: Adapter (pure functions) – no Blinc type is used, so every rule is a unit test.

use std::collections::HashSet;

use fs_core_engine::{DisplayText, Gesture, KeyName, RawInput};

/// The modifiers held with a key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)]
pub struct Modifiers {
    /// Shift.
    pub shift: bool,
    /// Ctrl.
    pub ctrl: bool,
    /// Alt.
    pub alt: bool,
    /// Meta (the logo key).
    pub meta: bool,
}

/// One key going down: the code of Blinc (JavaScript codes) and the modifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyDown {
    /// The Blinc key code; 0 is a key Blinc does not name (a modifier alone).
    pub code: u32,
    /// The modifiers held.
    pub mods: Modifiers,
}

const FUNCTION_FIRST: u32 = 112;
const FUNCTION_LAST: u32 = 123;
const PUNCTUATION: [(u32, &str); 11] = [
    (186, "semicolon"),
    (187, "equals"),
    (188, "comma"),
    (189, "minus"),
    (190, "period"),
    (191, "slash"),
    (192, "grave"),
    (219, "bracket-left"),
    (220, "backslash"),
    (221, "bracket-right"),
    (222, "quote"),
];
const SPECIAL: [(u32, &str); 14] = [
    (8, "backspace"),
    (9, "tab"),
    (13, "enter"),
    (27, "escape"),
    (127, "delete"),
    (37, "arrow-left"),
    (38, "arrow-up"),
    (39, "arrow-right"),
    (40, "arrow-down"),
    (36, "home"),
    (35, "end"),
    (33, "page-up"),
    (34, "page-down"),
    (45, "insert"),
];

/// The word of a code and whether the key types a character (printable).
fn word_of(code: u32) -> Option<(String, bool)> {
    if let Some((_, word)) = SPECIAL.iter().find(|(c, _)| *c == code) {
        return Some(((*word).to_owned(), false));
    }
    match code {
        93 => Some(("context-menu".to_owned(), false)),
        FUNCTION_FIRST..=FUNCTION_LAST => Some((format!("f{}", code - FUNCTION_FIRST + 1), false)),
        32 => Some(("space".to_owned(), true)),
        48..=57 | 65..=90 => {
            let ch = char::from_u32(code)?.to_ascii_lowercase();
            Some((ch.to_string(), true))
        }
        _ => PUNCTUATION
            .iter()
            .find(|(c, _)| *c == code)
            .map(|(_, word)| ((*word).to_owned(), true)),
    }
}

/// The key name of a key going down, or `None` when it is no key of ours: an unnamed code, or a printable key that is only text (plain,
/// with shift alone, or with ctrl AND alt together: `AltGr`).
pub fn key_name(code: u32, mods: Modifiers) -> Option<KeyName> {
    let (word, printable) = word_of(code)?;
    let chord = mods.ctrl || mods.alt || mods.meta;
    if printable && (!chord || (mods.ctrl && mods.alt)) {
        return None;
    }
    let mut name = String::new();
    for (held, prefix) in [
        (mods.ctrl, "ctrl-"),
        (mods.alt, "alt-"),
        (mods.shift, "shift-"),
        (mods.meta, "meta-"),
    ] {
        if held {
            name.push_str(prefix);
        }
    }
    name.push_str(&word);
    KeyName::parse(&name).ok()
}

/// The keys held down: a key going down that is already held is an automatic repeat.
#[derive(Debug, Default)]
pub struct HeldKeys(HashSet<u32>);

impl HeldKeys {
    /// A key goes down; true when it was held already (a repeat).
    pub fn press(&mut self, code: u32) -> bool {
        !self.0.insert(code)
    }

    /// A key goes up.
    pub fn release(&mut self, code: u32) {
        self.0.remove(&code);
    }

    /// The window lost the focus: no key is held any more.
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

/// The gesture of a key going down (`None` when the key is text or unnamed). The held set is updated in every case.
pub fn key_input(held: &mut HeldKeys, down: KeyDown) -> Option<RawInput> {
    let repeat = held.press(down.code);
    let key = key_name(down.code, down.mods)?;
    Some(RawInput {
        position: None,
        gesture: Gesture::Key { key, repeat },
    })
}

/// The gesture of a typed character. Blinc sends the character of a ctrl, alt or meta chord as text too; that text is dropped (the
/// chord is a Key), except for ctrl together with alt, which is the text of `AltGr`. Control characters are no text.
pub fn text_input(ch: char, mods: Modifiers) -> Option<RawInput> {
    let chord = mods.meta || (mods.ctrl != mods.alt);
    if chord || ch.is_control() {
        return None;
    }
    let text = DisplayText::new(&ch.to_string()).ok()?;
    Some(RawInput {
        position: None,
        gesture: Gesture::TextInput(text),
    })
}

/// Pixels of one scroll step.
const STEP_PIXELS: f32 = 40.0;

/// The most steps one scroll event can give (a huge or infinite delta does not overflow the sign flip).
const STEPS_MAX: i32 = 1000;

/// The steps of a scroll delta in pixels: at least one step for any non-zero delta, at most [`STEPS_MAX`], the sign as Blinc gives it.
/// Blinc counts a wheel turned DOWN or to the RIGHT as negative (checked with X11 wheel buttons 4/5/6/7).
#[allow(clippy::cast_possible_truncation)]
pub fn scroll_steps(delta: f32) -> i32 {
    if delta == 0.0 || delta.is_nan() {
        return 0;
    }
    let steps = ((delta / STEP_PIXELS).round() as i32).clamp(-STEPS_MAX, STEPS_MAX);
    if steps == 0 {
        if delta > 0.0 { 1 } else { -1 }
    } else {
        steps
    }
}

/// The steps the engine contract wants for a Blinc scroll delta: down and right are positive there, so the sign of Blinc is flipped.
pub fn contract_steps(delta: f32) -> i32 {
    -scroll_steps(delta)
}

#[cfg(test)]
mod scroll_tests {
    use super::*;

    #[test]
    fn a_wheel_turned_down_or_right_is_a_positive_contract_step() {
        assert_eq!(contract_steps(-40.0), 1);
        assert_eq!(contract_steps(40.0), -1);
        assert_eq!(contract_steps(-120.0), 3);
        assert_eq!(contract_steps(0.0), 0);
    }

    #[test]
    fn an_infinite_or_huge_delta_is_clamped_and_never_overflows() {
        for delta in [f32::INFINITY, f32::NEG_INFINITY, f32::MAX, f32::MIN] {
            assert!(contract_steps(delta).abs() <= STEPS_MAX);
        }
        assert_eq!(contract_steps(f32::NEG_INFINITY), STEPS_MAX);
        assert_eq!(contract_steps(f32::NAN), 0);
    }
}
