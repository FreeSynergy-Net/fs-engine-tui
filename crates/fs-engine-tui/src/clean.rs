//! The output floor: no control character of a scene reaches the terminal. Object text (a cell, a caption, a label, the title of the window)
//! is data from a program that may be hostile; an ESC, a C1 control or a BEL in it could close a sequence and open another one (the clipboard
//! of the terminal by `OSC 52`, its title, the cursor, a mode). Two places only: [`sweep`] over the whole buffer after every painter ran (so a
//! painter, the trusted layer included, needs no filter of its own) and [`text`] for the one string that is written as an escape sequence
//! (the window title).
//!
//! Pattern: Sanitiser at the boundary (one pass before the output, never a filter per painter).

use ratatui::buffer::Buffer;

/// The text without its control characters (C0, DEL and C1).
#[must_use]
pub fn text(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

/// Replaces every cell that holds a control character by an empty cell.
pub fn sweep(buffer: &mut Buffer) {
    let area = buffer.area;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if let Some(cell) = buffer.cell_mut((x, y)) {
                if cell.symbol().chars().any(char::is_control) {
                    cell.set_symbol(" ");
                }
            }
        }
    }
}
