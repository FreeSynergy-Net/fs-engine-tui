//! The input of a terminal as the contract's words: a key event becomes a key name or typed text, a mouse event a pointer gesture in cells.
//!
//! Spelling of a key name: the modifiers `ctrl`, `alt`, `shift`, `meta` in that order, then the key, lower case, joined by `-` (`ctrl-o`,
//! `f5`, `enter`, `arrow-left`). A letter, digit or punctuation key is a Key only with ctrl, alt or meta; plain it is text. Ctrl together
//! with alt on such a key is text only (`AltGr` on a German layout sends both). A terminal tells a repeat only with the kitty keyboard
//! protocol; without it every press is a first press (`repeat` false), so a destroying shortcut acts once per press.
//!
//! Pattern: Adapter (pure functions over the `crossterm` event types) – every rule is a unit test. Card: the spelling rule is the same as
//! in `fs-engine-blinc`'s `live/keys.rs`: one owner in the contract when the second copy is touched.

use crossterm::event::{
    KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use fs_core_engine_contract::{DisplayText, Gesture, KeyName, Point, RawInput};

/// The punctuation keys and their words.
const PUNCTUATION: [(char, &str); 11] = [
    (';', "semicolon"),
    ('=', "equals"),
    (',', "comma"),
    ('-', "minus"),
    ('.', "period"),
    ('/', "slash"),
    ('`', "grave"),
    ('[', "bracket-left"),
    ('\\', "backslash"),
    (']', "bracket-right"),
    ('\'', "quote"),
];

/// The word of a key and whether it types a character (printable).
fn word_of(code: KeyCode) -> Option<(String, bool)> {
    let special = |word: &str| Some((word.to_owned(), false));
    match code {
        KeyCode::Backspace => special("backspace"),
        KeyCode::Tab => special("tab"),
        KeyCode::Enter => special("enter"),
        KeyCode::Esc => special("escape"),
        KeyCode::Delete => special("delete"),
        KeyCode::Left => special("arrow-left"),
        KeyCode::Right => special("arrow-right"),
        KeyCode::Up => special("arrow-up"),
        KeyCode::Down => special("arrow-down"),
        KeyCode::Home => special("home"),
        KeyCode::End => special("end"),
        KeyCode::PageUp => special("page-up"),
        KeyCode::PageDown => special("page-down"),
        KeyCode::Insert => special("insert"),
        KeyCode::Menu => special("context-menu"),
        KeyCode::F(n @ 1..=12) => Some((format!("f{n}"), false)),
        KeyCode::Char(' ') => Some(("space".to_owned(), true)),
        KeyCode::Char(c) if c.is_ascii_alphanumeric() => {
            Some((c.to_ascii_lowercase().to_string(), true))
        }
        KeyCode::Char(c) => PUNCTUATION
            .iter()
            .find(|(p, _)| *p == c)
            .map(|(_, word)| ((*word).to_owned(), true)),
        _ => None,
    }
}

/// The key name of a key going down, or `None` when it is no key of ours (unnamed, or printable and only text).
#[must_use]
pub fn key_name(code: KeyCode, mods: KeyModifiers) -> Option<KeyName> {
    let (word, printable) = word_of(code)?;
    let (ctrl, alt) = (
        mods.contains(KeyModifiers::CONTROL),
        mods.contains(KeyModifiers::ALT),
    );
    let chord = ctrl || alt || mods.contains(KeyModifiers::SUPER);
    if printable && (!chord || (ctrl && alt)) {
        return None;
    }
    let mut name = String::new();
    for (held, prefix) in [
        (ctrl, "ctrl-"),
        (alt, "alt-"),
        (mods.contains(KeyModifiers::SHIFT), "shift-"),
        (mods.contains(KeyModifiers::SUPER), "meta-"),
    ] {
        if held {
            name.push_str(prefix);
        }
    }
    name.push_str(&word);
    KeyName::parse(&name).ok()
}

/// The gesture of a key event: a key, or the typed character; `None` for a release or a key that is neither.
#[must_use]
pub fn key_input(event: KeyEvent) -> Option<RawInput> {
    if event.kind == KeyEventKind::Release {
        return None;
    }
    if let Some(key) = key_name(event.code, event.modifiers) {
        return Some(RawInput {
            position: None,
            gesture: Gesture::Key {
                key,
                repeat: event.kind == KeyEventKind::Repeat,
            },
        });
    }
    let KeyCode::Char(c) = event.code else {
        return None;
    };
    let chord = event.modifiers.contains(KeyModifiers::SUPER)
        || (event.modifiers.contains(KeyModifiers::CONTROL)
            != event.modifiers.contains(KeyModifiers::ALT));
    if chord || c.is_control() {
        return None;
    }
    Some(RawInput {
        position: None,
        gesture: Gesture::TextInput(DisplayText::new(&c.to_string()).ok()?),
    })
}

/// The gesture of a mouse event, at the cell it happened in; `None` for a button other than the left one and for the ends of a scroll.
#[must_use]
pub fn mouse_input(event: MouseEvent) -> Option<RawInput> {
    let at = Point {
        x: i32::from(event.column),
        y: i32::from(event.row),
    };
    let gesture = match event.kind {
        MouseEventKind::Down(MouseButton::Left) => Gesture::Press(at),
        MouseEventKind::Up(MouseButton::Left) => Gesture::Release(at),
        MouseEventKind::Moved | MouseEventKind::Drag(MouseButton::Left) => Gesture::Move(at),
        MouseEventKind::ScrollUp => Gesture::Scroll {
            horizontal: 0,
            vertical: -1,
        },
        MouseEventKind::ScrollDown => Gesture::Scroll {
            horizontal: 0,
            vertical: 1,
        },
        _ => return None,
    };
    Some(RawInput {
        position: Some(at),
        gesture,
    })
}
