//! The output floor: no control character of a scene reaches the terminal, and no text is wider than its place. Object text (a cell, a
//! caption, a label, the title of the window) is data from a program that may be hostile. What the floor refuses is what person text
//! refuses plus the controls: the control characters (C0, DEL, C1: an ESC, a CSI or a BEL could close a sequence and open another one, the
//! clipboard of the terminal by `OSC 52`, its title, the cursor, a mode), the bidirectional embeddings, overrides and isolates (they could turn a line around; the marks U+200E, U+200F and U+061C pass, a person writes them) and
//! the line and paragraph separators U+2028 and U+2029 (the list of the bidi controls is `fs_core_characters::is_bidi_control`). [`text`] maps each such character to U+FFFD (a visible mark, never silence); every
//! painter and the window title go through it. Everything else passes, so a text a person may store displays unbroken (a Persian word
//! with ZWNJ, an emoji family with ZWJ, a flag made of tag characters, a soft hyphen): the terminal problem of those is WIDTH, not safety.
//! [`fit`] measures by grapheme cluster (`unicode-segmentation` and `unicode-width`, foreign crates unchanged): a ZWJ sequence or a flag is
//! one cluster, tag characters and the zero width space take no cell, a wide cluster takes two. [`sweep`] over the whole buffer after every
//! painter ran is the net under them.
//!
//! Pattern: Sanitiser at the boundary (one pass before the output, never a filter per painter).

use fs_core_characters::is_bidi_control;
use ratatui::buffer::Buffer;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// The replacement of a character that may not reach the terminal.
const MARK: char = '\u{FFFD}';

/// Is the character one that may not reach the terminal: a control character, a bidirectional control, or the line or paragraph separator?
fn is_unsafe(c: char) -> bool {
    c.is_control() || is_bidi_control(c) || matches!(c, '\u{2028}' | '\u{2029}')
}

/// The text with each unsafe character mapped to U+FFFD.
#[must_use]
pub fn text(text: &str) -> String {
    text.chars()
        .map(|c| if is_unsafe(c) { MARK } else { c })
        .collect()
}

/// The cleaned text cut so that it takes at most `cells` cells of width, by grapheme cluster (a wide cluster takes two and is never cut in
/// half; a ZWJ sequence or a flag is one cluster).
#[must_use]
pub fn fit(text: &str, cells: usize) -> String {
    let mut used = 0;
    let mut out = String::new();
    for cluster in self::text(text).graphemes(true) {
        let width = cluster.width();
        if used + width > cells {
            break;
        }
        used += width;
        out.push_str(cluster);
    }
    out
}

/// Maps every unsafe character that is still in a cell to U+FFFD (the net under the painters).
pub fn sweep(buffer: &mut Buffer) {
    let area = buffer.area;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if let Some(cell) = buffer.cell_mut((x, y))
                && cell.symbol().chars().any(is_unsafe)
            {
                let cleaned = text(cell.symbol());
                cell.set_symbol(&cleaned);
            }
        }
    }
}
