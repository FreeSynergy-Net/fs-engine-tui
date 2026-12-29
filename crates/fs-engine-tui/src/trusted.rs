//! The trusted layer in cells: the frame with the program identity, the AI mark, the safe zone and the vault or door prompt (a box whose
//! first row names its kind and its title). The prompt is drawn last, above everything. The text the person types is never drawn by the
//! engine: the keys and the typed text go to the host (the compositor routes them to the prompt while it is open, `route_input`), which
//! answers; the engine only shows where the prompt is.
//!
//! Pattern: Adapter – the layer is plain data of the contract; every surface is placed at the geometry the compositor sent and drawn LAST,
//! above the whole client tree. These painters are not in the table of client blocks, so no client block name can reach them. A cue is
//! never a colour alone: the AI mark is the word `AI`.

use fs_core_engine::{AiMark, Geometry, PromptKind, TrustedLayer};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};

use crate::palette::Palette;

/// The word of the AI mark.
pub const AI_MARK: &str = "AI";
/// The word of a vault prompt (a cue is never a colour alone).
pub const VAULT_WORD: &str = "VAULT";
/// The word of a door prompt.
pub const DOOR_WORD: &str = "DOOR";

fn rect(buffer: &Buffer, geometry: Geometry) -> Rect {
    crate::area::clip(buffer, geometry)
}

/// Clears the area to spaces in `style`: what a client drew there must not show through a trusted surface.
fn fill(buffer: &mut Buffer, area: Rect, style: Style) {
    let blank = " ".repeat(usize::from(area.width));
    for y in area.y..area.y.saturating_add(area.height) {
        buffer.set_string(area.x, y, &blank, style);
    }
}

fn put(buffer: &mut Buffer, area: Rect, row: u16, text: &str, style: Style) {
    if row < area.height && area.width > 0 {
        let shown = crate::clean::fit(text, usize::from(area.width));
        buffer.set_string(area.x, area.y + row, shown, style);
    }
}

/// Paints the layer: the frame, the safe zone, then the prompt (above everything).
pub fn layer(buffer: &mut Buffer, layer: &TrustedLayer, palette: &Palette) {
    if let Some(frame) = layer.frame() {
        let area = rect(buffer, frame.geometry);
        let bar = Style::default()
            .fg(palette.ink)
            .bg(palette.title)
            .add_modifier(Modifier::BOLD);
        fill(buffer, area, bar);
        put(buffer, area, 0, frame.program.as_str(), bar);
        if layer.ai_mark() == Some(AiMark::Present) {
            let marked = Style::default()
                .fg(palette.accent_ink)
                .bg(palette.accent)
                .add_modifier(Modifier::BOLD);
            let width = usize::from(area.width);
            if let Some(offset) = width
                .checked_sub(AI_MARK.len())
                .and_then(|at| u16::try_from(at).ok())
            {
                buffer.set_string(area.x + offset, area.y, AI_MARK, marked);
            }
        }
    }
    if let Some(zone) = layer.safe_zone() {
        // the area the client may not cover: kept clear, painted in the page colour
        let area = rect(buffer, zone);
        fill(
            buffer,
            area,
            Style::default().fg(palette.ink).bg(palette.page),
        );
    }
    if let Some(prompt) = layer.prompt() {
        let area = rect(buffer, prompt.geometry);
        fill(
            buffer,
            area,
            Style::default().fg(palette.ink).bg(palette.surface),
        );
        let word = match prompt.kind {
            PromptKind::Vault => VAULT_WORD,
            PromptKind::Door => DOOR_WORD,
        };
        let head = Style::default()
            .fg(palette.accent_ink)
            .bg(palette.accent)
            .add_modifier(Modifier::BOLD);
        let title = format!("{word} {}", prompt.title.as_str());
        let row = Rect::new(area.x, area.y, area.width, area.height.min(1));
        fill(buffer, row, head);
        put(buffer, area, 0, &title, head);
    }
}
