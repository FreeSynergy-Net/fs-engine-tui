//! Tests: the engine draws the block `form-field`: the label with the marks of its states, the input or the choices, the hint or the
//! problem, the display variant; a state never rests on colour alone, and the words are those of the Blinc drawer.
//!
//! Pattern: Golden rows - the text of the drawn rows is compared with what a person reads.

mod common;

use common::{engine, node, rows, scene, words};
use fs_core_engine::{DrawTarget, EngineDraw, Node, NodeState, SlotName, SlotValue, StateFlag};
use fs_engine_tui::ColourDepth;
use fs_engine_tui::form_field::{self, Role};
use ratatui::style::Modifier;

fn flag(node: Node, slot: &str, on: bool) -> Node {
    node.with_slot(SlotName::parse(slot).expect("slot"), SlotValue::Flag(on))
}

fn choice(id: u64, label: &str, checked: bool) -> Node {
    flag(
        words(node(id, "text", (0, 0, 1, 1)), "label", label),
        "checked",
        checked,
    )
}

fn choices(list: Vec<Node>) -> SlotValue {
    SlotValue::List(list)
}

fn row() -> Node {
    words(
        words(node(1, "form-field", (0, 0, 24, 6)), "label", "Name"),
        "value",
        "Ada",
    )
}

fn drawn(field: Node) -> Vec<String> {
    rows(&engine(ColourDepth::TrueColour), field)
}

#[test]
fn a_plain_row_is_the_label_over_the_value() {
    let shown = drawn(row());
    assert_eq!(shown[0], "Name");
    assert_eq!(shown[1], "Ada");
}

#[test]
fn a_required_row_has_a_star_and_a_disabled_row_says_off_in_words() {
    let mut field = flag(row(), "required", true);
    field.state = NodeState::default().with(StateFlag::Disabled);
    let shown = drawn(field);
    assert_eq!(shown[0], "Name * (off)");
    assert_eq!(shown[1], "Ada");
}

#[test]
fn an_empty_input_shows_its_placeholder_after_a_mark_and_the_focus_is_a_caret() {
    let empty = words(
        words(node(1, "form-field", (0, 0, 24, 6)), "label", "Search"),
        "placeholder",
        "type here",
    );
    assert_eq!(drawn(empty.clone())[1], "~ type here");
    let mut typed = row();
    typed.state = NodeState::default().with(StateFlag::Focused);
    assert_eq!(drawn(typed)[1], "Ada|");
    let mut focused_empty = empty;
    focused_empty.state = NodeState::default().with(StateFlag::Focused);
    assert_eq!(drawn(focused_empty)[1], "~ type here|");
}

#[test]
fn choices_have_a_tick_that_is_text() {
    let field = row().with_slot(
        SlotName::parse("choices").expect("slot"),
        choices(vec![choice(10, "Red", false), choice(11, "Green", true)]),
    );
    let shown = drawn(field);
    assert_eq!(shown[0], "Name");
    assert_eq!(shown[1], "[ ] Red");
    assert_eq!(shown[2], "[x] Green");
}

#[test]
fn the_problem_wins_over_the_hint_and_has_a_mark() {
    let hinted = words(row(), "hint", "your name");
    assert_eq!(drawn(hinted.clone())[2], "your name");
    let wrong = words(hinted, "problem", "too short");
    let shown = drawn(wrong);
    assert_eq!(shown[2], "! too short");
    assert!(shown.iter().all(|r| !r.contains("your name")));
}

#[test]
fn a_display_row_is_one_line_with_the_label_as_the_key() {
    let field = flag(words(row(), "hint", "not drawn"), "display", true);
    let shown = drawn(field);
    assert_eq!(shown[0], "Name: Ada");
    assert_eq!(shown[1], "");
}

#[test]
fn a_masked_value_is_drawn_as_it_arrives() {
    let secret = words(node(1, "form-field", (0, 0, 24, 6)), "label", "Key")
        .with_slot(SlotName::parse("value").expect("slot"), SlotValue::Masked);
    assert_eq!(drawn(secret)[1], "\u{2022}".repeat(6));
}

#[test]
fn a_long_row_is_cut_at_the_width_of_its_area() {
    let field = words(
        words(node(1, "form-field", (0, 0, 6, 3)), "label", "Name"),
        "value",
        "Ada Lovelace",
    );
    assert_eq!(drawn(field)[1], "Ada Lo");
}

#[test]
fn more_than_fifty_choices_draw_fifty_and_count_the_rest() {
    let many: Vec<Node> = (0..60_u64)
        .map(|n| choice(100 + n, &format!("c{n}"), false))
        .collect();
    let field = row().with_slot(SlotName::parse("choices").expect("slot"), choices(many));
    let lines = form_field::rows(&field);
    assert_eq!(lines.len(), 1 + form_field::MOST_CHOICES + 1);
    let last = lines.last().expect("a last line");
    assert_eq!((last.text.as_str(), last.role), ("+10", Role::Note));
    let with_words = words(field, "more", "{n} more");
    assert_eq!(
        form_field::rows(&with_words).last().expect("last").text,
        "10 more"
    );
}

#[test]
fn the_cut_choices_line_counts_the_hidden_ticked_ones_as_the_blinc_drawer_does() {
    let many: Vec<Node> = (0..60_u64)
        .map(|n| choice(100 + n, &format!("c{n}"), n == 3 || n == 55 || n == 59))
        .collect();
    let field = row().with_slot(SlotName::parse("choices").expect("slot"), choices(many));
    let lines = form_field::rows(&field);
    assert_eq!(lines.last().expect("last").text, "+10 (2 [x])");
}

#[test]
fn a_focused_choices_row_shows_the_focus_mark_after_its_label() {
    let mut field = row().with_slot(
        SlotName::parse("choices").expect("slot"),
        choices(vec![choice(100, "one", true)]),
    );
    field.state = NodeState::default().with(StateFlag::Focused);
    assert_eq!(form_field::rows(&field)[0].text, "Name |");
}

#[test]
fn a_disabled_input_is_struck_through_besides_the_mark() {
    let tui = engine(ColourDepth::TrueColour);
    let mut field = row();
    field.state = NodeState::default().with(StateFlag::Disabled);
    let framed = scene(field);
    let checked = common::checked(&framed);
    tui.draw(DrawTarget(1), checked).expect("a frame");
    let buffer = tui.buffer(DrawTarget(1)).expect("a buffer");
    assert!(
        buffer[(0, 1)]
            .style()
            .add_modifier
            .contains(Modifier::CROSSED_OUT)
    );
    assert!(
        !buffer[(0, 0)]
            .style()
            .add_modifier
            .contains(Modifier::CROSSED_OUT)
    );
}

#[test]
fn the_engine_accepts_the_block_and_a_node_without_slots_is_an_empty_row() {
    assert!(fs_engine_tui::BLOCKS.contains(&"form-field"));
    let shown = drawn(node(1, "form-field", (0, 0, 10, 3)));
    assert_eq!(shown[0], "");
    let lines = form_field::rows(&node(1, "form-field", (0, 0, 10, 3)));
    assert_eq!(lines.len(), 2);
}
