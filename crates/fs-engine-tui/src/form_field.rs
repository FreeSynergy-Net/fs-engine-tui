//! The painter of the block `form-field`: one row of a form, a label with a value or an input, choices, a hint and the states.
//!
//! Pattern: Visitor step (one function over a node, called by `paint`). The node carries the text slots `label`, `value`, `placeholder`,
//! `hint`, `problem` and `more`, the flags `required` and `display`, and `choices` (a list of nodes with the text slot `label` and the flag
//! `checked`). The states `disabled` and `focus` are the state flags of the node. A state never rests on colour alone: `*` after the label
//! of a required row, `(off)` after the label of a disabled one (and its input struck through), `!` before the problem, `~` before a
//! placeholder, `|` after the text of the input that has the focus, `[x]` and `[ ]` before the choices. These are the marks of the Blinc
//! drawer, so both engines say the same words; the pure function [`rows`] gives the words, [`paint`] gives them cells and looks. A secret
//! value arrives masked in the node and is drawn as it is.

use fs_core_engine::{Node, SlotValue, StateFlag};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use crate::palette::Palette;

/// What a hidden value shows: always the same dots (the same as the Blinc drawer), so the reader sees that a value is hidden and nothing
/// of its length.
pub const MASK: &str = "\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}\u{2022}";
/// The mark after the label of a required row.
pub const REQUIRED_MARK: &str = "*";
/// The mark after the label of a disabled row.
pub const DISABLED_MARK: &str = "(off)";
/// The mark before the words of a problem.
pub const PROBLEM_MARK: &str = "!";
/// The mark before the text of an empty input that shows its placeholder.
pub const PLACEHOLDER_MARK: &str = "~";
/// The caret after the text of the input that has the focus.
pub const FOCUS_MARK: &str = "|";
/// The tick of a chosen choice.
pub const CHECKED_MARK: &str = "[x]";
/// The tick of a choice that is not chosen.
pub const UNCHECKED_MARK: &str = "[ ]";
/// The most choices the row draws (the same data as the component block; a longer set is cut here and the rest is counted).
pub const MOST_CHOICES: usize = 50;

/// What a row of text is, for its look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The label (bold).
    Label,
    /// The input or a choice.
    Input,
    /// The words of a hint, or the count of choices not drawn (dim).
    Note,
    /// The words of a problem.
    Problem,
}

/// One row of text of a form row and what it is.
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

/// The text of the slot as it is drawn: a secret value arrives masked in the node and is drawn as the dots, never as an empty text (the same as the Blinc drawer).
pub(crate) fn shown_text<'a>(node: &'a Node, slot: &str) -> Option<&'a str> {
    if matches!(node.slot(slot), Some(SlotValue::Masked)) {
        Some(MASK)
    } else {
        node.text_slot(slot)
    }
}

/// The words of the row, top to bottom: the label line (with the marks of its states), then the input or the choices, then the note. A
/// display row (the flag `display`) is ONE line, `label: value`.
#[must_use]
pub fn rows(field: &Node) -> Vec<Row> {
    let mut label = field.text_slot("label").unwrap_or("").to_owned();
    if field.flag_slot("required") {
        label = format!("{label} {REQUIRED_MARK}");
    }
    let disabled = field.state.has(StateFlag::Disabled);
    if disabled {
        label = format!("{label} {DISABLED_MARK}");
    }
    let value = shown_text(field, "value").unwrap_or("");
    if field.flag_slot("display") {
        return vec![row(format!("{label}: {value}"), Role::Label)];
    }
    let mut out = vec![row(label, Role::Label)];
    let choices = field.list_slot("choices");
    if choices.is_empty() {
        let mut input = String::new();
        let placeholder = field.text_slot("placeholder");
        let shown = if value.is_empty() {
            placeholder
        } else {
            Some(value)
        };
        if value.is_empty() && placeholder.is_some() {
            input.push_str(PLACEHOLDER_MARK);
            input.push(' ');
        }
        input.push_str(shown.unwrap_or(""));
        if field.state.has(StateFlag::Focused) {
            input.push_str(FOCUS_MARK);
        }
        out.push(row(input, Role::Input));
    } else {
        for choice in choices.iter().take(MOST_CHOICES) {
            let tick = if choice.flag_slot("checked") {
                CHECKED_MARK
            } else {
                UNCHECKED_MARK
            };
            let text = format!("{tick} {}", choice.text_slot("label").unwrap_or(""));
            out.push(row(text, Role::Input));
        }
        if field.state.has(StateFlag::Focused) {
            out[0].text = format!("{} {FOCUS_MARK}", out[0].text);
        }
        let hidden = choices.len().saturating_sub(MOST_CHOICES);
        if hidden > 0 {
            let ticked = choices
                .iter()
                .skip(MOST_CHOICES)
                .filter(|choice| choice.flag_slot("checked"))
                .count();
            let mut line = more_line(hidden, field.text_slot("more"));
            if ticked > 0 {
                line = format!("{line} ({ticked} {CHECKED_MARK})");
            }
            out.push(row(line, Role::Note));
        }
    }
    if let Some(problem) = field.text_slot("problem") {
        out.push(row(format!("{PROBLEM_MARK} {problem}"), Role::Problem));
    } else if let Some(hint) = field.text_slot("hint") {
        out.push(row(hint.to_owned(), Role::Note));
    }
    out
}

/// The line that says how many choices are not drawn: the text the node carries (`more`) with `{n}` replaced by the count, else `+N`.
pub(crate) fn more_line(hidden: usize, more: Option<&str>) -> String {
    more.map_or_else(
        || format!("+{hidden}"),
        |text| text.replace("{n}", &hidden.to_string()),
    )
}

/// Draws the form row at the top of `area`, one text row per line, cut at the width of the area.
pub fn paint(buffer: &mut Buffer, area: Rect, field: &Node, palette: &Palette) {
    let ink = Style::default().fg(palette.ink).bg(palette.page);
    let dim = Style::default().fg(palette.ink_dim).bg(palette.page);
    let problem = Style::default().fg(palette.problem_ink).bg(palette.problem);
    let disabled = field.state.has(StateFlag::Disabled);
    for (at, text_row) in rows(field).iter().enumerate() {
        let Ok(offset) = u16::try_from(at) else {
            return;
        };
        if offset >= area.height || area.width == 0 {
            return;
        }
        let style = match text_row.role {
            Role::Label => ink.add_modifier(Modifier::BOLD),
            Role::Input if disabled => dim.add_modifier(Modifier::CROSSED_OUT),
            Role::Input => ink,
            Role::Note => dim,
            Role::Problem => problem,
        };
        let shown = crate::clean::fit(&text_row.text, usize::from(area.width));
        buffer.set_string(area.x, area.y + offset, shown, style);
    }
}
