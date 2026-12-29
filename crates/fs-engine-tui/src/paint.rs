//! The painters: one function per block, drawing into the cells of the node's own geometry.
//!
//! Pattern: Visitor over the node tree (a node, then its children; the children of a list sit at their own geometry). Positions are
//! window-relative cells; everything is clipped to the buffer, so a node outside the grid draws nothing. A cue never rests on colour alone:
//! a selected line has the mark `>`, a disabled one is struck through, a problem has the mark `!`.

use fs_core_engine::{Node, Scene, StateFlag};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use unicode_width::UnicodeWidthStr;

use crate::palette::Palette;

/// The mark of a selected line.
pub const SELECTED_MARK: &str = ">";
/// The mark of a problem.
pub const PROBLEM_MARK: &str = "!";
/// The mark of a divider of a vertical split.
const BAR: &str = "\u{2502}";
/// The mark of a divider of a stacked split.
const RULE: &str = "\u{2500}";

/// Paints the scene: the client tree, then the trusted layer last.
pub fn scene(buffer: &mut Buffer, scene: &Scene, palette: &Palette) {
    let page = Style::default().fg(palette.ink).bg(palette.page);
    buffer.set_style(buffer.area, page);
    node(buffer, &scene.root, palette);
    crate::trusted::layer(buffer, &scene.trusted, palette);
    // the output floor: nothing a painter drew may carry a control character to the terminal
    crate::clean::sweep(buffer);
}

fn rect_of(buffer: &Buffer, node: &Node) -> Rect {
    crate::area::clip(buffer, node.geometry)
}

fn line(buffer: &mut Buffer, area: Rect, row: u16, text: &str, style: Style) {
    if area.width == 0 || row >= area.height {
        return;
    }
    let max = usize::from(area.width);
    let shown = crate::clean::fit(text, max);
    buffer.set_string(area.x, area.y + row, shown, style);
}

fn node(buffer: &mut Buffer, node_ref: &Node, palette: &Palette) {
    let area = rect_of(buffer, node_ref);
    let ink = Style::default().fg(palette.ink).bg(palette.page);
    let dim = Style::default().fg(palette.ink_dim).bg(palette.page);
    let bold = ink.add_modifier(Modifier::BOLD);
    match node_ref.block.as_str() {
        "text" => line(
            buffer,
            area,
            0,
            node_ref.text_slot("text").unwrap_or(""),
            ink,
        ),
        "empty-state" => {
            line(
                buffer,
                area,
                0,
                node_ref.text_slot("title").unwrap_or(""),
                bold,
            );
            line(
                buffer,
                area,
                1,
                node_ref.text_slot("text").unwrap_or(""),
                dim,
            );
            for (at, action) in node_ref.list_slot("activate").iter().enumerate() {
                let label = format!("[{}]", action.text_slot("label").unwrap_or(""));
                line(
                    buffer,
                    area,
                    u16::try_from(at).unwrap_or(0).saturating_add(3),
                    &label,
                    ink,
                );
            }
        }
        "item" => item(buffer, area, node_ref, palette),
        "detail-page" => detail_page(buffer, area, node_ref, palette),
        "partial-notice" => {
            let style = Style::default().fg(palette.problem_ink).bg(palette.problem);
            buffer.set_style(area, style);
            let text = format!(
                "{PROBLEM_MARK} {}",
                node_ref.text_slot("text").unwrap_or("")
            );
            line(buffer, area, 0, &text, style);
        }
        "status-line" => {
            let problem = node_ref.flag_slot("problem");
            let style = if problem {
                Style::default().fg(palette.problem_ink).bg(palette.problem)
            } else {
                Style::default().fg(palette.ink).bg(palette.bar)
            };
            buffer.set_style(area, style);
            let mark = if problem { PROBLEM_MARK } else { "i" };
            let text = format!("{mark} {}", node_ref.text_slot("text").unwrap_or(""));
            line(buffer, area, 0, &text, style);
        }
        "split" => dividers(buffer, node_ref, palette),
        "workbench" => workbench(buffer, area, node_ref, palette),
        "form-field" => crate::form_field::paint(buffer, area, node_ref, palette),
        "search-field" => crate::search_field::paint(buffer, area, node_ref, palette),
        "table" => crate::table::paint(buffer, area, node_ref, palette),
        _ => {}
    }
    for child in &node_ref.children {
        node(buffer, child, palette);
    }
}

