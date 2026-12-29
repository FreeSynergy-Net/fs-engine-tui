//! The cells of a node: its geometry clipped to the grid.
//!
//! Pattern: Value function – a surface that starts left of or above the grid is SHORTENED by the part outside, never moved.

use fs_core_engine_contract::Geometry;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

/// The part of `geometry` that lies inside the grid of `buffer`.
#[must_use]
pub fn clip(buffer: &Buffer, geometry: Geometry) -> Rect {
    let (x, y) = (i64::from(geometry.x()), i64::from(geometry.y()));
    let (right, bottom) = (
        x + i64::from(geometry.width()),
        y + i64::from(geometry.height()),
    );
    let cut = |v: i64| u16::try_from(v.clamp(0, i64::from(u16::MAX))).unwrap_or(u16::MAX);
    let (x0, y0) = (cut(x), cut(y));
    Rect::new(
        x0,
        y0,
        cut(right).saturating_sub(x0),
        cut(bottom).saturating_sub(y0),
    )
    .intersection(buffer.area)
}

#[cfg(test)]
mod tests;
