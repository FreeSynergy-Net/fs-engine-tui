//! The painter of the block `detail-page`: the page of one object, the name of its picture, the title, the summary, the state, then the fields.
//!
//! Pattern: Visitor step (one function over a node, called by `paint`). The node carries the text slots `title`, `summary`, `state` and `more`,
//! the picture slot `face` and the list `fields` (each item with the text slots `label` and `value`; a field with no value is drawn with an
//! empty one). A terminal shows no picture, so the name is said as `[picture: name]`. Past [`MOST_FIELDS`] the page says how many fields are
//! not drawn (the part `more` of the block: the text slot `more` with `{n}` for the count, else `+N`), as the Blinc drawer does. The pure
//! function [`rows`] gives the words, [`paint`] gives them cells and a look.

use fs_core_engine::Node;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use crate::form_field::{more_line, shown_text};
use crate::palette::Palette;

/// The most fields the page draws (the same data as the component block; a longer list is cut here and the rest is counted).
pub const MOST_FIELDS: usize = 64;

/// What a row of the page is, for its look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The title (bold).
    Title,
    /// The name of the picture, the summary, the state and the count of fields not drawn (dim).
    Note,
    /// A field, `label: value`.
    Field,
}

/// One row of text of the page and what it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The words.
    pub text: String,
    /// What it is.
    pub role: Role,
}

fn row(text: String, role: Role) -> Row {
    Row { text, role }
}

/// The words of the page, top to bottom.
#[must_use]
pub fn rows(page: &Node) -> Vec<Row> {
    let mut out = Vec::new();
    if let Some(name) = page.picture_slot("face") {
        out.push(row(format!("[picture: {name}]"), Role::Note));
    }
    out.push(row(
        shown_text(page, "title").unwrap_or("").to_owned(),
        Role::Title,
    ));
    for slot in ["summary", "state"] {
        if let Some(text) = shown_text(page, slot) {
            out.push(row(text.to_owned(), Role::Note));
        }
    }
    let fields = page.list_slot("fields");
    for field in fields.iter().take(MOST_FIELDS) {
        let text = format!(
            "{}: {}",
            field.text_slot("label").unwrap_or(""),
            shown_text(field, "value").unwrap_or("")
        );
        out.push(row(text, Role::Field));
    }
    let hidden = fields.len().saturating_sub(MOST_FIELDS);
    if hidden > 0 {
        out.push(row(more_line(hidden, page.text_slot("more")), Role::Note));
    }
    out
}

/// Draws the page at the top of `area`, one text row per line, cut at the width of the area.
pub fn paint(buffer: &mut Buffer, area: Rect, page: &Node, palette: &Palette) {
    let ink = Style::default().fg(palette.ink).bg(palette.page);
    let dim = Style::default().fg(palette.ink_dim).bg(palette.page);
    for (at, text_row) in rows(page).iter().enumerate() {
        let Ok(offset) = u16::try_from(at) else {
            return;
        };
        if offset >= area.height || area.width == 0 {
            return;
        }
        let style = match text_row.role {
            Role::Title => ink.add_modifier(Modifier::BOLD),
            Role::Note => dim,
            Role::Field => ink,
        };
        let shown = crate::clean::fit(&text_row.text, usize::from(area.width));
        buffer.set_string(area.x, area.y + offset, shown, style);
    }
}
