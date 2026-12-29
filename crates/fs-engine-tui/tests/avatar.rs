//! Tests: the engine draws the block `avatar`: the initials in brackets, the presence as a word, a group with the count of the rest, a hostile
//! name through the output floor, an empty node as a question mark.
//!
//! Pattern: Golden rows - the text of the drawn rows is compared with what a person reads.

mod common;

use common::{engine, node, rows, words};
use fs_core_engine::{Node, SlotName, SlotValue};
use fs_engine_tui::ColourDepth;

fn person(id: u64, name: &str) -> Node {
    words(node(id, "avatar", (0, 0, 40, 1)), "name", name)
}

fn group(people: Vec<Node>, max: Option<i64>) -> Node {
    let mut root = node(1, "avatar", (0, 0, 40, 1))
        .with_slot(
            SlotName::parse("group").expect("slot"),
            SlotValue::Flag(true),
        )
        .with_slot(
            SlotName::parse("people").expect("slot"),
            SlotValue::List(people),
        );
    if let Some(max) = max {
        root = root.with_slot(
            SlotName::parse("max").expect("slot"),
            SlotValue::Number(max),
        );
    }
    root
}

#[test]
fn a_mark_is_the_initials_in_brackets() {
    let tui = engine(ColourDepth::TrueColour);
    assert_eq!(rows(&tui, person(1, "Ada Lovelace"))[0], "(AL)");
    assert_eq!(rows(&tui, person(1, "ada"))[0], "(A)");
}

#[test]
fn the_presence_is_a_word_after_the_mark_and_an_unknown_word_is_nothing() {
    let tui = engine(ColourDepth::TrueColour);
    let known = words(person(1, "Ada Lovelace"), "presence", "away");
    assert_eq!(rows(&tui, known)[0], "(AL) away");
    let unknown = words(person(1, "Ada Lovelace"), "presence", "sleeping");
    assert_eq!(rows(&tui, unknown)[0], "(AL)");
}

#[test]
fn a_node_with_no_name_is_a_question_mark() {
    let tui = engine(ColourDepth::TrueColour);
    assert_eq!(rows(&tui, node(1, "avatar", (0, 0, 10, 1)))[0], "(?)");
}

#[test]
fn a_group_draws_up_to_its_bound_and_counts_the_rest() {
    let tui = engine(ColourDepth::TrueColour);
    let people: Vec<Node> = ["Ada Lovelace", "Bo Chan", "Cy Dee", "Di Ek"]
        .iter()
        .zip(10_u64..)
        .map(|(name, id)| person(id, name))
        .collect();
    assert_eq!(
        rows(&tui, group(people.clone(), Some(2)))[0],
        "(AL) (BC) +2"
    );
    assert_eq!(rows(&tui, group(people, None))[0], "(AL) (BC) (CD) (DE)");
}

#[test]
fn a_control_character_in_a_name_does_not_reach_the_terminal() {
    let tui = engine(ColourDepth::TrueColour);
    let drawn = rows(&tui, person(1, "Ada\u{1b}[2J Lovelace"));
    assert!(!drawn[0].contains('\u{1b}'), "{:?}", drawn[0]);
}

#[test]
fn a_long_group_is_cut_at_the_width_of_its_place() {
    let tui = engine(ColourDepth::TrueColour);
    let people: Vec<Node> = (0..8).map(|n| person(10 + n, "Ada Lovelace")).collect();
    let narrow = {
        let mut root = group(people, Some(8));
        root.geometry = fs_core_engine::Geometry::new(0, 0, 10, 1).expect("geometry");
        root
    };
    assert_eq!(rows(&tui, narrow)[0], "(AL) (AL)");
}
