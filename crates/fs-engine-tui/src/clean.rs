//! The output floor: no control character of a scene reaches the terminal, and no text is wider than its place. Object text (a cell, a caption, a label, the title of the window)
//! is data from a program that may be hostile; an ESC, a C1 control or a BEL in it could close a sequence and open another one (the clipboard
//! of the terminal by `OSC 52`, its title, the cursor, a mode) and the bidirectional controls could turn a line around; the list of such characters is the one of the contract (`is_unsafe_character`), this module keeps none. [`text`] maps each such
//! character to U+FFFD (a visible mark, never silence); every painter and the window title go through it, and [`fit`] also cuts by display
//! width (a wide character takes two cells). [`sweep`] over the whole buffer after every painter ran is the net under them.
//!
//! Pattern: Sanitiser at the boundary (one pass before the output, never a filter per painter).

use fs_core_engine::is_unsafe_character;
use ratatui::buffer::Buffer;
use unicode_width::UnicodeWidthChar;

/// The replacement of a character that may not reach the terminal.
const MARK: char = '\u{FFFD}';

/// The text with each unsafe character mapped to U+FFFD.
#[must_use]
pub fn text(text: &str) -> String {
    text.chars()
        .map(|c| if is_unsafe_character(c) { MARK } else { c })
        .collect()
}

/// The cleaned text cut so that it takes at most `cells` cells of width (a wide character takes two and is never cut in half).
#[must_use]
pub fn fit(text: &str, cells: usize) -> String {
    let mut used = 0;
    let mut out = String::new();
    for c in self::text(text).chars() {
        let width = c.width().unwrap_or(0);
        if used + width > cells {
            break;
        }
        used += width;
        out.push(c);
    }
    out
}

/// Maps every unsafe character that is still in a cell to U+FFFD (the net under the painters).
pub fn sweep(buffer: &mut Buffer) {
    let area = buffer.area;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if let Some(cell) = buffer.cell_mut((x, y))
                && cell.symbol().chars().any(is_unsafe_character)
            {
                let cleaned = text(cell.symbol());
                cell.set_symbol(&cleaned);
            }
        }
    }
}
