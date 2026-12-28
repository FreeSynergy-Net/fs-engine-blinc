//! Tests: the input words of the live window: key names, text, `AltGr`, repeat from the held set, scroll steps.

use fs_core_engine_contract::{DisplayText, Gesture, KeyName};
use fs_engine_blinc::live::{
    HeldKeys, KeyDown, Modifiers, key_input, key_name, scroll_steps, text_input,
};

const NONE: Modifiers = Modifiers {
    shift: false,
    ctrl: false,
    alt: false,
    meta: false,
};
const CTRL: Modifiers = Modifiers { ctrl: true, ..NONE };
const O: u32 = 79;
const Q: u32 = 81;
const TAB: u32 = 9;

// the rows compare with `Option<KeyName>` (a key that is no key is `None`), so the expected side is wrapped too
#[allow(clippy::unnecessary_wraps)]
fn name(word: &str) -> Option<KeyName> {
    Some(KeyName::parse(word).expect("a key name"))
}

fn key_of(held: &mut HeldKeys, code: u32, mods: Modifiers) -> Option<(KeyName, bool)> {
    key_input(held, KeyDown { code, mods }).map(|raw| match raw.gesture {
        Gesture::Key { key, repeat } => (key, repeat),
        other => panic!("not a key: {other:?}"),
    })
}

#[test]
fn a_chord_and_the_named_keys_have_the_spelling_of_the_contract() {
    assert_eq!(key_name(O, CTRL), name("ctrl-o"));
    assert_eq!(key_name(116, NONE), name("f5"));
    assert_eq!(key_name(13, NONE), name("enter"));
    assert_eq!(key_name(37, NONE), name("arrow-left"));
    assert_eq!(key_name(27, NONE), name("escape"));
    assert_eq!(
        key_name(
            TAB,
            Modifiers {
                shift: true,
                ..NONE
            }
        ),
        name("shift-tab")
    );
    assert_eq!(key_name(123, NONE), name("f12"));
    assert_eq!(key_name(33, NONE), name("page-up"));
    assert_eq!(key_name(188, CTRL), name("ctrl-comma"));
    assert_eq!(key_name(32, CTRL), name("ctrl-space"));
}

#[test]
fn the_modifiers_come_in_the_order_ctrl_alt_shift_meta() {
    let all = Modifiers {
        shift: true,
        ctrl: true,
        alt: true,
        meta: true,
    };
    assert_eq!(key_name(TAB, all), name("ctrl-alt-shift-meta-tab"));
    let shift_ctrl = Modifiers {
        shift: true,
        ctrl: true,
        ..NONE
    };
    assert_eq!(key_name(83, shift_ctrl), name("ctrl-shift-s"));
}

#[test]
fn a_plain_letter_or_digit_is_text_not_a_key() {
    assert_eq!(key_name(65, NONE), None);
    assert_eq!(
        key_name(
            65,
            Modifiers {
                shift: true,
                ..NONE
            }
        ),
        None
    );
    assert_eq!(key_name(49, NONE), None);
    assert_eq!(key_name(32, NONE), None, "a plain space is text");
    let raw = text_input('a', NONE).expect("text");
    assert_eq!(raw.position, None);
    assert_eq!(
        raw.gesture,
        Gesture::TextInput(DisplayText::new("a").expect("text"))
    );
}

#[test]
fn ctrl_with_alt_on_a_printable_key_is_text_only_never_a_key() {
    let altgr = Modifiers {
        ctrl: true,
        alt: true,
        ..NONE
    };
    assert_eq!(key_name(Q, altgr), None, "AltGr+Q is no key");
    assert!(text_input('@', altgr).is_some(), "its text arrives");
    // a named key keeps its chord
    assert_eq!(key_name(46, altgr), None, "46 is no Blinc code of ours");
    assert_eq!(key_name(TAB, altgr), name("ctrl-alt-tab"));
}

#[test]
fn the_text_of_a_chord_is_dropped_and_control_characters_are_no_text() {
    assert!(text_input('o', CTRL).is_none());
    assert!(text_input('x', Modifiers { alt: true, ..NONE }).is_none());
    assert!(text_input('x', Modifiers { meta: true, ..NONE }).is_none());
    assert!(text_input('\n', NONE).is_none());
    assert!(
        text_input(
            'A',
            Modifiers {
                shift: true,
                ..NONE
            }
        )
        .is_some()
    );
}

#[test]
fn an_unnamed_code_is_no_key() {
    assert_eq!(key_name(0, CTRL), None, "a modifier alone");
    assert_eq!(key_name(999, NONE), None);
}

#[test]
fn a_second_down_without_an_up_is_a_repeat_and_an_up_ends_it() {
    let mut held = HeldKeys::default();
    assert_eq!(
        key_of(&mut held, O, CTRL),
        Some((KeyName::parse("ctrl-o").unwrap(), false))
    );
    assert_eq!(
        key_of(&mut held, O, CTRL),
        Some((KeyName::parse("ctrl-o").unwrap(), true))
    );
    assert_eq!(
        key_of(&mut held, O, CTRL),
        Some((KeyName::parse("ctrl-o").unwrap(), true))
    );
    held.release(O);
    assert_eq!(
        key_of(&mut held, O, CTRL),
        Some((KeyName::parse("ctrl-o").unwrap(), false))
    );
}

#[test]
fn losing_the_focus_clears_the_held_keys() {
    let mut held = HeldKeys::default();
    assert!(!held.press(13));
    assert!(held.press(13));
    held.clear();
    assert!(
        !held.press(13),
        "after the focus was lost the key is new again"
    );
}

#[test]
fn another_key_going_down_is_no_repeat_of_the_first() {
    let mut held = HeldKeys::default();
    assert_eq!(key_of(&mut held, 13, NONE).map(|k| k.1), Some(false));
    assert_eq!(key_of(&mut held, TAB, NONE).map(|k| k.1), Some(false));
}

#[test]
fn a_scroll_delta_is_steps_with_at_least_one_for_any_movement() {
    assert_eq!(scroll_steps(0.0), 0);
    assert_eq!(scroll_steps(3.0), 1);
    assert_eq!(scroll_steps(-3.0), -1);
    assert_eq!(scroll_steps(80.0), 2);
    assert_eq!(scroll_steps(-120.0), -3);
    assert_eq!(scroll_steps(f32::NAN), 0);
}
