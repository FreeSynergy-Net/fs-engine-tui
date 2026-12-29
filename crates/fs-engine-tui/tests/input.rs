//! Tests: a terminal key becomes a key name or typed text by the same spelling rule as the other engines, a mouse event a gesture at its
//! cell, and a release is nothing.
//!
//! Pattern: Table of cases - each test builds crossterm events and reads the contract's words.

use crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers, MouseButton, MouseEvent,
    MouseEventKind,
};
use fs_core_engine_contract::{Gesture, Point};
use fs_engine_tui::{key_input, key_name, mouse_input};

fn key(code: KeyCode, mods: KeyModifiers, kind: KeyEventKind) -> KeyEvent {
    KeyEvent {
        code,
        modifiers: mods,
        kind,
        state: KeyEventState::NONE,
    }
}

fn name(code: KeyCode, mods: KeyModifiers) -> Option<String> {
    key_name(code, mods).map(|k| k.as_str().to_owned())
}

#[test]
fn special_keys_and_chords_have_their_words_in_the_modifier_order() {
    let none = KeyModifiers::NONE;
    assert_eq!(name(KeyCode::Enter, none).as_deref(), Some("enter"));
    assert_eq!(name(KeyCode::Left, none).as_deref(), Some("arrow-left"));
    assert_eq!(name(KeyCode::F(5), none).as_deref(), Some("f5"));
    assert_eq!(
        name(KeyCode::Char('O'), KeyModifiers::CONTROL).as_deref(),
        Some("ctrl-o")
    );
    assert_eq!(
        name(
            KeyCode::Enter,
            KeyModifiers::SHIFT | KeyModifiers::CONTROL | KeyModifiers::ALT
        )
        .as_deref(),
        Some("ctrl-alt-shift-enter")
    );
    assert_eq!(
        name(KeyCode::Char(','), KeyModifiers::ALT).as_deref(),
        Some("alt-comma")
    );
}

#[test]
fn a_plain_printable_key_is_text_not_a_key() {
    assert_eq!(name(KeyCode::Char('a'), KeyModifiers::NONE), None);
    assert_eq!(name(KeyCode::Char('A'), KeyModifiers::SHIFT), None);
    assert_eq!(
        name(
            KeyCode::Char('q'),
            KeyModifiers::CONTROL | KeyModifiers::ALT
        ),
        None
    );
    let typed = key_input(key(
        KeyCode::Char('a'),
        KeyModifiers::NONE,
        KeyEventKind::Press,
    ))
    .expect("typed text");
    assert!(matches!(typed.gesture, Gesture::TextInput(ref t) if t.as_str() == "a"));
}

#[test]
fn a_key_press_is_a_first_press_a_repeat_is_marked_and_a_release_is_nothing() {
    let first =
        key_input(key(KeyCode::Esc, KeyModifiers::NONE, KeyEventKind::Press)).expect("a key");
    assert!(matches!(first.gesture, Gesture::Key { repeat: false, .. }));
    let again =
        key_input(key(KeyCode::Esc, KeyModifiers::NONE, KeyEventKind::Repeat)).expect("a key");
    assert!(matches!(again.gesture, Gesture::Key { repeat: true, .. }));
    assert!(key_input(key(KeyCode::Esc, KeyModifiers::NONE, KeyEventKind::Release)).is_none());
}

#[test]
fn a_control_character_and_a_logo_chord_are_not_text() {
    assert!(
        key_input(key(
            KeyCode::Char('\n'),
            KeyModifiers::NONE,
            KeyEventKind::Press
        ))
        .is_none()
    );
    assert!(
        key_input(key(
            KeyCode::Char('x'),
            KeyModifiers::SUPER,
            KeyEventKind::Press
        ))
        .is_some_and(|raw| matches!(raw.gesture, Gesture::Key { .. }))
    );
}

fn mouse(kind: MouseEventKind, column: u16, row: u16) -> MouseEvent {
    MouseEvent {
        kind,
        column,
        row,
        modifiers: KeyModifiers::NONE,
    }
}

#[test]
fn a_mouse_event_is_a_gesture_at_its_cell() {
    let at = Point { x: 7, y: 3 };
    let press = mouse_input(mouse(MouseEventKind::Down(MouseButton::Left), 7, 3)).expect("press");
    assert_eq!(press.position, Some(at));
    assert!(matches!(press.gesture, Gesture::Press(p) if p == at));
    let up = mouse_input(mouse(MouseEventKind::Up(MouseButton::Left), 7, 3)).expect("release");
    assert!(matches!(up.gesture, Gesture::Release(_)));
    let moved = mouse_input(mouse(MouseEventKind::Moved, 1, 1)).expect("move");
    assert!(matches!(moved.gesture, Gesture::Move(_)));
    let scroll = mouse_input(mouse(MouseEventKind::ScrollDown, 0, 0)).expect("scroll");
    assert!(matches!(
        scroll.gesture,
        Gesture::Scroll {
            vertical: 1,
            horizontal: 0
        }
    ));
    assert!(mouse_input(mouse(MouseEventKind::Down(MouseButton::Right), 0, 0)).is_none());
}
