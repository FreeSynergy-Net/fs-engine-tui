//! The painter of the block `grid`: the list view as a head (unless the grid is headless) with the sort marks and a rule under it, then one
//! line per row with the marks of its state in front, the cells in columns of equal width, and the position line of a page of a longer list.
//!
//! Pattern: Visitor step (one function over a node, called by `paint`), over the values of the model of `fs-core-component`. The node carries
//! the lists `columns` (text `label`, text `order`, flag `sortable`, number `rank`) and `rows` (a list `cells` of nodes with the text `label`,
//! text `mark`, flags `selected` and `current`), the flag `headless`, and the numbers `count` and `offset`. The room a column asks for in
//! pixels or shares does not apply to cells: the columns are of equal width, as in the table. A row has two marks in front that are text, never
//! colour alone: `>` for the row under the keyboard and `*` for a selected row. The picture name of a row (a glyph) needs graphics and is not drawn.

use fs_core_component::grid::{Grid, GridColumn, GridRow, SortOrder};
use fs_core_engine::Node;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use crate::palette::Palette;

/// The mark of a head sorted smallest first.
pub const ASCENDING_MARK: &str = "\u{25b2}";
/// The mark of a head sorted largest first.
pub const DESCENDING_MARK: &str = "\u{25bc}";
/// The mark of a head that can sort and is not sorted now.
pub const SORTABLE_MARK: &str = "\u{2195}";
/// The mark in front of the row under the keyboard.
pub const CURRENT_MARK: &str = ">";
/// The mark in front of a selected row.
pub const SELECTED_MARK: &str = "*";
/// The cells between two columns.
const GAP: u16 = 1;
/// The rule under the head.
const RULE: &str = "\u{2500}";

fn column_of(node: &Node) -> GridColumn {
    GridColumn {
        id: node.text_slot("id").map(str::to_owned),
        label: node.text_slot("label").unwrap_or("").to_owned(),
        sortable: node.flag_slot("sortable"),
        order: node.text_slot("order").and_then(SortOrder::from_word),
        rank: node.number_slot("rank").and_then(|n| u8::try_from(n).ok()),
        ..GridColumn::new("")
    }
}

fn row_of(node: &Node) -> GridRow {
    GridRow {
        key: node.id.value().to_string(),
        cells: node
            .list_slot("cells")
            .iter()
            .map(|c| c.text_slot("label").unwrap_or("").to_owned())
            .collect(),
        mark: node.text_slot("mark").map(str::to_owned),
        glyph: None,
        selected: node.flag_slot("selected"),
        current: node.flag_slot("current"),
    }
}

/// The values the node carries; a missing slot is an empty list, no count and no mark.
pub fn values(node: &Node) -> Grid {
    Grid {
        columns: node.list_slot("columns").iter().map(column_of).collect(),
        rows: node.list_slot("rows").iter().map(row_of).collect(),
        headless: node.flag_slot("headless"),
        cells_hold: node.flag_slot("cells-hold"),
        count: node
            .number_slot("count")
            .and_then(|n| usize::try_from(n).ok()),
        offset: node
            .number_slot("offset")
            .and_then(|n| usize::try_from(n).ok())
            .unwrap_or(0),
    }
}

/// The sort mark of a head: the order as a glyph with the rank when more than one column is sorted, the quiet mark of a head that can sort,
/// none for a plain head.
pub fn sort_text(column: &GridColumn, sorted: usize) -> Option<String> {
    let mark = match column.order {
        Some(SortOrder::Ascending) => ASCENDING_MARK,
        Some(SortOrder::Descending) => DESCENDING_MARK,
        None if column.sortable => return Some(SORTABLE_MARK.to_owned()),
        None => return None,
    };
    Some(match column.rank {
        Some(rank) if sorted > 1 => format!("{mark}{rank}"),
        _ => mark.to_owned(),
    })
}

/// The position line of a page of a longer list (`3-5/12`).
pub fn position_text(view: &Grid) -> Option<String> {
    let (first, last, count) = view.window()?;
    Some(format!("{first}-{last}/{count}"))
}

/// The two marks in front of a row.
pub fn row_prefix(row: &GridRow) -> String {
    format!(
        "{}{} ",
        if row.current { CURRENT_MARK } else { " " },
        if row.selected { SELECTED_MARK } else { " " }
    )
}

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

fn cells_line(
    buffer: &mut Buffer,
    area: Rect,
    row: u16,
    x0: u16,
    widths: &[u16],
    cells: &[String],
    style: Style,
) {
    if row >= area.height {
        return;
    }
    let mut x = area.x.saturating_add(x0);
    for (at, width) in widths.iter().enumerate() {
        let text = crate::clean::fit(
            &crate::clean::text(cells.get(at).map_or("", String::as_str)),
            usize::from(*width),
        );
        buffer.set_string(x, area.y + row, text, style);
        x = x.saturating_add(width + GAP);
    }
}

/// Paints the grid of `node` into `area`.
pub fn paint(buffer: &mut Buffer, area: Rect, node: &Node, palette: &Palette) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    let view = values(node);
    let ink = Style::default().fg(palette.ink).bg(palette.page);
    let bold = ink.add_modifier(Modifier::BOLD);
    let front = u16::try_from(row_prefix(&GridRow::default()).len()).unwrap_or(3);
    let widths = widths(area.width.saturating_sub(front), view.width());
    let mut row: u16 = 0;
    if !view.headless {
        let sorted = view.sorted();
        let heads: Vec<String> = view
            .columns
            .iter()
            .take(view.width())
            .map(|c| match sort_text(c, sorted) {
                Some(mark) => format!("{} {mark}", c.label),
                None => c.label.clone(),
            })
            .collect();
        cells_line(buffer, area, row, front, &widths, &heads, bold);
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
    }
    for (at, data) in view.rows.iter().enumerate() {
        if row >= area.height {
            return;
        }
        let mut style = ink;
        if data.selected {
            style = Style::default().fg(palette.accent_ink).bg(palette.accent);
            buffer.set_style(Rect::new(area.x, area.y + row, area.width, 1), style);
        }
        buffer.set_string(area.x, area.y + row, row_prefix(data), style);
        let mut cells = view.cells(at);
        if let (Some(mark), Some(first)) = (&data.mark, cells.first_mut()) {
            *first = format!("{mark} {first}");
        }
        cells_line(buffer, area, row, front, &widths, &cells, style);
        row += 1;
    }
    if let Some(line) = position_text(&view)
        && row < area.height
    {
        let shown = crate::clean::fit(&line, usize::from(area.width));
        buffer.set_string(area.x, area.y + row, shown, ink);
    }
}
