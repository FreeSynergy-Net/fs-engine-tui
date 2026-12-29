//! The painter of the block `search-field`: one line, the icon, the query or its placeholder, the clear part and the count of the hits.
//!
//! Pattern: Visitor step (one function over a node, called by `paint`). The node carries the text slots `query` and `placeholder`, the whole
//! number `hits` and the state flags `Disabled`, `Focused` and `Busy`. A state never rests on colour alone: `/` is the icon, `~` goes before a
//! placeholder, `|` after the text of the field that has the focus, `(off)` after a disabled field (struck through), `x` is the clear part
//! while there is a query that can be cleared, `...` takes the place of the count while the search runs. These are the marks of the Blinc
//! drawer, so both engines say the same words; the pure function [`line`] gives the words, [`paint`] gives them cells and a look.

use fs_core_engine::{Node, SlotValue, StateFlag};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use crate::palette::Palette;

/// The icon of the field.
pub const ICON_MARK: &str = "/";
/// The clear part, drawn while there is a query that can be cleared.
pub const CLEAR_MARK: &str = "x";
/// Drawn instead of the count while the search runs.
pub const BUSY_MARK: &str = "...";
/// The mark before the placeholder of an empty field.
pub const PLACEHOLDER_MARK: &str = "~";
/// The caret after the text of the field that has the focus.
pub const FOCUS_MARK: &str = "|";
/// The mark after a disabled field.
pub const DISABLED_MARK: &str = "(off)";
/// The most characters of the query drawn (a longer text is cut for the drawing only).
pub const MOST_QUERY_CHARS: usize = 256;

/// The words of the field on its one line, left to right, joined by single spaces.
#[must_use]
pub fn line(field: &Node) -> String {
    let query = field.text_slot("query").unwrap_or("");
    let placeholder = field.text_slot("placeholder");
    let disabled = field.state.has(StateFlag::Disabled);
    let busy = field.state.has(StateFlag::Busy);
    let mut words = vec![ICON_MARK.to_owned()];
    if query.is_empty() {
        if let Some(text) = placeholder {
            words.push(PLACEHOLDER_MARK.to_owned());
            words.push(text.to_owned());
        }
    } else {
        words.push(query.chars().take(MOST_QUERY_CHARS).collect());
    }
    if disabled {
        words.push(DISABLED_MARK.to_owned());
    }
    if field.state.has(StateFlag::Focused) {
        words.push(FOCUS_MARK.to_owned());
    }
    if !query.is_empty() && !disabled {
        words.push(CLEAR_MARK.to_owned());
    }
    if busy {
        words.push(BUSY_MARK.to_owned());
    } else if !query.is_empty()
        && let Some(SlotValue::Number(hits)) = field.slot("hits")
    {
        words.push(hits.to_string());
    }
    words.join(" ")
}

/// Draws the field on the first row of `area`, cut at the width of the area.
pub fn paint(buffer: &mut Buffer, area: Rect, field: &Node, palette: &Palette) {
    if area.height == 0 || area.width == 0 {
        return;
    }
    let ink = Style::default().fg(palette.ink).bg(palette.page);
    let style = if field.state.has(StateFlag::Disabled) {
        Style::default()
            .fg(palette.ink_dim)
            .bg(palette.page)
            .add_modifier(Modifier::CROSSED_OUT)
    } else {
        ink
    };
    let shown = crate::clean::fit(&line(field), usize::from(area.width));
    buffer.set_string(area.x, area.y, shown, style);
}
