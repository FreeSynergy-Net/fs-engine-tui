//! Tests: the engine draws the block `search-field`: the icon, the query or the placeholder, the clear part and the count; a state never
//! rests on colour alone, and the words are those of the Blinc drawer.
//!
//! Pattern: Golden rows - the text of the drawn row is compared with what a person reads.

mod common;

use common::{engine, node, rows, words};
use fs_core_engine::{Node, SlotName, SlotValue, StateFlag};
use fs_engine_tui::ColourDepth;
use fs_engine_tui::search_field;

fn field() -> Node {
    node(1, "search-field", (0, 0, 40, 1))
}

fn hits(field: Node, n: i64) -> Node {
    field.with_slot(SlotName::parse("hits").expect("slot"), SlotValue::Number(n))
}

fn flagged(mut field: Node, flags: &[StateFlag]) -> Node {
    for flag in flags {
        field.state = field.state.with(*flag);
    }
    field
}

fn drawn(field: Node) -> String {
    rows(&engine(ColourDepth::TrueColour), field)[0]
        .trim_end()
        .to_owned()
}

#[test]
fn an_empty_field_shows_the_icon_and_the_placeholder_with_its_mark() {
    let shown = drawn(words(field(), "placeholder", "search"));
    assert_eq!(shown, "/ ~ search");
}

#[test]
fn an_empty_field_without_a_placeholder_is_the_icon_alone() {
    assert_eq!(drawn(field()), "/");
}

#[test]
fn a_query_hides_the_placeholder_and_offers_the_clear_part_and_the_count() {
    let typed = hits(
        words(words(field(), "query", "ada"), "placeholder", "search"),
        3,
    );
    assert_eq!(drawn(typed), "/ ada x 3");
}

#[test]
fn the_count_shows_only_for_a_query() {
    assert_eq!(drawn(hits(field(), 3)), "/");
}

#[test]
fn the_focus_is_a_caret_after_the_text() {
    let typed = flagged(words(field(), "query", "ada"), &[StateFlag::Focused]);
    assert_eq!(drawn(typed), "/ ada | x");
}

#[test]
fn a_running_search_says_three_dots_instead_of_the_count() {
    let busy = flagged(hits(words(field(), "query", "ada"), 3), &[StateFlag::Busy]);
    assert_eq!(drawn(busy), "/ ada x ...");
}

#[test]
fn a_disabled_field_says_off_in_words_and_offers_no_clear_part() {
    let off = flagged(words(field(), "query", "ada"), &[StateFlag::Disabled]);
    assert_eq!(drawn(off), "/ ada (off)");
}

#[test]
fn a_disabled_field_is_struck_through() {
    use fs_core_engine::{DrawTarget, EngineDraw};
    use ratatui::style::Modifier;
    let off = flagged(words(field(), "query", "ada"), &[StateFlag::Disabled]);
    let tui = engine(ColourDepth::TrueColour);
    let framed = common::scene(off);
    let checked = common::checked(&framed);
    tui.draw(DrawTarget(1), checked).expect("a frame");
    let buffer = tui.buffer(DrawTarget(1)).expect("a buffer");
    assert!(
        buffer[(2, 0)]
            .style()
            .add_modifier
            .contains(Modifier::CROSSED_OUT)
    );
}

#[test]
fn a_long_query_is_cut_by_characters_never_inside_one() {
    let long = "\u{e9}".repeat(search_field::MOST_QUERY_CHARS + 10);
    let shown = search_field::line(&words(field(), "query", &long));
    let text = shown.strip_prefix("/ ").expect("icon");
    let text = text.strip_suffix(" x").expect("clear");
    assert_eq!(text.chars().count(), search_field::MOST_QUERY_CHARS);
}

#[test]
fn the_engine_lists_the_block() {
    assert!(fs_engine_tui::BLOCKS.contains(&"search-field"));
}
