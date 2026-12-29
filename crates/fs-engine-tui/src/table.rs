//! The painter of the block `table`: a caption, a head line with a rule under it, then one line per row, the columns of equal width.
//!
//! Pattern: Visitor step (one function over a node, called by `paint`). The node carries `caption` (text), `columns` (a list of nodes with the
//! text slot `label`) and `rows` (a list of nodes with `cells`, a list of nodes with `label`). A cell is cut at its column, a row with fewer
//! cells than columns leaves the rest empty, a row beyond the height is not drawn. The head is bold and has a rule under it, so the head
//! never rests on weight alone.

use fs_core_engine_contract::Node;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use crate::palette::Palette;

/// The rule under the head.
const RULE: &str = "\u{2500}";
/// The cells between two columns.
const GAP: u16 = 1;

/// The width of every column and the cells that are left over (they widen the first columns by one each).
fn widths(total: u16, columns: usize) -> Vec<u16> {
    let Ok(count) = u16::try_from(columns) else {
        return Vec::new();
    };
    if count == 0 {
        return Vec::new();
    }
    let space = total.saturating_sub(GAP * (count - 1));
    let (each, extra) = (space / count, space % count);
    (0..count).map(|at| each + u16::from(at < extra)).collect()
}

/// Draws `cells` side by side from `row` of `area`, each cut at its column.
fn cells_line(
    buffer: &mut Buffer,
    area: Rect,
    row: u16,
    widths: &[u16],
    cells: &[&str],
    style: Style,
) {
    if row >= area.height {
        return;
    }
    let mut x = area.x;
    for (at, width) in widths.iter().enumerate() {
        let text: String = cells
            .get(at)
            .copied()
            .unwrap_or("")
            .chars()
            .take(usize::from(*width))
            .collect();
        buffer.set_string(x, area.y + row, text, style);
        x = x.saturating_add(width + GAP);
    }
}

/// Paints the table of `node` into `area`.
pub fn paint(buffer: &mut Buffer, area: Rect, node: &Node, palette: &Palette) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let ink = Style::default().fg(palette.ink).bg(palette.page);
    let bold = ink.add_modifier(Modifier::BOLD);
    let mut row: u16 = 0;
    if let Some(caption) = node.text_slot("caption") {
        let shown: String = caption.chars().take(usize::from(area.width)).collect();
        buffer.set_string(area.x, area.y, shown, bold);
        row += 1;
    }
    let columns: Vec<&str> = node
        .list_slot("columns")
        .iter()
        .map(|c| c.text_slot("label").unwrap_or(""))
        .collect();
    let widths = widths(area.width, columns.len());
    cells_line(buffer, area, row, &widths, &columns, bold);
    row += 1;
    if row < area.height {
        buffer.set_string(
            area.x,
            area.y + row,
            RULE.repeat(usize::from(area.width)),
            ink,
        );
        row += 1;
    }
    for table_row in node.list_slot("rows") {
        let cells: Vec<&str> = table_row
            .list_slot("cells")
            .iter()
            .map(|c| c.text_slot("label").unwrap_or(""))
            .collect();
        cells_line(buffer, area, row, &widths, &cells, ink);
        row += 1;
    }
}
