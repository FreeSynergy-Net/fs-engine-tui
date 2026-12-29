//! Tests of the clip: a surface is shortened by the part outside the grid, never moved.
//!
//! Pattern: Table of cases.

use super::clip;
use fs_core_engine_contract::Geometry;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;

fn grid() -> Buffer {
    Buffer::empty(Rect::new(0, 0, 20, 4))
}

fn clipped(x: i32, y: i32, width: u32, height: u32) -> Rect {
    clip(
        &grid(),
        Geometry::new(x, y, width, height).expect("geometry"),
    )
}

#[test]
fn a_surface_inside_the_grid_is_unchanged() {
    assert_eq!(clipped(2, 1, 5, 2), Rect::new(2, 1, 5, 2));
}

#[test]
fn a_surface_left_of_or_above_the_grid_is_shortened_by_the_part_outside() {
    assert_eq!(clipped(-3, 0, 6, 1), Rect::new(0, 0, 3, 1));
    assert_eq!(clipped(0, -1, 4, 3), Rect::new(0, 0, 4, 2));
}

#[test]
fn a_surface_right_of_or_below_the_grid_is_cut_at_the_edge() {
    assert_eq!(clipped(18, 3, 6, 4), Rect::new(18, 3, 2, 1));
}

#[test]
fn a_surface_wholly_outside_is_empty() {
    assert_eq!(clipped(-9, 0, 4, 1).width, 0);
    assert_eq!(clipped(30, 0, 4, 1).width, 0);
}
