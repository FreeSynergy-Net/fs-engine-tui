//! Tests: the engine draws the block `detail-page`: the picture by name, the title, the summary, the state and the fields; past the most
//! fields the page counts the rest in the words of the Blinc drawer.
//!
//! Pattern: Golden rows - the text of the drawn rows is compared with what a person reads.

mod common;

use common::{engine, node, rows, words};
use fs_core_engine::{Node, SlotName, SlotValue};
use fs_engine_tui::ColourDepth;
use fs_engine_tui::detail_page::{self, MOST_FIELDS, Role};

fn field(label: &str, value: &str) -> Node {
    words(
        words(node(2, "item", (0, 0, 1, 1)), "label", label),
        "value",
        value,
    )
}

fn page(title: &str, fields: Vec<Node>) -> Node {
    words(node(1, "detail-page", (0, 0, 40, 80)), "title", title).with_slot(
        SlotName::parse("fields").expect("slot"),
        SlotValue::List(fields),
    )
}

fn drawn(page: Node) -> Vec<String> {
    rows(&engine(ColourDepth::TrueColour), page)
}

#[test]
fn the_head_is_the_title_then_the_summary_then_the_state_and_the_fields_follow() {
    let shown = drawn(words(
        words(
            page("Buy bread", vec![field("Due", "today")]),
            "summary",
            "Shop",
        ),
        "state",
        "open",
    ));
    assert_eq!(shown[0], "Buy bread");
    assert_eq!(shown[1], "Shop");
    assert_eq!(shown[2], "open");
    assert_eq!(shown[3], "Due: today");
}

#[test]
fn a_field_with_no_value_is_drawn_with_an_empty_one() {
    let empty = node(2, "item", (0, 0, 1, 1));
    let shown = drawn(page("T", vec![words(empty, "label", "Note")]));
    assert_eq!(shown[1].trim_end(), "Note:");
}

#[test]
fn a_masked_value_is_drawn_as_the_dots_never_as_an_empty_text() {
    let secret = words(node(2, "item", (0, 0, 1, 1)), "label", "Key")
        .with_slot(SlotName::parse("value").expect("slot"), SlotValue::Masked);
    let shown = drawn(page("T", vec![secret]));
    assert_eq!(
        shown[1],
        format!("Key: {}", fs_engine_tui::form_field::MASK)
    );
}

#[test]
fn a_masked_title_or_summary_is_drawn_as_the_dots_too() {
    let head = node(1, "detail-page", (0, 0, 40, 80))
        .with_slot(SlotName::parse("title").expect("slot"), SlotValue::Masked)
        .with_slot(SlotName::parse("summary").expect("slot"), SlotValue::Masked);
    let shown = drawn(head);
    assert_eq!(shown[0], fs_engine_tui::form_field::MASK);
    assert_eq!(shown[1], fs_engine_tui::form_field::MASK);
}

#[test]
fn past_the_most_fields_the_page_counts_the_rest() {
    let many: Vec<Node> = (0..MOST_FIELDS + 6)
        .map(|n| field(&format!("f{n}"), "v"))
        .collect();
    let lines = detail_page::rows(&page("T", many.clone()));
    assert_eq!(lines.len(), 1 + MOST_FIELDS + 1);
    assert_eq!(lines[MOST_FIELDS].text, format!("f{}: v", MOST_FIELDS - 1));
    let last = lines.last().expect("a row");
    assert_eq!((last.text.as_str(), last.role), ("+6", Role::Note));
    let said = detail_page::rows(&words(page("T", many), "more", "{n} more"));
    assert_eq!(said.last().expect("a row").text, "6 more");
}

#[test]
fn the_engine_lists_the_block() {
    assert!(fs_engine_tui::BLOCKS.contains(&"detail-page"));
}