fn item(buffer: &mut Buffer, area: Rect, item: &Node, palette: &Palette) {
    let selected = item.state.has(StateFlag::Selected);
    let disabled = item.state.has(StateFlag::Disabled);
    let mut style = Style::default().fg(palette.ink).bg(palette.page);
    if selected {
        style = Style::default().fg(palette.accent_ink).bg(palette.accent);
        buffer.set_style(area, style);
    }
    if disabled {
        style = style
            .fg(palette.ink_dim)
            .add_modifier(Modifier::CROSSED_OUT);
    }
    let mark = if selected { SELECTED_MARK } else { " " };
    let mut text = crate::clean::text(&format!("{mark} {}", item.text_slot("label").unwrap_or("")));
    if let Some(shortcut) = item.text_slot("shortcut") {
        let shortcut = crate::clean::text(shortcut);
        let gap = usize::from(area.width).saturating_sub(
            UnicodeWidthStr::width(text.as_str()) + UnicodeWidthStr::width(shortcut.as_str()),
        );
        text.push_str(&" ".repeat(gap));
        text.push_str(&shortcut);
    }
    line(buffer, area, 0, &text, style);
}

fn detail_page(buffer: &mut Buffer, area: Rect, page: &Node, palette: &Palette) {
    let ink = Style::default().fg(palette.ink).bg(palette.page);
    let dim = Style::default().fg(palette.ink_dim).bg(palette.page);
    let mut row = 0_u16;
    let mut put = |buffer: &mut Buffer, text: &str, style: Style| {
        line(buffer, area, row, text, style);
        row = row.saturating_add(1);
    };
    if let Some(name) = page.picture_slot("face") {
        // a terminal shows no picture: the name is said, never an image made up
        put(buffer, &format!("[picture: {name}]"), dim);
    }
    put(
        buffer,
        page.text_slot("title").unwrap_or(""),
        ink.add_modifier(Modifier::BOLD),
    );
    if let Some(summary) = page.text_slot("summary") {
        put(buffer, summary, dim);
    }
    if let Some(state) = page.text_slot("state") {
        put(buffer, state, dim);
    }
    for field in page.list_slot("fields") {
        let text = format!(
            "{}: {}",
            field.text_slot("label").unwrap_or(""),
            field.text_slot("value").unwrap_or("")
        );
        put(buffer, &text, ink);
    }
}

fn dividers(buffer: &mut Buffer, split: &Node, palette: &Palette) {
    let style = Style::default().fg(palette.line).bg(palette.page);
    let origin = split.geometry;
    let mut panes = split.children.iter().map(|c| c.geometry);
    let Some(first) = panes.next() else {
        return;
    };
    for pane in panes {
        if pane.x() == first.x() {
            horizontal(buffer, split, pane.y() - origin.y() - 1, style);
        } else {
            vertical(buffer, split, pane.x() - origin.x() - 1, style);
        }
    }
}

fn vertical(buffer: &mut Buffer, split: &Node, offset: i32, style: Style) {
    let area = rect_of(buffer, split);
    let Ok(dx) = u16::try_from(offset) else {
        return;
    };
    if dx >= area.width {
        return;
    }
    for y in 0..area.height {
        buffer.set_string(area.x + dx, area.y + y, BAR, style);
    }
}

fn horizontal(buffer: &mut Buffer, split: &Node, offset: i32, style: Style) {
    let area = rect_of(buffer, split);
    let Ok(dy) = u16::try_from(offset) else {
        return;
    };
    if dy >= area.height {
        return;
    }
    buffer.set_string(
        area.x,
        area.y + dy,
        RULE.repeat(usize::from(area.width)),
        style,
    );
}

fn workbench(buffer: &mut Buffer, area: Rect, bench: &Node, palette: &Palette) {
    let Some(side) = bench
        .number_slot("side-width")
        .and_then(|n| u16::try_from(n).ok())
    else {
        return;
    };
    if side == 0 || side > area.width {
        return;
    }
    let style = Style::default().fg(palette.line).bg(palette.page);
    for y in 0..area.height {
        buffer.set_string(area.x + side - 1, area.y + y, BAR, style);
    }
}
